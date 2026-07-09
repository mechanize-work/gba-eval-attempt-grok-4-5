fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..200u32 {
        if f == 150 { gba_emu::gba_set_keys(&mut h, 0x008); }
        if f == 170 { gba_emu::gba_set_keys(&mut h, 0x000); }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 148 && f <= 165 {
            println!("{}", gba_emu::gba_debug_state(&h));
        }
    }
}
