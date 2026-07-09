/// For each residual pixel, find nearest fullres source of ora color; cluster offsets.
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
    for f in 0..=691u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    let ora = parse_ppm(&std::fs::read(".framedumps/ang_postA/frame_00691.ppm").unwrap());
    let vram = h.0.bus.vram.clone();
    let pal = h.0.bus.palette.clone();
    let oam = h.0.bus.oam.clone();
    for bg in 0..4 {
        h.0.bus.ppu.bgcnt[bg] &= !0x40;
    }
    h.0.bus.ppu.mosaic = 0;
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
    }
    let full: Vec<_> = (0..240 * 160)
        .map(|i| rgb(gba_emu::gba_framebuffer(&h)[i]))
        .collect();

    // Restore and get mosaiced
    // (bgcnt already no mos)
    let fb = {
        // re-enable mos bits and render
        // use raw from end state - re-run last frame state from h after restore
        h.0.bus.ppu.bgcnt = [
            h.0.bus.ppu.bgcnt[0], // already cleared
            h.0.bus.ppu.bgcnt[1],
            h.0.bus.ppu.bgcnt[2],
            h.0.bus.ppu.bgcnt[3],
        ];
        // Actually need original bgcnt with mos - re-load from known values
        h.0.bus.ppu.bgcnt = [0x1808, 0x1948, 0x1B41, 0x1C42];
        h.0.bus.ppu.mosaic = 0x00EE;
        for line in 0..160u16 {
            h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
        }
        gba_emu::gba_framebuffer(&h).to_vec()
    };

    let n = 15i32;
    use std::collections::HashMap;
    let mut offset_hist: HashMap<(i32, i32), usize> = HashMap::new();
    let mut no_src = 0;
    let mut checked = 0;
    for y in 0..160i32 {
        for x in 0..240i32 {
            let e = rgb(fb[(y * 240 + x) as usize]);
            let o = ora[(y * 240 + x) as usize];
            if e == o {
                continue;
            }
            checked += 1;
            // Search fullres for o within ±32
            let mut best = None;
            for dy in -32..=32 {
                for dx in -32..=32 {
                    let sx = x + dx;
                    let sy = y + dy;
                    if sx < 0 || sy < 0 || sx >= 240 || sy >= 160 {
                        continue;
                    }
                    if full[(sy * 240 + sx) as usize] == o {
                        let dist = dx.abs() + dy.abs();
                        match best {
                            None => best = Some((dist, dx, dy)),
                            Some((d, _, _)) if dist < d => best = Some((dist, dx, dy)),
                            _ => {}
                        }
                    }
                }
            }
            if let Some((_, dx, dy)) = best {
                *offset_hist.entry((dx, dy)).or_insert(0) += 1;
            } else {
                no_src += 1;
            }
        }
    }
    let mut hist: Vec<_> = offset_hist.into_iter().collect();
    hist.sort_by_key(|t| std::cmp::Reverse(t.1));
    println!("residual={checked} no_src_in_±32={no_src}");
    println!("top source offsets (dx,dy) from residual pos:");
    for (off, c) in hist.iter().take(20) {
        println!("  {:?} count={c}", off);
    }

    // Test formula candidates: for each residual, does fullres[f(x,y)] == ora?
    let formulas: &[(&str, fn(i32, i32, i32) -> (i32, i32))] = &[
        ("ul", |x, y, n| (x / n * n, y / n * n)),
        ("ur", |x, y, n| (x / n * n + n - 1, y / n * n)),
        ("ll", |x, y, n| (x / n * n, y / n * n + n - 1)),
        ("center", |x, y, n| (x / n * n + n / 2, y / n * n + n / 2)),
        ("x_plus1_ul", |x, y, n| ((x + 1) / n * n, y / n * n)),
        ("x_as_16", |x, y, _n| (x / 16 * 16, y / 15 * 15)),
        ("v16_h15", |x, y, _n| (x / 15 * 15, y / 16 * 16)),
        ("v16_h16", |x, y, _n| (x / 16 * 16, y / 16 * 16)),
        ("h_prev16", |x, y, _n| {
            // maybe blocks still 16-aligned for H?
            (x / 16 * 16, y / 15 * 15)
        }),
        ("sample_x16_y_ul", |x, y, n| {
            let oy = y / n * n;
            let sx = if x % n == 0 { x } else { x / 16 * 16 };
            (sx, oy)
        }),
    ];
    for (name, f) in formulas {
        let mut eq = 0;
        for y in 0..160i32 {
            for x in 0..240i32 {
                let (mut sx, mut sy) = f(x, y, n);
                sx = sx.clamp(0, 239);
                sy = sy.clamp(0, 159);
                if full[(sy * 240 + sx) as usize] == ora[(y * 240 + x) as usize] {
                    eq += 1;
                }
            }
        }
        println!(
            "formula {name}: peq={:.6}",
            eq as f64 / (240.0 * 160.0)
        );
    }

    // Special: for non-origin H, use fullres at x (no H mos), V mos only — already tried
    // Special: hybrid - origin uses UL, non-origin uses fullres local
    let mut eq = 0;
    for y in 0..160 {
        for x in 0..240 {
            let oy = y / 15 * 15;
            let c = if x % 15 == 0 {
                full[oy * 240 + x]
            } else {
                full[oy * 240 + x] // local with V mos only
            };
            if c == ora[y * 240 + x] {
                eq += 1;
            }
        }
    }
    println!(
        "V-only mos: peq={:.6}",
        eq as f64 / (240.0 * 160.0)
    );
}
