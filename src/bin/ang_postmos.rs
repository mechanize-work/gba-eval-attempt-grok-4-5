fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32, u16)> = vec![
        (150, 0x008), (170, 0x000), (250, 0x001), (270, 0x000),
        (350, 0x001), (370, 0x000), (450, 0x001), (470, 0x000),
        (550, 0x001), (570, 0x000), (650, 0x001), (670, 0x000),
        // try enter game: press A around f750 after mosaic
        (760, 0x001), (780, 0x000),
        (820, 0x001), (840, 0x000),
    ];
    let mut ei = 0usize;
    let _ = std::fs::create_dir_all(".framedumps/ang_post");
    let targets = [735u32, 740, 750, 760, 780, 800, 850, 900];
    for f in 0..=900u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if targets.contains(&f) {
            let fb = gba_emu::gba_framebuffer(&h);
            let mut b = Vec::with_capacity(fb.len()*4);
            for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
            std::fs::write(format!(".framedumps/ang_post/e_{:05}.rgba", f), &b).unwrap();
            let mut s = std::collections::HashSet::new();
            for &p in fb { s.insert(p & 0xFFFFFF); }
            println!(
                "f{} uniq={} DISPCNT={:04X} MOS={:04X} halt={}",
                f, s.len(), h.0.bus.ppu.dispcnt, h.0.bus.ppu.mosaic, h.0.bus.halt as u8
            );
        }
    }
}
