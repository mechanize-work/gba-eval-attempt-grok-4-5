//! GBA emulator — wasm ABI exports.

mod apu;
mod bus;
mod cpu;
mod gba;
mod ppu;

use gba::Gba;
use std::sync::Mutex;

// ── Native test helpers ──────────────────────────────────
pub struct EmuHandle(pub Box<Gba>);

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
pub fn gba_cpu_reg(h: &EmuHandle, i: usize) -> u32 {
    h.0.cpu.r[i]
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
        h.0.cpu.check_irq(&mut h.0.bus);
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

pub fn gba_debug_ppu(h: &EmuHandle) -> String {
    let p = &h.0.bus.ppu;
    let oam = &h.0.bus.oam;
    let mut s = String::new();
    s.push_str(&format!(
        "BLDCNT={:04x} BLDALPHA={:04x} BLDY={:04x} MOSAIC={:04x}\n",
        p.bldcnt, p.bldalpha, p.bldy, p.mosaic
    ));
    s.push_str(&format!(
        "WININ={:04x} WINOUT={:04x} WIN0H={:04x} WIN1H={:04x} WIN0V={:04x} WIN1V={:04x}\n",
        p.winin, p.winout, p.winh[0], p.winh[1], p.winv[0], p.winv[1]
    ));
    for bg in 0..4 {
        s.push_str(&format!(
            "BG{}CNT={:04x} HOFS={:04x} VOFS={:04x}\n",
            bg, p.bgcnt[bg], p.bghofs[bg], p.bgvofs[bg]
        ));
    }
    for i in 0..2 {
        s.push_str(&format!(
            "BG{i}PA={:04x} PB={:04x} PC={:04x} PD={:04x} X={:08x} Y={:08x} latch=({},{})\n",
            p.bg_pa[i] as u16, p.bg_pb[i] as u16, p.bg_pc[i] as u16, p.bg_pd[i] as u16,
            p.bg_x[i], p.bg_y[i], p.bg_x_latch[i], p.bg_y_latch[i],
            i=i+2
        ));
    }
    let mut n = 0;
    for spr in 0..128 {
        let o = spr * 8;
        let a0 = oam[o] as u16 | ((oam[o+1] as u16)<<8);
        let a1 = oam[o+2] as u16 | ((oam[o+3] as u16)<<8);
        let a2 = oam[o+4] as u16 | ((oam[o+5] as u16)<<8);
        let shape = (a0 >> 14) & 3;
        let affine = a0 & 0x100 != 0;
        let bit9 = a0 & 0x200 != 0;
        if shape == 3 { continue; }
        if !affine && bit9 { continue; }
        let mode = (a0 >> 10) & 3;
        let y = a0 & 0xFF;
        let x = a1 & 0x1FF;
        let prio = (a2 >> 10) & 3;
        let tile = a2 & 0x3FF;
        let size = (a1 >> 14) & 3;
        let pidx = (a1 >> 9) & 0x1F;
        s.push_str(&format!(
            "OBJ{spr:03}: a0={a0:04x} a1={a1:04x} a2={a2:04x} xy=({x},{y}) sh={shape} sz={size} aff={affine} dbl={bit9} mode={mode} prio={prio} tile={tile} pidx={pidx}\n"
        ));
        n += 1;
        if n > 40 { break; }
    }
    s.push_str(&format!("(listed {n} active OBJs)\n"));
    // affine params used
    for g in 0..32 {
        let base = g * 0x20 + 6;
        if base + 24 + 1 >= oam.len() { break; }
        let pa = oam[base] as u16 | ((oam[base+1] as u16)<<8);
        let pb = oam[base+8] as u16 | ((oam[base+9] as u16)<<8);
        let pc = oam[base+16] as u16 | ((oam[base+17] as u16)<<8);
        let pd = oam[base+24] as u16 | ((oam[base+25] as u16)<<8);
        if pa == 0x100 && pb == 0 && pc == 0 && pd == 0x100 { continue; }
        if pa == 0 && pb == 0 && pc == 0 && pd == 0 { continue; }
        s.push_str(&format!("AFF{g:02}: PA={pa:04x} PB={pb:04x} PC={pc:04x} PD={pd:04x}\n"));
    }
    s
}

pub fn gba_cycles(h: &EmuHandle) -> u64 {
    h.0.bus.cycles
}

pub fn gba_timer_tick_cycles(h: &EmuHandle) -> u64 {
    h.0.bus.timer_tick_cycles
}
pub fn gba_step_mut(h: &mut EmuHandle) -> u32 {
    // Properly step with timers? Just CPU step
    let c = h.0.cpu.step(&mut h.0.bus);
    h.0.bus.tick_timers(c);
    h.0.bus.apu.tick(c);
    c
}

pub fn gba_waitcnt(h: &EmuHandle) -> u16 {
    h.0.bus.waitcnt
}

pub fn gba_debug_state(h: &EmuHandle, f: u32) -> String {
    let b = &h.0.bus;
    let fb0 = h.0.bus.ppu.framebuffer[0];
    let uniq = {
        let mut s = std::collections::BTreeSet::new();
        for &px in b.ppu.framebuffer.iter().step_by(80) { s.insert(px); }
        s.len() as u32
    };
    format!(
        "f{} PC={:08X} CPSR={:08X} DISPCNT={:04X} DISPSTAT={:04X} IE={:04X} IF={:04X} IME={} halt={} TM0={:04X}/{:04X}c{:04X} TM1={:04X}/{:04X}c{:04X} TM2={:04X}/{:04X} DMAcnt={:04X},{:04X},{:04X},{:04X} uniq={} fb0={:08X} KEYCNT={:04X}",
        f,
        h.0.cpu.r[15],
        h.0.cpu.cpsr,
        b.ppu.dispcnt,
        b.ppu.dispstat(),
        b.ie,
        b.if_,
        b.ime as u8,
        (h.0.cpu.halted || b.halt) as u8,
        b.tm_counter[0], b.tm_reload[0], b.tm_ctrl[0],
        b.tm_counter[1], b.tm_reload[1], b.tm_ctrl[1],
        b.tm_counter[2], b.tm_reload[2],
        b.dma_cnt[0], b.dma_cnt[1], b.dma_cnt[2], b.dma_cnt[3],
        uniq, fb0,
        b.read_io16_raw_pub(0x132),
    )
}



pub fn gba_debug_sound(h: &EmuHandle) -> String {
    let b = &h.0.bus;
    let a = &b.apu;
    format!(
        "L={:04X} H={:04X} X={:04X} BIAS={:04X} fifoA={} fifoB={} As={} Bs={} rate={} TM0c={:04X} TM0r={:04X} DM1={:04X} DM2={:04X} src1={:08X} src2={:08X} dst1={:08X} dst2={:08X}",
        a.snd_l(), a.snd_h(), a.snd_x(), a.snd_bias(),
        a.fifo_a_len(), a.fifo_b_len(), a.fifo_a_samp(), a.fifo_b_samp(), a.sample_rate_hz(),
        b.tm_counter[0], b.tm_reload[0], b.dma_ctrl[1], b.dma_ctrl[2],
        b.dma_src[1], b.dma_src[2], b.dma_dst[1], b.dma_dst[2]
    )
}

/// Count non-zero bytes in IWRAM sound ring buffers used by anguna (0x50 / 0x180).
pub fn gba_debug_pcm_buf(h: &EmuHandle) -> String {
    let iw = &h.0.bus.iwram;
    let mut s = String::new();
    for base in [0x50usize, 0x180] {
        let mut nz = 0u32;
        let end = (base + 0x130).min(iw.len());
        let mut head = [0u8; 16];
        if base < iw.len() {
            let n = (end - base).min(16);
            head[..n].copy_from_slice(&iw[base..base + n]);
            for &b in &iw[base..end] {
                if b != 0 {
                    nz += 1;
                }
            }
        }
        s.push_str(&format!(
            "@{:03X} nz={} head={:02X?}; ",
            base, nz, &head
        ));
    }
    s.push_str(&format!(
        "As={} fa={} src1={:08X}",
        h.0.bus.apu.fifo_a_samp(),
        h.0.bus.apu.fifo_a_len(),
        h.0.bus.dma_src[1]
    ));
    s
}

pub fn gba_debug_pal(h: &EmuHandle) -> String {
    let p = &h.0.bus.palette;
    let mut s = String::new();
    s.push_str("PAL:");
    for i in 0..16 {
        let v = p[i*2] as u16 | ((p[i*2+1] as u16)<<8);
        s.push_str(&format!(" {:04X}", v));
    }
    let mut vnz = 0u32;
    for &b in h.0.bus.vram.iter() { if b != 0 { vnz += 1; } }
    s.push_str(&format!(" VRAmnz={}", vnz));
    s
}

/// FNV-1a style fingerprints for RAM regions (debug).
pub fn gba_mem_fingerprint(h: &EmuHandle) -> String {
    fn fnv(data: &[u8]) -> u64 {
        let mut h = 0xcbf29ce484222325u64;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        h
    }
    let b = &h.0.bus;
    format!(
        "IWRAM={:016x} EWRAM={:016x} VRAM={:016x} PAL={:016x} OAM={:016x} KEY={:03x} IE={:04x} IF={:04x}",
        fnv(&b.iwram),
        fnv(&b.ewram),
        fnv(&b.vram),
        fnv(&b.palette),
        fnv(&b.oam),
        (!b.keys) & 0x3FF,
        b.ie,
        b.if_,
    )
}

/// First differing IWRAM word (offset, idle, press) for debug.
pub fn gba_iwram_first_diff(a: &EmuHandle, b: &EmuHandle) -> Option<(usize, u32, u32)> {
    let ia = &a.0.bus.iwram;
    let ib = &b.0.bus.iwram;
    for i in (0..ia.len()).step_by(4) {
        let va = u32::from_le_bytes([ia[i], ia[i+1], ia[i+2], ia[i+3]]);
        let vb = u32::from_le_bytes([ib[i], ib[i+1], ib[i+2], ib[i+3]]);
        if va != vb {
            return Some((i, va, vb));
        }
    }
    None
}

pub fn gba_ewram_first_diff(a: &EmuHandle, b: &EmuHandle) -> Option<(usize, u32, u32)> {
    let ia = &a.0.bus.ewram;
    let ib = &b.0.bus.ewram;
    for i in (0..ia.len()).step_by(4) {
        let va = u32::from_le_bytes([ia[i], ia[i+1], ia[i+2], ia[i+3]]);
        let vb = u32::from_le_bytes([ib[i], ib[i+1], ib[i+2], ib[i+3]]);
        if va != vb {
            return Some((i, va, vb));
        }
    }
    None
}

pub fn gba_count_ram_diffs(a: &EmuHandle, b: &EmuHandle) -> (u32, u32, u32) {
    let mut iw = 0u32;
    let mut ew = 0u32;
    let mut vr = 0u32;
    for i in 0..a.0.bus.iwram.len() {
        if a.0.bus.iwram[i] != b.0.bus.iwram[i] { iw += 1; }
    }
    for i in 0..a.0.bus.ewram.len() {
        if a.0.bus.ewram[i] != b.0.bus.ewram[i] { ew += 1; }
    }
    for i in 0..a.0.bus.vram.len() {
        if a.0.bus.vram[i] != b.0.bus.vram[i] { vr += 1; }
    }
    (iw, ew, vr)
}


pub fn gba_dump_ewram_at(h: &EmuHandle, addr: u32, n: usize) -> String {
    let b = &h.0.bus;
    let mut s = String::new();
    for i in 0..n {
        let a = addr.wrapping_add(i as u32);
        let off = (a & 0x3FFFF) as usize;
        s.push_str(&format!("{:02X}", b.ewram[off]));
        if i+1 < n { s.push(' '); }
    }
    s
}
