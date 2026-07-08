fn main() {
    let rom = std::env::args().nth(1).unwrap_or_else(|| "dev-roms/meteorain.gba".into());
    let frames: u32 = std::env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(80);
    let data = std::fs::read(&rom).unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &data);
    for f in 0..frames {
        gba_emu::gba_run_frame(&mut h);
        if f >= 50 && f <= 80 {
            println!("{}", gba_emu::gba_debug_state(&h, f));
            println!("  {}", gba_emu::gba_debug_pal(&h));
        }
    }
}
