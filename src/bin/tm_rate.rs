fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut prev_c = gba_emu::gba_cycles(&h);
    for f in 0..20u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let c = gba_emu::gba_cycles(&h);
        let dc = c - prev_c;
        let s = gba_emu::gba_debug_sound(&h);
        // parse TM0c from sound debug
        println!("f{f} dcyc={dc} (expect 280896) {s}");
        prev_c = c;
    }
}
