fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..280u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f == 50 || f == 100 || f == 200 || f == 255 || f == 260 || f == 270 {
            // access via debug - print sound and we need reload
            // Use debug state which might have TM reload
            println!("f{} {}", f, gba_emu::gba_debug_sound(&h));
            println!("  {}", gba_emu::gba_debug_state(&h, f));
        }
    }
}
