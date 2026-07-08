fn main() {
    let rom = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..80u32 {
        let c0 = gba_emu::gba_cycles(&h);
        gba_emu::gba_run_frame(&mut h);
        let c1 = gba_emu::gba_cycles(&h);
        let st = gba_emu::gba_debug_state(&h, f);
        // parse halt from state
        println!("f{} dCyc={} {}", f, c1-c0, st);
    }
}
