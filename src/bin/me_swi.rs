fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    // enable swi counting via debug if exists - step and check
    for f in 0..20u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        println!("f{} pc={:08X} sp={:08X}", f, h.0.cpu.r[15], h.0.cpu.r[13]);
    }
}
