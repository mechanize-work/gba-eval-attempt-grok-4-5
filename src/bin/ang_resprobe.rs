fn peq(a: &[u32], b: &[u8]) -> f64 {
    let n = a.len().min(b.len() / 4);
    let mut eq = 0usize;
    for i in 0..n {
        let r = b[i*4] as u32 | ((b[i*4+1] as u32)<<8) | ((b[i*4+2] as u32)<<16) | ((b[i*4+3] as u32)<<24);
        if a[i]==r { eq+=1; }
    }
    eq as f64 / n as f64
}
fn residual_hits(fb: &[u32], r: &[u8], mh: usize, mv: usize) -> (usize, usize) {
    let mut tot=0; let mut hit=0;
    for y in 0..160 {
        for x in 0..240 {
            let i=y*240+x;
            let j=(y/mv*mv)*240+(x/mh*mh);
            let o=(r[i*4],r[i*4+1],r[i*4+2]);
            let oo=(r[j*4],r[j*4+1],r[j*4+2]);
            if o!=oo {
                tot+=1;
                let e=((fb[i]&0xFF) as u8, ((fb[i]>>8)&0xFF) as u8, ((fb[i]>>16)&0xFF) as u8);
                if e==o { hit+=1; }
            }
        }
    }
    (hit, tot)
}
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
    let r = std::fs::read(".framedumps/ang_rechk2/frame_00691.rgba").unwrap();
    let vram=h.0.bus.vram.clone();
    let pal=h.0.bus.palette.clone();
    let oam=h.0.bus.oam.clone();
    let disc=h.0.bus.ppu.dispcnt;
    let bgcnt=h.0.bus.ppu.bgcnt;
    let mos=h.0.bus.ppu.mosaic;
    let bld=h.0.bus.ppu.bldcnt;
    let alpha=h.0.bus.ppu.bldalpha;
    let hofs=h.0.bus.ppu.bghofs;
    let vofs=h.0.bus.ppu.bgvofs;
    println!("DISPCNT={:04X} MOS={:04X} BLD={:04X}/{:04X}", disc, mos, bld, alpha);
    for bg in 0..4 {
        println!("BG{} cnt={:04X} hofs={} vofs={}", bg, bgcnt[bg], hofs[bg], vofs[bg]);
    }
    // OAM summary
    let mut vis=0;
    for i in 0..128 {
        let a0=u16::from_le_bytes([oam[i*8],oam[i*8+1]]);
        if a0&0x0300!=0x0200 { vis+=1; } // not disabled (affine double etc simplified)
    }
    // actually attr0 mode bits 8-9: 10 = disabled
    let mut enabled=0;
    for i in 0..128 {
        let a0=u16::from_le_bytes([oam[i*8],oam[i*8+1]]);
        if (a0>>8)&3 != 2 { enabled+=1; }
    }
    println!("OAM non-disabled slots: {}", enabled);

    let trials: &[(&str, u16, u16, u16, bool, bool)] = &[
        // name, dispcnt, bldcnt, mosaic, clear_bg_mos, enable_all_bg_mos handled below
        ("baseline", disc, bld, mos, false, false),
        ("+BG1", disc|0x0200, bld, mos, false, false),
        ("+OBJ", disc|0x1000, bld, mos, false, false),
        ("+BG1+OBJ", disc|0x1200, bld, mos, false, false),
        ("BG1 only nomos", 0x0200, 0, mos, true, false),
        ("all BG nomos no blend", 0x0F00, 0, mos, true, false),
        ("BG2+BG3 nomos blend", 0x0C00, bld, mos, true, false),
        ("force MOS 0", disc, bld, 0, false, false),
        ("force MOS 3x3", disc, bld, 0x0022, false, false),
        ("no blend", disc, 0, mos, false, false),
        ("scroll0", disc, bld, mos, false, true),
    ];

    for (name, d, b, m, clear_mos, scroll0) in trials {
        h.0.bus.ppu.dispcnt = *d;
        h.0.bus.ppu.bgcnt = bgcnt;
        h.0.bus.ppu.mosaic = *m;
        h.0.bus.ppu.bldcnt = *b;
        h.0.bus.ppu.bldalpha = alpha;
        h.0.bus.ppu.bghofs = if *scroll0 { [0;4] } else { hofs };
        h.0.bus.ppu.bgvofs = if *scroll0 { [0;4] } else { vofs };
        if *clear_mos {
            for i in 0..4 { h.0.bus.ppu.bgcnt[i] &= !0x40; }
        }
        // re-init affine latches if needed
        for line in 0..160u16 {
            h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
        }
        let fb = gba_emu::gba_framebuffer(&h);
        let (hit, tot) = residual_hits(fb, &r, 15, 15);
        println!("{:<28} peq={:.6} res_hit={}/{} ({:.1}%)",
            name, peq(fb, &r), hit, tot, 100.0*hit as f64/tot as f64);
    }
}
