fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..20u32 {
        // Manually approximate: run_frame and see cycles
        let c0 = h.0.bus.cycles;
        gba_emu::gba_run_frame(&mut h);
        let dc = h.0.bus.cycles - c0;
        let _ = gba_emu::gba_take_audio(&mut h);
        println!("f{} cycles={} (expect ~280896) halt_end={}", f, dc, h.0.bus.halt);
    }
}
