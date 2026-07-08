fn main() {
    let args: Vec<String> = std::env::args().collect();
    let rom = std::fs::read(args.get(1).map(|s| s.as_str()).unwrap_or("dev-roms/meteorain.gba")).unwrap();
    let frames: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(80);
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut prev_if_vblank = false;
    let mut vblank_edges = 0u32;
    // We can't hook mid-frame easily; print per-frame state
    for f in 0..frames {
        gba_emu::gba_run_frame(&mut h);
        let s = gba_emu::gba_debug_state(&h, f);
        // Parse DISPCNT from string
        if f <= 15 || (f >= 50 && f <= 80) || f % 10 == 0 {
            println!("{}", s);
        }
    }
    let _ = (prev_if_vblank, vblank_edges);
}
