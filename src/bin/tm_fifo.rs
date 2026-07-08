fn main() {
    let rom = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..15u32 {
        gba_emu::gba_run_frame(&mut h);
        println!("{}", gba_emu::gba_debug_state(&h, f));
        println!("  {}", gba_emu::gba_debug_sound(&h));
    }
}
