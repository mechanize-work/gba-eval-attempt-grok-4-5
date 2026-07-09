fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..100u32 {
        if f == 60 { gba_emu::gba_set_keys(&mut h, 0x008); }
        if f == 64 { gba_emu::gba_set_keys(&mut h, 0); }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 58 && f <= 70 {
            let k = h.0.bus.keys;
            println!("f{} bus.keys={:04X} (active-low) pressed={:04X}", f, k, (!k)&0x3FF);
        }
    }
}
