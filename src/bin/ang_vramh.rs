fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32, u16)> = vec![
        (150, 0x008), (170, 0x000), (250, 0x001), (270, 0x000),
        (350, 0x001), (370, 0x000), (450, 0x001), (470, 0x000),
        (550, 0x001), (570, 0x000), (650, 0x001), (670, 0x000),
    ];
    let mut ei = 0usize;
    let mut prev = 0u64;
    for f in 0..=735u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 685 {
            let v = &h.0.bus.vram;
            let mut hsh = 0u64;
            for (i, &b) in v.iter().enumerate() {
                hsh = hsh.wrapping_add((b as u64).wrapping_mul(i as u64 + 1));
            }
            let p = &h.0.bus.palette;
            let mut ph = 0u64;
            for (i, &b) in p.iter().enumerate() {
                ph = ph.wrapping_add((b as u64).wrapping_mul(i as u64 + 1));
            }
            let ch = if hsh != prev { "VRAM_CHG" } else { "vram_same" };
            println!("f{} {} vhash={:016X} phash={:016X} MOS={:04X}", f, ch, hsh, ph, h.0.bus.ppu.mosaic);
            prev = hsh;
        }
    }
}
