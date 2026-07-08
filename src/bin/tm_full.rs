fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..90u32 {
        gba_emu::gba_run_frame(&mut h);
        if f <= 15 || (50..=80).contains(&f) || f % 5 == 0 {
            println!("{}", gba_emu::gba_debug_state(&h, f));
            println!("  {}", gba_emu::gba_debug_sound(&h));
        }
    }
}
