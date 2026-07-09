fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    let mut prev_vram = String::new();
    for f in 0..720u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 680 && f <= 720 {
            let p = &h.0.bus.ppu;
            let fp = gba_emu::gba_mem_fingerprint(&h);
            // parse VRAM= from fp
            let vram = fp.split_whitespace().find(|s| s.starts_with("VRAM=")).unwrap_or("?");
            let pal = fp.split_whitespace().find(|s| s.starts_with("PAL=")).unwrap_or("?");
            let oam = fp.split_whitespace().find(|s| s.starts_with("OAM=")).unwrap_or("?");
            let ew = fp.split_whitespace().find(|s| s.starts_with("EWRAM=")).unwrap_or("?");
            let iw = fp.split_whitespace().find(|s| s.starts_with("IWRAM=")).unwrap_or("?");
            let vch = if vram != prev_vram.as_str() { "V*" } else { "  " };
            prev_vram = vram.to_string();
            let fb = gba_emu::gba_framebuffer(&h);
            let mut uniq = std::collections::HashSet::new();
            for &px in fb.iter() { uniq.insert(px & 0xFFFFFF); }
            println!(
                "f{} {} DISPCNT={:04X} MOS={:04X} BLD={:04X}/{:04X}/{:04X} BG0={:04X} BG1={:04X} BG2={:04X} BG3={:04X} halt={} uniq={} {} {} {} {} {}",
                f, vch, p.dispcnt, p.mosaic, p.bldcnt, p.bldalpha, p.bldy,
                p.bgcnt[0], p.bgcnt[1], p.bgcnt[2], p.bgcnt[3],
                h.0.bus.halt as u8, uniq.len(), vram, pal, oam, ew, iw
            );
        }
    }
}
