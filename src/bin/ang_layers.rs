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
    let ref_fb = std::fs::read(".framedumps/ang_rechk_s/frame_00691.rgba").unwrap();
    let vram = h.0.bus.vram.clone();
    let pal = h.0.bus.palette.clone();
    let oam = h.0.bus.oam.clone();
    let dispcnt = h.0.bus.ppu.dispcnt;
    let bgcnt = h.0.bus.ppu.bgcnt;
    let mos = h.0.bus.ppu.mosaic;
    println!("DISPCNT={:04X} MOS={:04X} BGs={:04X?}", dispcnt, mos, bgcnt);

    // Render each BG alone
    for only in 0..4usize {
        h.0.bus.ppu.dispcnt = (dispcnt & !0x1F00) | (1 << (8+only));
        h.0.bus.ppu.bldcnt = 0; // no blend
        for line in 0..160u16 {
            h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
        }
        let fb = gba_emu::gba_framebuffer(&h);
        let mut uniq = std::collections::HashSet::new();
        let mut nz = 0usize;
        for &p in fb {
            uniq.insert(p & 0xFFFFFF);
            if p & 0xFFFFFF != 0 { nz += 1; }
        }
        // sample pixels at mosaic origins
        let mh = ((mos & 0xF)+1) as usize;
        let mv = (((mos>>4)&0xF)+1) as usize;
        print!("BG{} alone uniq={} nz={} samples:", only, uniq.len(), nz);
        for (x,y) in [(0,0),(15,45),(16,45),(30,45),(80,45),(0,45),(15,0)] {
            let p = fb[y*240+x];
            print!(" ({},{})={:06X}", x,y, p&0xFFFFFF);
        }
        println!();
    }

    // Full with blend, sample same points vs ref
    h.0.bus.ppu.dispcnt = dispcnt;
    h.0.bus.ppu.bldcnt = 0x2044;
    h.0.bus.ppu.bldalpha = 0x0f00;
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
    }
    let fb = gba_emu::gba_framebuffer(&h);
    println!("full samples vs ref:");
    for (x,y) in [(0,0),(15,45),(16,45),(29,45),(30,45),(80,45),(89,45),(90,45),(112,45)] {
        let e = fb[y*240+x];
        let i = (y*240+x)*4;
        let r = ref_fb[i] as u32 | ((ref_fb[i+1] as u32)<<8) | ((ref_fb[i+2] as u32)<<16);
        println!("  ({},{}) e={:06X} s={:06X} {}", x,y, e&0xFFFFFF, r, if (e&0xFFFFFF)==r {"OK"} else {"DIFF"});
    }

    // Without mosaic on bg2/bg3 - sample raw detail
    h.0.bus.ppu.bgcnt[2] = bgcnt[2] & !0x40;
    h.0.bus.ppu.bgcnt[3] = bgcnt[3] & !0x40;
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
    }
    let fb = gba_emu::gba_framebuffer(&h);
    println!("no-mosaic detail samples:");
    for x in 14..32 {
        let e = fb[45*240+x] & 0xFFFFFF;
        print!(" x{}={:06X}", x, e);
    }
    println!();
    for x in 75..95 {
        let e = fb[45*240+x] & 0xFFFFFF;
        print!(" x{}={:06X}", x, e);
    }
    println!();
}
