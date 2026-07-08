fn main() {
    let data = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &data);
    for f in 0..100u32 {
        let k = if f >= 60 && f < 70 { 0x001 } else { 0 };
        gba_emu::gba_set_keys(&mut h, k);
        gba_emu::gba_run_frame(&mut h);
        if f == 59 || f == 65 || f == 70 || f == 80 || f == 99 {
            println!("{}", gba_emu::gba_debug_state(&h, f));
            println!("  {}", gba_emu::gba_debug_sound(&h));
        }
    }
}
