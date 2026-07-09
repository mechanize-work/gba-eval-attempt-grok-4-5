fn main() {
    let rom = std::fs::read("dev-roms/another-world.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..160u32 {
        gba_emu::gba_run_frame(&mut h);
        if f == 0 || f == 10 || f == 50 || f == 100 || f == 150 || f == 155 {
            println!("f{} WAITCNT={:04X} DISPCNT={:04X} IE={:04X} IME={} PC={:08X}",
                f, h.0.bus.waitcnt, h.0.bus.ppu.dispcnt, h.0.bus.ie, h.0.bus.ime as u8,
                h.0.cpu.r[15]);
        }
    }
}
