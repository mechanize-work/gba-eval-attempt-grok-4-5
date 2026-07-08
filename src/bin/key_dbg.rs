fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..80u32 {
        let keys = if f >= 60 && f < 64 { 0x008 } else { 0 };
        gba_emu::gba_set_keys(&mut h, keys);
        gba_emu::gba_run_frame(&mut h);
        if f >= 58 && f <= 70 {
            println!("{}", gba_emu::gba_debug_state(&h, f));
        }
    }
}
