/// Try first-opaque-in-block mosaic and other hold variants on fullres composite.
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
fn peq(img: &[(u8, u8, u8)], ora: &[(u8, u8, u8)]) -> f64 {
    let mut eq = 0;
    for i in 0..240 * 160 {
        if img[i] == ora[i] {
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
    let vram = h.0.bus.vram.clone();
    let pal = h.0.bus.palette.clone();
    let oam = h.0.bus.oam.clone();
    let base_cnt = h.0.bus.ppu.bgcnt;
    let base_mos = h.0.bus.ppu.mosaic;
    let base_bc = h.0.bus.ppu.bldcnt;
    let base_ba = h.0.bus.ppu.bldalpha;

    // Fullres composite (same blend, no mos)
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

    // Also per-layer fullres
    let mut layers = vec![];
    h.0.bus.ppu.bldcnt = 0;
    for bg in 0..4 {
        h.0.bus.ppu.dispcnt = (h.0.bus.ppu.dispcnt & !0x1F00) | (1 << (8 + bg));
        for line in 0..160u16 {
            h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
        }
        layers.push(
            (0..240 * 160)
                .map(|i| rgb(gba_emu::gba_framebuffer(&h)[i]))
                .collect::<Vec<_>>(),
        );
    }
    // restore
    h.0.bus.ppu.dispcnt = 0x0D00;
    h.0.bus.ppu.bldcnt = base_bc;
    h.0.bus.ppu.bldalpha = base_ba;
    h.0.bus.ppu.bgcnt = base_cnt;
    h.0.bus.ppu.mosaic = base_mos;

    let n = 15usize;
    let bd = (0u8, 0u8, 0u8);

    // Variant: upper-left (baseline post)
    let mut v_ul = vec![(0u8, 0u8, 0u8); 240 * 160];
    for y in 0..160 {
        for x in 0..240 {
            let sx = x / n * n;
            let sy = y / n * n;
            v_ul[y * 240 + x] = full[sy * 240 + sx];
        }
    }
    println!("post upper-left: {:.6}", peq(&v_ul, &ora));

    // Variant: first opaque in H block (V still upper-left), fill block
    let mut v_fo = vec![bd; 240 * 160];
    for y in 0..160 {
        let sy = y / n * n;
        for bx in (0..240).step_by(n) {
            let mut col = bd;
            for x in bx..(bx + n).min(240) {
                let c = full[sy * 240 + x];
                if c != bd {
                    col = c;
                    break;
                }
            }
            for x in bx..(bx + n).min(240) {
                v_fo[y * 240 + x] = col;
            }
        }
    }
    println!("post first-opaque-H @V-origin-row: {:.6}", peq(&v_fo, &ora));

    // Variant: first opaque scanning full 2d block
    let mut v_fo2 = vec![bd; 240 * 160];
    for by in (0..160).step_by(n) {
        for bx in (0..240).step_by(n) {
            let mut col = bd;
            's: for y in by..(by + n).min(160) {
                for x in bx..(bx + n).min(240) {
                    let c = full[y * 240 + x];
                    if c != bd {
                        col = c;
                        break 's;
                    }
                }
            }
            for y in by..(by + n).min(160) {
                for x in bx..(bx + n).min(240) {
                    v_fo2[y * 240 + x] = col;
                }
            }
        }
    }
    println!("post first-opaque-2d: {:.6}", peq(&v_fo2, &ora));

    // Variant: running hold - at each pixel if opaque update hold (reset each block)
    let mut v_rh = vec![bd; 240 * 160];
    for y in 0..160 {
        let sy = y / n * n;
        let mut hold = bd;
        for x in 0..240 {
            if x % n == 0 {
                hold = full[sy * 240 + x];
            } else {
                let c = full[sy * 240 + x];
                if c != bd {
                    hold = c;
                }
            }
            v_rh[y * 240 + x] = hold;
        }
    }
    println!("post running-hold-opaque on V-origin: {:.6}", peq(&v_rh, &ora));

    // Variant: per-x fullres y-mosaic only, then H running hold on output
    let mut v_hm = vec![bd; 240 * 160];
    for y in 0..160 {
        let sy = y / n * n;
        let mut hold = bd;
        for x in 0..240 {
            if x % n == 0 {
                hold = full[sy * 240 + x];
            }
            // always sample current x for hold update if we want impure H
            let c = full[sy * 240 + x];
            if x % n == 0 {
                hold = c;
            } else if c != bd {
                hold = c;
            }
            v_hm[y * 240 + x] = hold;
        }
    }
    println!("post H-running (same): {:.6}", peq(&v_hm, &ora));

    // Most interesting: use FULL y (no V mos on fullres), apply only H first-opaque
    // No that's wrong.
    
    // Per-layer first-opaque then compose roughly
    // BG3 is main. Try first-opaque on BG3 fullres only
    let bg3 = &layers[3];
    let mut v_b3 = vec![bd; 240 * 160];
    for y in 0..160 {
        let sy = y / n * n;
        for bx in (0..240).step_by(n) {
            let mut col = bd;
            for x in bx..(bx + n).min(240) {
                let c = bg3[sy * 240 + x];
                if c != bd {
                    col = c;
                    break;
                }
            }
            for x in bx..(bx + n).min(240) {
                v_b3[y * 240 + x] = col;
            }
        }
    }
    println!("BG3 first-opaque-H: {:.6}", peq(&v_b3, &ora));
    let row: Vec<_> = (15..30).map(|x| v_b3[45 * 240 + x]).collect();
    println!("  row45: {row:?}");
    let rowf: Vec<_> = (15..30).map(|x| bg3[45 * 240 + x]).collect();
    println!("  BG3 full row45: {rowf:?}");
    let rowo: Vec<_> = (15..30).map(|x| ora[45 * 240 + x]).collect();
    println!("  ora row45: {rowo:?}");

    // Check: is ora tan equal to ANY pixel in the N=15 block of fullres at ANY y in V block?
    let mut hit_block = 0;
    let mut hit_vblock_anyx = 0;
    let mut res = 0;
    for y in 0..160 {
        for x in 0..240 {
            if v_ul[y * 240 + x] != ora[y * 240 + x] {
                // residual of pure UL vs ora
                res += 1;
                let ox = x / n * n;
                let oy = y / n * n;
                let mut hb = false;
                for yy in oy..(oy + n).min(160) {
                    for xx in ox..(ox + n).min(240) {
                        if full[yy * 240 + xx] == ora[y * 240 + x] {
                            hb = true;
                        }
                    }
                }
                if hb {
                    hit_block += 1;
                }
                let mut hv = false;
                for yy in oy..(oy + n).min(160) {
                    for xx in 0..240 {
                        if full[yy * 240 + xx] == ora[y * 240 + x] {
                            hv = true;
                        }
                    }
                }
                if hv {
                    hit_vblock_anyx += 1;
                }
            }
        }
    }
    println!(
        "UL-residual={res}: ora color in fullres block={hit_block}, in V-block any x={hit_vblock_anyx}"
    );

    // Dump where tan first appears in fullres around the area
    println!("fullres tan locations near x0-80 y30-60:");
    for y in 30..60 {
        for x in 0..80 {
            if full[y * 240 + x] == (198, 181, 132) {
                print!("({x},{y}) ");
            }
        }
    }
    println!();

    // CRITICAL: compare our current mosaic render peq
    h.0.bus.ppu.bgcnt = base_cnt;
    h.0.bus.ppu.mosaic = 0xEE;
    h.0.bus.ppu.dispcnt = 0x0D00;
    h.0.bus.ppu.bldcnt = base_bc;
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
    }
    let cur: Vec<_> = (0..240 * 160)
        .map(|i| rgb(gba_emu::gba_framebuffer(&h)[i]))
        .collect();
    println!("current emu peq: {:.6}", peq(&cur, &ora));

    // Try implementing first-opaque in actual BG fetch by modifying approach:
    // For each mosaic block, scan x in block for first non-transparent BG pixel
    // We'll simulate by re-rendering with a custom loop using internal... can't easily.
    
    // Instead: for each layer fullres, apply first-opaque H + UL V, then priority composite
    fn mos_fo(layer: &[(u8, u8, u8)], n: usize) -> Vec<(u8, u8, u8)> {
        let bd = (0u8, 0, 0);
        let mut out = vec![bd; 240 * 160];
        for y in 0..160 {
            let sy = y / n * n;
            for bx in (0..240).step_by(n) {
                let mut col = bd;
                for x in bx..(bx + n).min(240) {
                    let c = layer[sy * 240 + x];
                    if c != bd {
                        col = c;
                        break;
                    }
                }
                // if still bd, try other rows in V block
                if col == bd {
                    'f: for yy in sy..(sy + n).min(160) {
                        for x in bx..(bx + n).min(240) {
                            let c = layer[yy * 240 + x];
                            if c != bd {
                                col = c;
                                break 'f;
                            }
                        }
                    }
                }
                for x in bx..(bx + n).min(240) {
                    out[y * 240 + x] = col;
                }
            }
        }
        out
    }
    let m2 = mos_fo(&layers[2], n);
    let m3 = mos_fo(&layers[3], n);
    // Composite: BG2 prio1 over BG3 prio2, with blend BG2→BD EVA0 EVB15 = black when BG2 present
    let mut comp = vec![bd; 240 * 160];
    for i in 0..240 * 160 {
        if m2[i] != bd {
            // blend with BD → black
            comp[i] = bd;
        } else if m3[i] != bd {
            comp[i] = m3[i];
        }
    }
    println!("layer FO composite peq: {:.6}", peq(&comp, &ora));
    let rowc: Vec<_> = (15..30).map(|x| comp[45 * 240 + x]).collect();
    println!("  comp row45: {rowc:?}");
}
