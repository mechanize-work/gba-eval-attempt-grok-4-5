fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..820u32 {
        gba_emu::gba_run_frame(&mut h);
        let a = gba_emu::gba_take_audio(&mut h);
        if f >= 805 && f <= 815 {
            // print via debug - need more
            println!("f{} {}", f, gba_emu::gba_debug_sound(&h));
        }
    }
}
