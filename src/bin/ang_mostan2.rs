/// Hunt origin of residual tan color (198,181,132) at f691.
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
fn enc5(c: u16) -> (u8, u8, u8) {
    let r = (c & 0x1F) as u8;
    let g = ((c >> 5) & 0x1F) as u8;
    let b = ((c >> 10) & 0x1F) as u8;
    ((r << 3) | (r >> 2), (g << 3) | (g >> 2), (b << 3) | (b >> 2))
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
    for f in 0..=691u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    let target = (198u8, 181u8, 132u8);
    let ora = parse_ppm(&std::fs::read(".framedumps/ang_postA/frame_00691.ppm").unwrap());
    let ora690 = parse_ppm(&std::fs::read(".framedumps/ang_postA/frame_00690.ppm").unwrap());

    // Is target in palette?
    let mut pal_hits = vec![];
    for i in 0..256 {
        let c = u16::from_le_bytes([h.0.bus.palette[i * 2], h.0.bus.palette[i * 2 + 1]]);
        if enc5(c) == target {
            pal_hits.push((i, c));
        }
    }
    println!("palette exact hits for {:?}: {:?}", target, pal_hits);

    // Closest palette colors
    let mut best = vec![];
    for i in 0..256 {
        let c = u16::from_le_bytes([h.0.bus.palette[i * 2], h.0.bus.palette[i * 2 + 1]]);
        let e = enc5(c);
        let d = (e.0 as i32 - target.0 as i32).pow(2)
            + (e.1 as i32 - target.1 as i32).pow(2)
            + (e.2 as i32 - target.2 as i32).pow(2);
        best.push((d, i, c, e));
    }
    best.sort_by_key(|t| t.0);
    println!("closest pal:");
    for t in best.iter().take(8) {
        println!("  d={} idx={} c={:04X} rgb={:?}", t.0, t.1, t.2, t.3);
    }

    // Count target in ora691 / ora690 / our fb
    let fb = gba_emu::gba_framebuffer(&h).to_vec();
    let cnt_ora = ora.iter().filter(|&&c| c == target).count();
    let cnt_ora690 = ora690.iter().filter(|&&c| c == target).count();
    let cnt_emu = fb.iter().filter(|&&p| rgb(p) == target).count();
    println!("target count: ora691={cnt_ora} ora690={cnt_ora690} emu691={cnt_emu}");

    // fullres render no mosaic
    let vram = h.0.bus.vram.clone();
    let pal = h.0.bus.palette.clone();
    let oam = h.0.bus.oam.clone();
    let base_cnt = h.0.bus.ppu.bgcnt;
    let base_mos = h.0.bus.ppu.mosaic;
    for bg in 0..4 {
        h.0.bus.ppu.bgcnt[bg] &= !0x40;
    }
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
    }
    let full: Vec<_> = (0..240 * 160)
        .map(|i| rgb(gba_emu::gba_framebuffer(&h)[i]))
        .collect();
    let cnt_full = full.iter().filter(|&&c| c == target).count();
    println!("target in fullres (no mos): {cnt_full}");

    // Is target in ora690 at residual positions of 691?
    let mut from690 = 0;
    let mut res_n = 0;
    for y in 0..160 {
        for x in 0..240 {
            if rgb(fb[y * 240 + x]) != ora[y * 240 + x] {
                res_n += 1;
                if ora[y * 240 + x] == ora690[y * 240 + x] {
                    from690 += 1;
                }
            }
        }
    }
    println!("residual ora691==ora690 at same pos: {from690}/{res_n}");

    // For residual, is ora color equal to ora690 at mosaic origin? or nearby?
    let n = 15usize;
    let mut eq690_origin = 0;
    let mut eq690_pos = 0;
    let mut eq690_any_in_block = 0;
    for y in 0..160 {
        for x in 0..240 {
            if rgb(fb[y * 240 + x]) != ora[y * 240 + x] {
                let ox = x / n * n;
                let oy = y / n * n;
                if ora[y * 240 + x] == ora690[oy * 240 + ox] {
                    eq690_origin += 1;
                }
                if ora[y * 240 + x] == ora690[y * 240 + x] {
                    eq690_pos += 1;
                }
                let mut hit = false;
                for by in oy..(oy + n).min(160) {
                    for bx in ox..(ox + n).min(240) {
                        if ora690[by * 240 + bx] == ora[y * 240 + x] {
                            hit = true;
                        }
                    }
                }
                if hit {
                    eq690_any_in_block += 1;
                }
            }
        }
    }
    println!(
        "res ora==ora690@div_origin: {eq690_origin} @pos: {eq690_pos} anywhere_in_block690: {eq690_any_in_block}"
    );

    // Key hypothesis: H mosaic holds PREVIOUS block's last opaque? 
    // Or: mosaic size applied as (x % (n+1))? 
    // Try: for each residual, search where in fullres or ora690 that color appears
    println!("\nSearch fullres/ora690 for first residual color:");
    let rx = 16usize;
    let ry = 45usize;
    let tc = ora[ry * 240 + rx];
    println!("target color at (16,45) = {tc:?}");
    let mut locs_full = vec![];
    let mut locs_o690 = vec![];
    let mut locs_o691 = vec![];
    for y in 0..160 {
        for x in 0..240 {
            if full[y * 240 + x] == tc && locs_full.len() < 5 {
                locs_full.push((x, y));
            }
            if ora690[y * 240 + x] == tc && locs_o690.len() < 5 {
                locs_o690.push((x, y));
            }
            if ora[y * 240 + x] == tc && locs_o691.len() < 5 {
                locs_o691.push((x, y));
            }
        }
    }
    println!("in fullres: {locs_full:?}");
    println!("in ora690: {locs_o690:?}");
    println!("in ora691: {locs_o691:?}");

    // Render each mosaicked BG alone and print row y=45 x=15..30
    h.0.bus.ppu.bgcnt = base_cnt;
    h.0.bus.ppu.mosaic = base_mos;
    h.0.bus.ppu.bldcnt = 0;
    let base_dc = h.0.bus.ppu.dispcnt;
    for bg in [0, 2, 3] {
        h.0.bus.ppu.dispcnt = (base_dc & !0x1F00) | (1 << (8 + bg));
        // with mosaic
        for line in 0..160u16 {
            h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
        }
        let row_m: Vec<_> = (15..30)
            .map(|x| rgb(gba_emu::gba_framebuffer(&h)[45 * 240 + x]))
            .collect();
        // without mosaic
        h.0.bus.ppu.bgcnt[bg] &= !0x40;
        for line in 0..160u16 {
            h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
        }
        let row_f: Vec<_> = (15..30)
            .map(|x| rgb(gba_emu::gba_framebuffer(&h)[45 * 240 + x]))
            .collect();
        h.0.bus.ppu.bgcnt = base_cnt;
        println!("BG{bg} mos row45 x15-29: {row_m:?}");
        println!("BG{bg} full row45 x15-29: {row_f:?}");
    }

    // Composite with mosaic as currently
    h.0.bus.ppu.dispcnt = base_dc;
    h.0.bus.ppu.bldcnt = 0x2044;
    h.0.bus.ppu.bldalpha = 0x0F00;
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
    }
    let row_c: Vec<_> = (15..30)
        .map(|x| rgb(gba_emu::gba_framebuffer(&h)[45 * 240 + x]))
        .collect();
    let row_o: Vec<_> = (15..30).map(|x| ora[45 * 240 + x]).collect();
    println!("composite mos: {row_c:?}");
    println!("oracle:        {row_o:?}");

    // What if blend mode is brightness not alpha? Try BLDY values with mode 2/3
    for mode in [1u16, 2, 3] {
        for ey in 0..=16u16 {
            h.0.bus.ppu.bldcnt = (0x2044 & !0x00C0) | (mode << 6);
            // keep first targets from 0x2044: bits 0-5 = 0x44 & 0x3F = 0x04? 
            // 0x2044: low = 0x44 = BG2+mode bits mixed
            // reconstruct: first targets BG2 (bit2) only from earlier analysis
            h.0.bus.ppu.bldcnt = 0x0004 | (mode << 6) | 0x2000; // BG2 1st, BD 2nd
            h.0.bus.ppu.bldy = ey;
            h.0.bus.ppu.bldalpha = 0x0F00;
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
            let p = eq as f64 / (240.0 * 160.0);
            if p > 0.9271 {
                println!("mode={mode} ey={ey} peq={p:.6}");
            }
        }
    }

    // Critical test: does disabling H mosaic (V only) on BGs improve peq?
    // Simulate by using mos register with H=0 V=14 (0xE0)
    h.0.bus.ppu.bldcnt = 0x2044;
    h.0.bus.ppu.bldalpha = 0x0F00;
    for &(mos, name) in &[
        (0x00EEu16, "HV=15"),
        (0x00E0, "V=15 H=1"),
        (0x000E, "H=15 V=1"),
        (0x0000, "off"),
        (0x00FF, "HV=16"),
        (0x00DD, "HV=14"),
    ] {
        h.0.bus.ppu.mosaic = mos;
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
            "force MOS={mos:04X} ({name}): peq={:.6}",
            eq as f64 / (240.0 * 160.0)
        );
    }
}
