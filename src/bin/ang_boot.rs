fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut prev_disp = 0u16;
    let mut prev_alpha = 0u16;
    for f in 0..160u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let d = h.0.bus.ppu.dispcnt;
        let a = h.0.bus.ppu.bldalpha;
        let b = h.0.bus.ppu.bldcnt;
        if f < 30 || d != prev_disp || a != prev_alpha || f % 30 == 0 {
            println!("f{} DISPCNT={:04X} BLDCNT={:04X} ALPHA={:04X} PC={:08X} IE={:04X}",
                f, d, b, a, h.0.cpu.r[15], h.0.bus.ie);
            prev_disp = d;
            prev_alpha = a;
        }
    }
}
