fn peq(a: &[u32], b: &[u8]) -> f64 {
    let n = a.len().min(b.len()/4);
    let mut eq = 0usize;
    for i in 0..n {
        let e = a[i];
        let r = b[i*4] as u32 | ((b[i*4+1] as u32)<<8) | ((b[i*4+2] as u32)<<16) | ((b[i*4+3] as u32)<<24);
        if e == r { eq += 1; }
    }
    eq as f64 / n as f64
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
    for f in 0..692u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    // now at end of f691
    let ref_fb = std::fs::read(".framedumps/ang_rechk_s/frame_00691.rgba").unwrap();
    let emu_fb = gba_emu::gba_framebuffer(&h).to_vec();
    println!("baseline peq={:.6}", peq(&emu_fb, &ref_fb));

    // Snapshot PPU-visible memory
    let vram = h.0.bus.vram.clone();
    let pal = h.0.bus.palette.clone();
    let oam = h.0.bus.oam.clone();

    // We'll re-render via mutating mosaic and calling render
    // Try mosaic values around 0xEE
    for mos in [0x00FFu16, 0x00EE, 0x00DD, 0x0E0E, 0x0F0F, 0xEE00, 0x0E0E] {
        h.0.bus.ppu.mosaic = mos;
        for line in 0..160u16 {
            h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
        }
        let fb = gba_emu::gba_framebuffer(&h);
        println!("mos={:04X} peq={:.6} uniq={}", mos, peq(fb, &ref_fb), {
            let mut s=std::collections::HashSet::new();
            for &p in fb { s.insert(p&0xFFFFFF); }
            s.len()
        });
    }

    // Try toggling mosaic bits on BGs
    h.0.bus.ppu.mosaic = 0x00EE;
    let bgcnt = h.0.bus.ppu.bgcnt;
    for mask in [0u16, 0x40] {
        for bg in 0..4 {
            // restore
            h.0.bus.ppu.bgcnt = bgcnt;
            if mask == 0 {
                h.0.bus.ppu.bgcnt[bg] &= !0x40;
            } else {
                h.0.bus.ppu.bgcnt[bg] |= 0x40;
            }
            for line in 0..160u16 {
                h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
            }
            let fb = gba_emu::gba_framebuffer(&h);
            println!("bg{} mosaic_force={:02X} peq={:.6}", bg, mask, peq(fb, &ref_fb));
        }
    }
    // all mosaic off
    h.0.bus.ppu.bgcnt = bgcnt;
    for bg in 0..4 { h.0.bus.ppu.bgcnt[bg] &= !0x40; }
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
    }
    println!("all mosaic off peq={:.6}", peq(gba_emu::gba_framebuffer(&h), &ref_fb));

    // all mosaic on
    h.0.bus.ppu.bgcnt = bgcnt;
    for bg in 0..4 { h.0.bus.ppu.bgcnt[bg] |= 0x40; }
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
    }
    println!("all mosaic on peq={:.6}", peq(gba_emu::gba_framebuffer(&h), &ref_fb));

    // blend off
    h.0.bus.ppu.bgcnt = bgcnt;
    h.0.bus.ppu.mosaic = 0xEE;
    let bld = h.0.bus.ppu.bldcnt;
    h.0.bus.ppu.bldcnt = 0;
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
    }
    println!("blend off peq={:.6}", peq(gba_emu::gba_framebuffer(&h), &ref_fb));
    h.0.bus.ppu.bldcnt = bld;

    // Try EVA/EVB variants
    for eva in 0..17u16 {
        for evb in [0u16, 8, 15, 16] {
            h.0.bus.ppu.bldalpha = eva | (evb << 8);
            for line in 0..160u16 {
                h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
            }
            let p = peq(gba_emu::gba_framebuffer(&h), &ref_fb);
            if p > 0.93 {
                println!("EVA={} EVB={} peq={:.6}", eva, evb, p);
            }
        }
    }
}
