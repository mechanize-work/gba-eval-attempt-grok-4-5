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
    let vram=h.0.bus.vram.clone();
    let pal=h.0.bus.palette.clone();
    let oam=h.0.bus.oam.clone();
    let r=std::fs::read(".framedumps/ang_rechk2/frame_00691.rgba").unwrap();

    for (label, disp, mos_bits, bld) in [
        ("BG2 full no blend", 0x0400u16, true, 0u16),
        ("BG2+3 full no blend", 0x0C00, true, 0),
        ("BG2+3 full with blend", 0x0C00, true, 0x2044),
        ("BG2+3 mos BG2 only", 0x0C00, false, 0), // special: only clear BG3 mos
    ] {
        h.0.bus.ppu.dispcnt = disp;
        h.0.bus.ppu.bgcnt[2] = if mos_bits { h.0.bus.ppu.bgcnt[2] & !0x40 } else { h.0.bus.ppu.bgcnt[2] | 0x40 };
        h.0.bus.ppu.bgcnt[3] = if label.contains("BG2 only") {
            h.0.bus.ppu.bgcnt[3] & !0x40
        } else if label.contains("mos BG2 only") {
            h.0.bus.ppu.bgcnt[3] & !0x40 // BG3 no mos, BG2 has mos
        } else {
            h.0.bus.ppu.bgcnt[3] & !0x40
        };
        if label.contains("mos BG2 only") {
            h.0.bus.ppu.bgcnt[2] |= 0x40;
            h.0.bus.ppu.bgcnt[3] &= !0x40;
        }
        h.0.bus.ppu.bldcnt = bld;
        h.0.bus.ppu.bldalpha = 0x0F00;
        h.0.bus.ppu.mosaic = 0x00EE;
        for line in 0..160u16 {
            h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
        }
        let fb=&h.0.bus.ppu.framebuffer;
        let mut tot=0; let mut hit=0;
        for y in 0..160 {
            for x in 0..240 {
                let i=y*240+x;
                let x0=x/15*15; let y0=y/15*15;
                let or=(r[i*4],r[i*4+1],r[i*4+2]);
                let oro=(r[(y0*240+x0)*4],r[(y0*240+x0)*4+1],r[(y0*240+x0)*4+2]);
                if or!=oro {
                    tot+=1;
                    let e=((fb[i]&0xFF) as u8, ((fb[i]>>8)&0xFF) as u8, ((fb[i]>>16)&0xFF) as u8);
                    if e==or { hit+=1; }
                }
            }
        }
        // overall peq
        let mut eq=0;
        for i in 0..240*160 {
            let e=((fb[i]&0xFF) as u8, ((fb[i]>>8)&0xFF) as u8, ((fb[i]>>16)&0xFF) as u8);
            let o=(r[i*4],r[i*4+1],r[i*4+2]);
            if e==o { eq+=1; }
        }
        println!("{} residual_hit={}/{} ({:.1}%) peq={:.4}", label, hit, tot, 100.0*hit as f64/tot as f64, eq as f64/(240.0*160.0));
    }
}
