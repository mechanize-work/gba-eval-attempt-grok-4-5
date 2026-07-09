fn main() {
    let rom = std::fs::read("dev-roms/xniq.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut all = Vec::new();
    for f in 0..300u32 {
        if f == 60 { gba_emu::gba_set_keys(&mut h, 0x008); }
        if f == 80 { gba_emu::gba_set_keys(&mut h, 0x000); }
        gba_emu::gba_run_frame(&mut h);
        all.extend_from_slice(&gba_emu::gba_take_audio(&mut h));
    }
    let mut bytes = Vec::with_capacity(all.len()*2);
    for &s in &all { bytes.extend_from_slice(&s.to_le_bytes()); }
    std::fs::write(".framedumps/xniq_s60_emu.i16", &bytes).unwrap();
    println!("pairs {}", all.len()/2);
}
