/// VRAM/pal/reg delta f690→f691; find where oracle tan is sampled from.
fn parse_ppm(ppm: &[u8]) -> Vec<(u8, u8, u8)> {
    assert_eq!(&ppm[0..3], b"P6\n");
    let mut pos = 3usize;
    let mut tokens = 0u32;
    while tokens < 3 && pos < ppm.len() {
        while pos < ppm.len() && ppm[pos].is_ascii_whitespace() {
            pos += 1;
        }
        if pos < ppm.len() && ppm[pos] == b'#' {
            while pos < ppm.len() && ppm[pos] != b'\n' {
                pos += 1;
            }
            continue;
        }
        while pos < ppm.len() && !ppm[pos].is_ascii_whitespace() {
            pos += 1;
        }
        tokens += 1;
    }
    if pos < ppm.len() {
        pos += 1;
    }
    let data = &ppm[pos..];
    (0..240 * 160)
        .map(|i| (data[i * 3], data[i * 3 + 1], data[i * 3 + 2]))
        .collect()
}
fn rgb(p: u32) -> (u8, u8, u8) {
    ((p & 0xFF) as u8, ((p >> 8) & 0xFF) as u8, ((p >> 16) as u8))
}
fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32, u16)> = vec![
        (150, 0x008),
        (170, 0x000),
        (250, 0x001),
        (270, 0x000),
        (350, 0x001),
        (370, 0x000),
        (450, 0x001),
        (470, 0x000),
        (550, 0x001),
        (570, 0x000),
        (650, 0x001),
        (670, 0x000),
    ];
    let mut ei = 0;
    let mut vram690 = vec![];
    let mut pal690 = vec![];
    let mut oam690 = vec![];
    let mut fb690 = vec![];
    let mut regs690 = String::new();
    for f in 0..=691u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f == 690 {
            vram690 = h.0.bus.vram.clone();
            pal690 = h.0.bus.palette.clone();
            oam690 = h.0.bus.oam.clone();
            fb690 = gba_emu::gba_framebuffer(&h).to_vec();
            let p = &h.0.bus.ppu;
            regs690 = format!(
                "MOS={:04X} DC={:04X} BC={:04X} BA={:04X} BY={:04X} bgcnt={:04X},{:04X},{:04X},{:04X} hofs={:?} vofs={:?}",
                p.mosaic, p.dispcnt, p.bldcnt, p.bldalpha, p.bldy,
                p.bgcnt[0], p.bgcnt[1], p.bgcnt[2], p.bgcnt[3],
                p.bghofs, p.bgvofs
            );
        }
    }
    let p = &h.0.bus.ppu;
    println!("f690: {regs690}");
    println!(
        "f691: MOS={:04X} DC={:04X} BC={:04X} BA={:04X} BY={:04X} bgcnt={:04X},{:04X},{:04X},{:04X} hofs={:?} vofs={:?}",
        p.mosaic, p.dispcnt, p.bldcnt, p.bldalpha, p.bldy,
        p.bgcnt[0], p.bgcnt[1], p.bgcnt[2], p.bgcnt[3],
        p.bghofs, p.bgvofs
    );
    let vd = h.0.bus.vram.iter().zip(vram690.iter()).filter(|(a, b)| a != b).count();
    let pd = h.0.bus.palette.iter().zip(pal690.iter()).filter(|(a, b)| a != b).count();
    let od = h.0.bus.oam.iter().zip(oam690.iter()).filter(|(a, b)| a != b).count();
    println!("deltas f690→691: vram_bytes={vd} pal_bytes={pd} oam_bytes={od}");

    // Enable MOS write tracing and re-run 688-695
    let mut h2 = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h2, &rom);
    ei = 0;
    h2.0.bus.trace_io_bld = true;
    for f in 0..=695u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h2, events[ei].1 as u32);
            ei += 1;
        }
        h2.0.bus.evt_log.clear();
        gba_emu::gba_run_frame(&mut h2);
        let _ = gba_emu::gba_take_audio(&mut h2);
        if f >= 685 {
            for e in &h2.0.bus.evt_log {
                if e.starts_with("MOS") || e.starts_with("BLD") {
                    println!("f{f}: {e}");
                }
            }
            // Also any evt
            let mos_events: Vec<_> = h2.0.bus.evt_log.iter().filter(|e| e.contains("MOS") || e.contains("BLD")).cloned().collect();
            if mos_events.is_empty() && f >= 687 && f <= 693 {
                println!("f{f}: (no MOS/BLD writes) MOS_now={:04X}", h2.0.bus.ppu.mosaic);
            }
        }
    }

    // Render f691 fullres, then for each residual find nearest fullres pixel of ora color
    let vram = h.0.bus.vram.clone();
    let pal = h.0.bus.palette.clone();
    let oam = h.0.bus.oam.clone();
    let base_cnt = h.0.bus.ppu.bgcnt;
    for bg in 0..4 {
        h.0.bus.ppu.bgcnt[bg] &= !0x40;
    }
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
    }
    let full: Vec<_> = (0..240 * 160)
        .map(|i| rgb(gba_emu::gba_framebuffer(&h)[i]))
        .collect();
    h.0.bus.ppu.bgcnt = base_cnt;

    let ora = parse_ppm(&std::fs::read(".framedumps/ang_postA/frame_00691.ppm").unwrap());
    let fb = {
        // re-render with mosaic
        h.0.bus.ppu.mosaic = 0x00EE;
        for line in 0..160u16 {
            h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
        }
        gba_emu::gba_framebuffer(&h).to_vec()
    };

    // For first tan residual, search nearest fullres match
    let tc = (198u8, 181, 132);
    let mut found = vec![];
    for y in 0..160i32 {
        for x in 0..240i32 {
            if full[(y * 240 + x) as usize] == tc {
                let dist = (x - 16).abs() + (y - 45).abs();
                found.push((dist, x, y));
            }
        }
    }
    found.sort();
    println!("nearest fullres tan to (16,45): {:?}", &found[..found.len().min(10)]);

    // Hypothesis: H mosaic uses (x % n == 0) sample else PREVIOUS pixel's OUTPUT (running hold)
    // That's same as upper-left for continuous.
    // Hypothesis: transparent pixels don't cover - but we sample origin which is transparent,
    // so lower layer shows at each x independently with ITS mosaic.
    
    // Wait - KEY INSIGHT from put(): if mosaicked BG3 is transparent at origin,
    // we skip put for ALL x in block. Lower layer BG2 also mosaicked transparent.
    // Result BD black.
    //
    // But what if hardware does: for each screen x, compute mos_x, fetch.
    // If transparent, fall through to next layer which is fetched at screen x (or its own mos)?
    // Same if both mosaicked.
    //
    // What if non-mosaic BG0 is behind and has content we don't have?
    // BG0 empty in our emu.
    
    // Enable BG1 (has content!) even though DISPCNT says off - maybe DISPCNT wrong?
    h.0.bus.ppu.dispcnt = 0x0F00; // all BGs
    h.0.bus.ppu.mosaic = 0x00EE;
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
    }
    let mut eq = 0;
    let fb2 = gba_emu::gba_framebuffer(&h);
    for i in 0..240 * 160 {
        if rgb(fb2[i]) == ora[i] {
            eq += 1;
        }
    }
    println!(
        "force all BGs peq={:.6}",
        eq as f64 / (240.0 * 160.0)
    );
    let row: Vec<_> = (15..30).map(|x| rgb(fb2[45 * 240 + x])).collect();
    println!("all-BG row45: {row:?}");

    // BG1 alone with mosaic
    h.0.bus.ppu.dispcnt = 0x0200;
    h.0.bus.ppu.bldcnt = 0;
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
    }
    let row1: Vec<_> = (15..30).map(|x| rgb(gba_emu::gba_framebuffer(&h)[45 * 240 + x])).collect();
    println!("BG1 alone mos row45: {row1:?}");
    
    // BG1 without mosaic
    h.0.bus.ppu.bgcnt[1] &= !0x40;
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
    }
    let row1f: Vec<_> = (15..30).map(|x| rgb(gba_emu::gba_framebuffer(&h)[45 * 240 + x])).collect();
    println!("BG1 alone full row45: {row1f:?}");

    // Check if ora tan matches BG1 somewhere
    h.0.bus.ppu.bgcnt = base_cnt;
    h.0.bus.ppu.dispcnt = 0x0200;
    h.0.bus.ppu.mosaic = 0;
    for bg in 0..4 { h.0.bus.ppu.bgcnt[bg] &= !0x40; }
    h.0.bus.ppu.bgcnt[1] = base_cnt[1] & !0x40;
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
    }
    let bg1full: Vec<_> = (0..240*160).map(|i| rgb(gba_emu::gba_framebuffer(&h)[i])).collect();
    let mut bg1_tan = 0;
    for c in &bg1full { if *c == tc { bg1_tan += 1; } }
    println!("BG1 fullres tan pixels: {bg1_tan}");
    
    // Match residual ora color to BG1 fullres at same pos / origin
    let mut same = 0;
    let mut origin = 0;
    let mut res = 0;
    for y in 0..160 {
        for x in 0..240 {
            if rgb(fb[y*240+x]) != ora[y*240+x] {
                res += 1;
                if bg1full[y*240+x] == ora[y*240+x] { same += 1; }
                let ox = x/15*15; let oy = y/15*15;
                if bg1full[oy*240+ox] == ora[y*240+x] { origin += 1; }
            }
        }
    }
    println!("res ora==bg1full@pos: {same}/{res} @origin: {origin}");
}
