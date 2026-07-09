fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut all = Vec::new();
    for _ in 0..300u32 {
        gba_emu::gba_run_frame(&mut h);
        all.extend_from_slice(&gba_emu::gba_take_audio(&mut h));
    }
    // write wav-like raw and also simple wav
    let mut bytes = Vec::with_capacity(all.len()*2);
    for &s in &all { bytes.extend_from_slice(&s.to_le_bytes()); }
    std::fs::write(".framedumps/tg300_emu.i16", &bytes).unwrap();
    println!("pairs {}", all.len()/2);
}
