fn main() {
    let data = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &data);
    for f in 0..20u32 {
        gba_emu::gba_run_frame(&mut h);
        if f >= 4 {
            println!("{}", gba_emu::gba_debug_state(&h, f));
            println!("  {}", gba_emu::gba_debug_sound(&h));
        }
    }
}
