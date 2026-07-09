/// Test mosaic transparency hybrid: if origin transparent, sample local x.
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
fn peq(fb: &[u32], ora: &[(u8, u8, u8)]) -> f64 {
    let mut eq = 0;
    for i in 0..240 * 160 {
        if rgb(fb[i]) == ora[i] {
            eq += 1;
        }
    }
    eq as f64 / (240.0 * 160.0)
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
    let base = peq(gba_emu::gba_framebuffer(&h), &ora);
    println!("baseline peq={base:.6}");

    // Patch text BG mosaic in place by temporarily modifying ppu render path via
    // re-implementing a simplified composite from layers with hybrid mosaic.
    let vram = h.0.bus.vram.clone();
    let pal = h.0.bus.palette.clone();
    let oam = h.0.bus.oam.clone();
    let base_cnt = h.0.bus.ppu.bgcnt;
    let base_dc = h.0.bus.ppu.dispcnt;
    let base_bc = h.0.bus.ppu.bldcnt;
    let base_ba = h.0.bus.ppu.bldalpha;
    let n = 15usize;

    // Get per-BG fullres layers
    h.0.bus.ppu.bldcnt = 0;
    let mut layers = vec![];
    for bg in 0..4 {
        h.0.bus.ppu.dispcnt = (base_dc & !0x1F00) | (1 << (8 + bg));
        for b in 0..4 {
            h.0.bus.ppu.bgcnt[b] = base_cnt[b] & !0x40;
        }
        h.0.bus.ppu.mosaic = 0;
        for line in 0..160u16 {
            h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
        }
        layers.push(
            (0..240 * 160)
                .map(|i| rgb(gba_emu::gba_framebuffer(&h)[i]))
                .collect::<Vec<_>>(),
        );
    }
    let bd = (0u8, 0, 0);
    // Hybrid: for each layer with mosaic, if fullres[origin]==bd use fullres[x] else fullres[origin]
    // V always origin
    let mos_flags = [false, true, true, true]; // from bgcnt
    // actual: BG0 mos=0, BG1=1, BG2=1, BG3=1
    let mut mlayers = vec![];
    for bg in 0..4 {
        let mut out = vec![bd; 240 * 160];
        if !mos_flags[bg] || (base_dc & (1 << (8 + bg))) == 0 {
            out = layers[bg].clone();
        } else {
            for y in 0..160 {
                let oy = y / n * n;
                for x in 0..240 {
                    let ox = x / n * n;
                    let origin = layers[bg][oy * 240 + ox];
                    let local = layers[bg][oy * 240 + x]; // V-mosaicked local H
                    // hybrid A: if origin transparent, use local
                    out[y * 240 + x] = if origin == bd { local } else { origin };
                }
            }
        }
        mlayers.push(out);
    }
    // Composite with blend: BG2 prio1, BG3 prio2, BG0 prio0; blend BG2 1st with BD 2nd EVA0 EVB15
    // DISPCNT enables BG0,BG2,BG3
    let mut comp = vec![bd; 240 * 160];
    for i in 0..240 * 160 {
        // priority order: lower prio number on top. BG0 p0, BG2 p1, BG3 p2
        let mut top = bd;
        let mut top_layer = 5u8;
        let mut bot = bd;
        let mut bot_layer = 5u8;
        for (bg, prio) in [(0usize, 0u8), (2, 1), (3, 2)] {
            if (base_dc & (1 << (8 + bg))) == 0 {
                continue;
            }
            let c = mlayers[bg][i];
            if c == bd {
                continue;
            }
            if top_layer == 5 || prio < {
                // use layer index as prio from cnt
                let p = (base_cnt[bg] & 3) as u8;
                p
            } {
                bot = top;
                bot_layer = top_layer;
                top = c;
                top_layer = bg as u8;
            } else if bot_layer == 5 {
                bot = c;
                bot_layer = bg as u8;
            }
        }
        // fix priority properly
        let _ = (top, bot, top_layer, bot_layer);
    }
    // redo composite carefully
    for i in 0..240 * 160 {
        // collect candidates
        let mut cands: Vec<(u8, (u8, u8, u8), u8)> = vec![]; // prio, color, layer
        for bg in [0usize, 2, 3] {
            if (base_dc & (1 << (8 + bg))) == 0 {
                continue;
            }
            let c = mlayers[bg][i];
            if c == bd {
                continue;
            }
            let prio = (base_cnt[bg] & 3) as u8;
            cands.push((prio, c, bg as u8));
        }
        cands.sort_by_key(|t| (t.0, t.2)); // lower prio first, then lower bg
        let (top_c, top_l) = if let Some(&(_, c, l)) = cands.first() {
            (c, l)
        } else {
            (bd, 5)
        };
        let (bot_c, bot_l) = if cands.len() > 1 {
            (cands[1].1, cands[1].2)
        } else {
            (bd, 5)
        };
        // blend
        let effect = (base_bc >> 6) & 3;
        let is1 = |l: u8| base_bc & (1 << l) != 0;
        let is2 = |l: u8| base_bc & (1 << (8 + l)) != 0;
        let is2bd = base_bc & (1 << 13) != 0;
        if effect == 1 && top_l < 5 && is1(top_l) {
            let bot_ok = if bot_l < 5 {
                is2(bot_l)
            } else {
                is2bd
            };
            if bot_ok {
                // EVA=0 EVB=15 → pure bot (bd if bot is bd)
                let bot_col = if bot_l < 5 { bot_c } else { bd };
                let eva = (base_ba & 0x1F).min(16) as u32;
                let evb = ((base_ba >> 8) & 0x1F).min(16) as u32;
                // encode blend
                let to5 = |v: u8| (v >> 3) as u32;
                let from5 = |v: u32| {
                    let v = v.min(31) as u8;
                    (v << 3) | (v >> 2)
                };
                let r = from5((to5(top_c.0) * eva + to5(bot_col.0) * evb) / 16);
                let g = from5((to5(top_c.1) * eva + to5(bot_col.1) * evb) / 16);
                let b = from5((to5(top_c.2) * eva + to5(bot_col.2) * evb) / 16);
                comp[i] = (r, g, b);
                continue;
            }
        }
        comp[i] = top_c;
    }
    let mut eq = 0;
    for i in 0..240 * 160 {
        if comp[i] == ora[i] {
            eq += 1;
        }
    }
    println!(
        "hybrid origin-transp→local peq={:.6}",
        eq as f64 / (240.0 * 160.0)
    );
    let row: Vec<_> = (15..30).map(|x| comp[45 * 240 + x]).collect();
    println!("row45: {row:?}");
    let rowo: Vec<_> = (15..30).map(|x| ora[45 * 240 + x]).collect();
    println!("ora:   {rowo:?}");

    // Hybrid B: always use first opaque in H span of V-origin row
    for bg in 0..4 {
        if !mos_flags[bg] {
            continue;
        }
        for y in 0..160 {
            let oy = y / n * n;
            for bx in (0..240).step_by(n) {
                let mut col = bd;
                for x in bx..(bx + n).min(240) {
                    let c = layers[bg][oy * 240 + x];
                    if c != bd {
                        col = c;
                        break;
                    }
                }
                for x in bx..(bx + n).min(240) {
                    mlayers[bg][y * 240 + x] = col;
                }
            }
        }
    }
    // recompose
    for i in 0..240 * 160 {
        let mut cands: Vec<(u8, (u8, u8, u8), u8)> = vec![];
        for bg in [0usize, 2, 3] {
            if (base_dc & (1 << (8 + bg))) == 0 {
                continue;
            }
            let c = mlayers[bg][i];
            if c == bd {
                continue;
            }
            cands.push(((base_cnt[bg] & 3) as u8, c, bg as u8));
        }
        cands.sort_by_key(|t| (t.0, t.2));
        let (top_c, top_l) = cands.first().map(|t| (t.1, t.2)).unwrap_or((bd, 5));
        let bot_c = cands.get(1).map(|t| t.1).unwrap_or(bd);
        let bot_l = cands.get(1).map(|t| t.2).unwrap_or(5);
        let effect = (base_bc >> 6) & 3;
        let is1 = |l: u8| base_bc & (1 << l) != 0;
        let is2 = |l: u8| base_bc & (1 << (8 + l)) != 0;
        let is2bd = base_bc & (1 << 13) != 0;
        if effect == 1 && top_l < 5 && is1(top_l) {
            let bot_ok = if bot_l < 5 { is2(bot_l) } else { is2bd };
            if bot_ok {
                let bot_col = if bot_l < 5 { bot_c } else { bd };
                let eva = (base_ba & 0x1F).min(16) as u32;
                let evb = ((base_ba >> 8) & 0x1F).min(16) as u32;
                let to5 = |v: u8| (v >> 3) as u32;
                let from5 = |v: u32| {
                    let v = v.min(31) as u8;
                    (v << 3) | (v >> 2)
                };
                comp[i] = (
                    from5((to5(top_c.0) * eva + to5(bot_col.0) * evb) / 16),
                    from5((to5(top_c.1) * eva + to5(bot_col.1) * evb) / 16),
                    from5((to5(top_c.2) * eva + to5(bot_col.2) * evb) / 16),
                );
                continue;
            }
        }
        comp[i] = top_c;
    }
    eq = 0;
    for i in 0..240 * 160 {
        if comp[i] == ora[i] {
            eq += 1;
        }
    }
    println!(
        "first-opaque-H peq={:.6}",
        eq as f64 / (240.0 * 160.0)
    );
}
