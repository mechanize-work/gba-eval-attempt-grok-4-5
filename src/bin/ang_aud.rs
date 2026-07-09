fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    // idle 250
    {
        let mut h = gba_emu::create_gba();
        gba_emu::gba_load_rom(&mut h, &rom);
        let mut all = Vec::new();
        for _ in 0..250u32 {
            gba_emu::gba_run_frame(&mut h);
            all.extend_from_slice(&gba_emu::gba_take_audio(&mut h));
        }
        let mut bytes = Vec::with_capacity(all.len()*2);
        for &s in &all { bytes.extend_from_slice(&s.to_le_bytes()); }
        std::fs::write(".framedumps/ang_idle250_emu.i16", &bytes).unwrap();
        println!("emu idle pairs {}", all.len()/2);
    }
    // Start@150
    {
        let mut h = gba_emu::create_gba();
        gba_emu::gba_load_rom(&mut h, &rom);
        let mut all = Vec::new();
        for f in 0..250u32 {
            if f == 150 { gba_emu::gba_set_keys(&mut h, 0x008); }
            if f == 170 { gba_emu::gba_set_keys(&mut h, 0x000); }
            gba_emu::gba_run_frame(&mut h);
            all.extend_from_slice(&gba_emu::gba_take_audio(&mut h));
        }
        let mut bytes = Vec::with_capacity(all.len()*2);
        for &s in &all { bytes.extend_from_slice(&s.to_le_bytes()); }
        std::fs::write(".framedumps/ang_s150_emu.i16", &bytes).unwrap();
        println!("emu s150 pairs {}", all.len()/2);
    }
}
