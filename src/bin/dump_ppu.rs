//! Dump PPU/OAM state after N frames for debugging.
use std::env;
use std::fs;

fn r16(m: &[u8], o: usize) -> u16 {
    m[o] as u16 | ((m[o + 1] as u16) << 8)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let rom_path = &args[1];
    let frames: u32 = args[2].parse().unwrap();
    let rom = fs::read(rom_path).unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for _ in 0..frames {
        gba_emu::gba_set_keys(&mut h, 0);
        gba_emu::gba_run_frame(&mut h);
    }
    // EmuHandle is tuple struct with Box<Gba> - same crate via rlib
    // Use exported helpers
    let dispcnt = gba_emu::gba_dispcnt(&h);
    println!("DISPCNT={:04x} mode={} bg={} obj={}", dispcnt, dispcnt & 7,
        (dispcnt >> 8) & 0xF, (dispcnt >> 12) & 1);
    
    // Need internal access - add via public functions in lib
    let s = gba_emu::gba_debug_ppu(&h);
    print!("{}", s);
}
