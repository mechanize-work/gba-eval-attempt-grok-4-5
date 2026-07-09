fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    for f in 0..=691u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    // Now at post-f691 state; re-render with layer isolates
    let vram = h.0.bus.vram.clone();
    let pal = h.0.bus.palette.clone();
    let oam = h.0.bus.oam.clone();
    let saved_disp = h.0.bus.ppu.dispcnt;
    let saved_mos = h.0.bus.ppu.mosaic;
    let saved_bgcnt = h.0.bus.ppu.bgcnt;

    let layers = [
        ("BG0 only", 0x0100u16),
        ("BG2 only", 0x0400),
        ("BG3 only", 0x0800),
        ("BG0+2+3", 0x0D00),
        ("BG0 no mos force", 0x0100),
    ];
    for (label, disp) in layers {
        h.0.bus.ppu.dispcnt = (saved_disp & !0x1F00) | disp;
        h.0.bus.ppu.mosaic = saved_mos;
        h.0.bus.ppu.bgcnt = saved_bgcnt;
        if label.contains("no mos") {
            h.0.bus.ppu.bgcnt[0] &= !0x40;
            h.0.bus.ppu.mosaic = 0; // also zero size
        }
        for line in 0..160u16 {
            h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
        }
        let fb = &h.0.bus.ppu.framebuffer;
        // count non-black-ish (not pure 0)
        let mut nonzero=0usize;
        let mut uniq=std::collections::HashSet::new();
        for &p in fb.iter().take(240*160) {
            let r=p&0xFF; let g=(p>>8)&0xFF; let b=(p>>16)&0xFF;
            if r|g|b != 0 { nonzero+=1; }
            uniq.insert((r as u8,g as u8,b as u8));
        }
        // peq vs oracle for full composite case
        let rfile = std::fs::read(".framedumps/ang_rechk2/frame_00691.rgba").unwrap();
        let mut eq=0usize;
        for i in 0..240*160 {
            let er=(fb[i]&0xFF) as u8;
            let eg=((fb[i]>>8)&0xFF) as u8;
            let eb=((fb[i]>>16)&0xFF) as u8;
            if er==rfile[i*4] && eg==rfile[i*4+1] && eb==rfile[i*4+2] { eq+=1; }
        }
        println!("{} nonzero={} uniq={} peq={:.4}", label, nonzero, uniq.len(), eq as f64/(240.0*160.0));
        // sample BG0: any non-zero in diff region?
        if label.starts_with("BG0") {
            let mut in_diff=0;
            for y in 45..160 {
                for x in 16..225 {
                    let p=fb[y*240+x];
                    if p&0xFFFFFF != 0 { in_diff+=1; }
                }
            }
            println!("  nonzero in diff-ish region: {}", in_diff);
        }
    }
}
