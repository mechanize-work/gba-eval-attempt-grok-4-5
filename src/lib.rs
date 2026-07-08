//! GBA emulator — wasm ABI exports.

mod apu;
mod bus;
mod cpu;
mod gba;
mod ppu;

use gba::Gba;
use std::sync::Mutex;

// ── Native test helpers ──────────────────────────────────
pub struct EmuHandle(Box<Gba>);

pub fn create_gba() -> EmuHandle {
    EmuHandle(Box::new(Gba::new()))
}
pub fn gba_load_rom(h: &mut EmuHandle, rom: &[u8]) {
    h.0.load_rom(rom);
}
pub fn gba_run_frame(h: &mut EmuHandle) {
    h.0.run_frame();
}
pub fn gba_framebuffer(h: &EmuHandle) -> &[u32] {
    h.0.framebuffer()
}
pub fn gba_set_keys(h: &mut EmuHandle, k: u32) {
    h.0.set_keys(k);
}
pub fn gba_audio_pairs(h: &EmuHandle) -> usize {
    h.0.audio_buffer().len() / 2
}
pub fn gba_take_audio(h: &mut EmuHandle) -> Vec<i16> {
    let s = h.0.audio_buffer().to_vec();
    h.0.audio_out.clear();
    h.0.audio_pairs = 0;
    s
}

pub fn gba_cpu_pc(h: &EmuHandle) -> u32 {
    h.0.cpu.r[15]
}
pub fn gba_cpu_cpsr(h: &EmuHandle) -> u32 {
    h.0.cpu.cpsr
}
pub fn gba_vcount(h: &EmuHandle) -> u16 {
    h.0.bus.ppu.vcount
}
pub fn gba_dispcnt(h: &EmuHandle) -> u16 {
    h.0.bus.ppu.dispcnt
}
pub fn gba_step(h: &mut EmuHandle) -> bool {
    // Single CPU step with timing side effects minimal
    if h.0.bus.irq_pending() && h.0.cpu.cpsr & (1<<7) == 0 {
        h.0.cpu.check_irq(&h.0.bus);
    }
    let c = h.0.cpu.step(&mut h.0.bus);
    h.0.bus.tick_timers(c);
    h.0.bus.apu.tick(c);
    if h.0.bus.halt { h.0.cpu.halted = true; }
    !h.0.cpu.halted
}


static STATE: Mutex<Option<Box<Gba>>> = Mutex::new(None);
static ROM_BUF: Mutex<Option<Vec<u8>>> = Mutex::new(None);
static FB_PTR: Mutex<Option<Vec<u32>>> = Mutex::new(None);
static AUDIO_PTR: Mutex<Option<Vec<i16>>> = Mutex::new(None);

fn with_gba<F, R>(f: F) -> R
where
    F: FnOnce(&mut Gba) -> R,
{
    let mut g = STATE.lock().unwrap();
    let gba = g.get_or_insert_with(|| Box::new(Gba::new()));
    f(gba)
}

#[no_mangle]
pub extern "C" fn emu_init() -> i32 {
    let mut g = STATE.lock().unwrap();
    *g = Some(Box::new(Gba::new()));
    let mut r = ROM_BUF.lock().unwrap();
    *r = Some(vec![0u8; 32 * 1024 * 1024]);
    let mut fb = FB_PTR.lock().unwrap();
    *fb = Some(vec![0u32; 240 * 160]);
    let mut au = AUDIO_PTR.lock().unwrap();
    *au = Some(Vec::with_capacity(4096));
    1
}

#[no_mangle]
pub extern "C" fn emu_rom_buffer() -> *mut u8 {
    let mut r = ROM_BUF.lock().unwrap();
    let buf = r.get_or_insert_with(|| vec![0u8; 32 * 1024 * 1024]);
    buf.as_mut_ptr()
}

#[no_mangle]
pub extern "C" fn emu_load_rom(len: i32) -> i32 {
    if len < 0 {
        return 0;
    }
    let len = len as usize;
    let rom = {
        let r = ROM_BUF.lock().unwrap();
        match r.as_ref() {
            Some(b) if len <= b.len() => b[..len].to_vec(),
            _ => return 0,
        }
    };
    with_gba(|gba| {
        gba.load_rom(&rom);
    });
    1
}

#[no_mangle]
pub extern "C" fn emu_reset() -> i32 {
    with_gba(|gba| {
        // Preserve ROM, restore identical state to load_rom
        let rom = gba.bus.rom[..gba.bus.rom_len].to_vec();
        gba.load_rom(&rom);
    });
    1
}

#[no_mangle]
pub extern "C" fn emu_set_keys(keys: u32) {
    with_gba(|gba| gba.set_keys(keys));
}

#[no_mangle]
pub extern "C" fn emu_run_frame() {
    with_gba(|gba| {
        gba.run_frame();
        // Copy framebuffer to stable buffer
        let mut fb = FB_PTR.lock().unwrap();
        let buf = fb.get_or_insert_with(|| vec![0u32; 240 * 160]);
        buf.copy_from_slice(gba.framebuffer());
        // Copy audio
        let mut au = AUDIO_PTR.lock().unwrap();
        let ab = au.get_or_insert_with(|| Vec::with_capacity(4096));
        ab.clear();
        ab.extend_from_slice(gba.audio_buffer());
    });
}

#[no_mangle]
pub extern "C" fn emu_framebuffer() -> *mut u32 {
    let mut fb = FB_PTR.lock().unwrap();
    let buf = fb.get_or_insert_with(|| vec![0u32; 240 * 160]);
    buf.as_mut_ptr()
}

#[no_mangle]
pub extern "C" fn emu_audio_buffer() -> *mut i16 {
    let mut au = AUDIO_PTR.lock().unwrap();
    let ab = au.get_or_insert_with(|| Vec::with_capacity(4096));
    ab.as_mut_ptr()
}

#[no_mangle]
pub extern "C" fn emu_audio_samples() -> i32 {
    // Drain: return stereo pairs since last call
    with_gba(|gba| gba.audio_samples())
}

#[no_mangle]
pub extern "C" fn emu_audio_rate() -> i32 {
    with_gba(|gba| gba.audio_rate())
}
