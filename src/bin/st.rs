fn main() {
    let data = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &data);
    for f in 0..80u32 {
        gba_emu::gba_run_frame(&mut h);
        if f >= 8 && f <= 15 || f >= 50 && f <= 60 {
            println!("{}", gba_emu::gba_debug_state(&h, f));
            println!("  {}", gba_emu::gba_debug_pal(&h));
        }
    }
}
