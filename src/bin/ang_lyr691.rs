fn peq(a: &[u32], b: &[u8]) -> f64 {
    let n = a.len().min(b.len() / 4);
    let mut eq = 0usize;
    for i in 0..n {
        let r = b[i * 4] as u32
            | ((b[i * 4 + 1] as u32) << 8)
            | ((b[i * 4 + 2] as u32) << 16)
            | ((b[i * 4 + 3] as u32) << 24);
        if a[i] == r {
            eq += 1;
        }
    }
    eq as f64 / n as f64
}

fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let events: Vec<(u32, u16)> = vec![
        (150, 0x008), (170, 0x000), (250, 0x001), (270, 0x000),
        (350, 0x001), (370, 0x000), (450, 0x001), (470, 0x000),
        (550, 0x001), (570, 0x000), (650, 0x001), (670, 0x000),
    ];
    let ref_fb = std::fs::read(".framedumps/ang_rechk_s/frame_00691.rgba").unwrap();

    // Reach f691 end state, then re-render with various masks
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut ei = 0usize;
    for f in 0..=691u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    let vram = h.0.bus.vram.clone();
    let pal = h.0.bus.palette.clone();
    let oam = h.0.bus.oam.clone();
    let ppu_snap = (
        h.0.bus.ppu.dispcnt,
        h.0.bus.ppu.bgcnt,
        h.0.bus.ppu.mosaic,
        h.0.bus.ppu.bldcnt,
        h.0.bus.ppu.bldalpha,
        h.0.bus.ppu.bldy,
        h.0.bus.ppu.bghofs,
        h.0.bus.ppu.bgvofs,
    );
    println!(
        "regs DISPCNT={:04X} MOS={:04X} BLD={:04X}/{:04X} BG0HOFS={} BG0VOFS={} BG2={:04X} BG3={:04X}",
        ppu_snap.0, ppu_snap.2, ppu_snap.3, ppu_snap.4,
        ppu_snap.6[0], ppu_snap.7[0], ppu_snap.1[2], ppu_snap.1[3]
    );
    println!("baseline peq={:.6}", peq(gba_emu::gba_framebuffer(&h), &ref_fb));

    let trials: &[(&str, u16, u16)] = &[
        ("as-is", ppu_snap.0, ppu_snap.3),
        ("bg0 only", 0x0100, 0),
        ("bg1 only", 0x0200, 0),
        ("bg2 only", 0x0400, 0),
        ("bg3 only", 0x0800, 0),
        ("bg0+bg3", 0x0900, 0),
        ("bg2+bg3", 0x0C00, 0),
        ("bg0+bg2+bg3 no blend", 0x0D00, 0),
        ("bg0+bg2+bg3 blend", 0x0D00, ppu_snap.3),
        ("all no blend", 0x1F00, 0),
        ("bg3 no mos", 0x0800, 0),
    ];
    for (name, disc, bld) in trials {
        h.0.bus.ppu.dispcnt = *disc;
        h.0.bus.ppu.bldcnt = *bld;
        h.0.bus.ppu.mosaic = ppu_snap.2;
        h.0.bus.ppu.bgcnt = ppu_snap.1;
        if *name == "bg3 no mos" {
            h.0.bus.ppu.bgcnt[3] &= !0x40;
        }
        for line in 0..160u16 {
            h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
        }
        let fb = gba_emu::gba_framebuffer(&h);
        // unique colors
        let mut s = std::collections::HashSet::new();
        for &p in fb {
            s.insert(p & 0xFFFFFF);
        }
        // sample pixel (16,45)
        let px = fb[45 * 240 + 16];
        let px2 = fb[45 * 240 + 15];
        let px3 = fb[45 * 240 + 80];
        println!(
            "{:<28} peq={:.6} uniq={} (15,45)={:06X} (16,45)={:06X} (80,45)={:06X}",
            name,
            peq(fb, &ref_fb),
            s.len(),
            px2 & 0xFFFFFF,
            px & 0xFFFFFF,
            px3 & 0xFFFFFF
        );
    }

    // Dump BG0 map non-empty entries
    h.0.bus.ppu.dispcnt = 0x0100;
    h.0.bus.ppu.bldcnt = 0;
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
    }
    let fb = gba_emu::gba_framebuffer(&h);
    let mut nz = 0usize;
    let mut samples = Vec::new();
    for y in 0..160 {
        for x in 0..240 {
            let p = fb[y * 240 + x] & 0xFFFFFF;
            if p != 0 {
                nz += 1;
                if samples.len() < 20 {
                    samples.push((x, y, p));
                }
            }
        }
    }
    println!("BG0 non-black pixels: {} samples={:?}", nz, samples);

    // BG2 alone no blend
    h.0.bus.ppu.dispcnt = 0x0400;
    h.0.bus.ppu.bldcnt = 0;
    h.0.bus.ppu.bgcnt = ppu_snap.1;
    h.0.bus.ppu.mosaic = ppu_snap.2;
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
    }
    let fb = gba_emu::gba_framebuffer(&h);
    let mut nz = 0usize;
    let mut tan = 0usize;
    let mut samples = Vec::new();
    for y in 0..160 {
        for x in 0..240 {
            let p = fb[y * 240 + x] & 0xFFFFFF;
            if p != 0 {
                nz += 1;
                // tan approx 0xC6B584 = 198,181,132 little = RR=C6 GG=B5 BB=84
                if p == 0x84B5C6 {
                    tan += 1;
                }
                if samples.len() < 15 {
                    samples.push((x, y, p));
                }
            }
        }
    }
    println!("BG2 (no blend) non-black: {} tan-ish={} samples={:?}", nz, tan, samples);
    let px = fb[45 * 240 + 16] & 0xFFFFFF;
    println!("BG2 (16,45)={:06X}", px);

    // BG2 no mosaic no blend
    h.0.bus.ppu.bgcnt[2] &= !0x40;
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
    }
    let fb = gba_emu::gba_framebuffer(&h);
    let px = fb[45 * 240 + 16] & 0xFFFFFF;
    let px15 = fb[45 * 240 + 15] & 0xFFFFFF;
    let mut nz = 0usize;
    for p in fb.iter() {
        if p & 0xFFFFFF != 0 {
            nz += 1;
        }
    }
    println!("BG2 nomos (15,45)={:06X} (16,45)={:06X} nz={}", px15, px, nz);
}
