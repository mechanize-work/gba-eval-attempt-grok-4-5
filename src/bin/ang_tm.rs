fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..140u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let s = gba_emu::gba_debug_state(&h, f);
        if f < 3 || f >= 125 && f <= 132 || f % 30 == 0 {
            println!("f{f} {s}");
            println!("  {}", gba_emu::gba_debug_sound(&h));
        }
    }
}
