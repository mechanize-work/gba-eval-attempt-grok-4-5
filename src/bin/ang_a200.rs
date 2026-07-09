fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32, u16)> = vec![
        (150, 0x008),
        (170, 0x000),
    ];
    let mut ei = 0;
    let mut all = Vec::new();
    for f in 0..200u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        all.extend_from_slice(&gba_emu::gba_take_audio(&mut h));
    }
    let mut bytes = Vec::with_capacity(all.len() * 2);
    for &s in &all {
        bytes.extend_from_slice(&s.to_le_bytes());
    }
    std::fs::write(".framedumps/ang200_emu_now.i16", &bytes).unwrap();
    println!("pairs {}", all.len() / 2);
}
