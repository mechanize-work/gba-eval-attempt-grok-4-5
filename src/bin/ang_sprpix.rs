/// Manually decode spr9 pixels and compare to oracle.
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

fn expand(c: u16) -> (u8, u8, u8) {
    let r = (c & 0x1F) as u8;
    let g = ((c >> 5) & 0x1F) as u8;
    let b = ((c >> 10) & 0x1F) as u8;
    let er = (r << 3) | (r >> 2);
    let eg = (g << 3) | (g >> 2);
    let eb = (b << 3) | (b >> 2);
    (er, eg, eb)
}

fn read16(m: &[u8], o: usize) -> u16 {
    m[o] as u16 | ((m[o + 1] as u16) << 8)
}

fn decode_sprite(
    vram: &[u8],
    pal: &[u8],
    tile_base: u32,
    pal_bank: u32,
    sw: i32,
    sh: i32,
    map_1d: bool,
) -> Vec<Option<(u8, u8, u8)>> {
    let mut spr = vec![None; (sw * sh) as usize];
    let tw = sw / 8;
    let th = sh / 8;
    for ty in 0..th {
        for tx in 0..tw {
            let tn = if map_1d {
                tile_base + (ty as u32) * (tw as u32) + (tx as u32)
            } else {
                tile_base + (ty as u32) * 32 + (tx as u32)
            };
            for fy in 0..8 {
                for fx in 0..8 {
                    let toff = 0x10000 + tn * 32 + (fy as u32) * 4 + (fx as u32) / 2;
                    let b = vram[toff as usize];
                    let idx = if fx & 1 != 0 { b >> 4 } else { b & 0xF };
                    if idx == 0 {
                        continue;
                    }
                    let po = (256 + pal_bank * 16 + idx as u32) as usize * 2;
                    let c = read16(pal, po);
                    let px = tx * 8 + fx;
                    let py = ty * 8 + fy;
                    spr[(py * sw + px) as usize] = Some(expand(c));
                }
            }
        }
    }
    spr
}

fn match_spr(
    spr: &[Option<(u8, u8, u8)>],
    ora: &[(u8, u8, u8)],
    x0: i32,
    y0: i32,
    sw: i32,
    sh: i32,
    dx: i32,
    dy: i32,
) -> (usize, usize) {
    let mut m = 0usize;
    let mut n = 0usize;
    for py in 0..sh {
        for px in 0..sw {
            let sx = x0 + px + dx;
            let sy = y0 + py + dy;
            if sx < 0 || sy < 0 || sx >= 240 || sy >= 160 {
                continue;
            }
            if let Some(c) = spr[(py * sw + px) as usize] {
                n += 1;
                if c == ora[(sy * 240 + sx) as usize] {
                    m += 1;
                }
            }
        }
    }
    (m, n)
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
        (760, 0x001),
        (780, 0x000),
    ];
    let mut ei = 0;
    for f in 0..=780u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f != 760 && f != 762 && f != 778 {
            continue;
        }
        let oam = &h.0.bus.oam;
        let vram = &h.0.bus.vram;
        let pal = &h.0.bus.palette;
        let ora = parse_ppm(
            &std::fs::read(format!(".framedumps/ang_fix920/frame_{:05}.ppm", f)).unwrap(),
        );
        let fb = gba_emu::gba_framebuffer(&h);

        let a0 = oam[72] as u16 | ((oam[73] as u16) << 8);
        let a1 = oam[74] as u16 | ((oam[75] as u16) << 8);
        let a2 = oam[76] as u16 | ((oam[77] as u16) << 8);
        let shape = (a0 >> 14) & 3;
        let size = (a1 >> 14) & 3;
        let (sw, sh): (i32, i32) = match (shape, size) {
            (0, 2) => (32, 32),
            (2, 2) => (16, 32),
            (2, 1) => (8, 32),
            _ => (16, 32),
        };
        let y0 = (a0 & 0xFF) as i32;
        let x0 = (a1 & 0x1FF) as i32;
        let tile_base = (a2 & 0x3FF) as u32;
        let pal_bank = ((a2 >> 12) & 0xF) as u32;
        println!(
            "f{} spr9 {}x{} at ({},{}) tile={} a0={:04X} a1={:04X} a2={:04X}",
            f, sw, sh, x0, y0, tile_base, a0, a1, a2
        );

        let spr = decode_sprite(vram, pal, tile_base, pal_bank, sw, sh, false);
        let spr1 = decode_sprite(vram, pal, tile_base, pal_bank, sw, sh, true);

        for (label, s) in [("2D", &spr), ("1D", &spr1)] {
            let (m, n) = match_spr(s, &ora, x0, y0, sw, sh, 0, 0);
            println!(
                "  {} raw exact-match ora: {}/{} ({:.1}%)",
                label,
                m,
                n,
                100.0 * m as f64 / n.max(1) as f64
            );
        }

        for (dx, dy) in [
            (0, 0),
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (-1, -1),
            (1, 1),
            (-1, 1),
            (1, -1),
        ] {
            let (m, n) = match_spr(&spr, &ora, x0, y0, sw, sh, dx, dy);
            if n > 0 && m * 100 / n > 15 {
                println!(
                    "  2D shift ({:+}, {:+}): {}/{} ({:.1}%)",
                    dx,
                    dy,
                    m,
                    n,
                    100.0 * m as f64 / n as f64
                );
            }
        }

        // residual classification
        let mut raw = 0u32;
        let mut other = 0u32;
        let mut spr_t = 0u32;
        let mut shown = 0;
        println!("  residual samples:");
        for pi in 0..240 * 160 {
            let e = (
                (fb[pi] & 0xFF) as u8,
                ((fb[pi] >> 8) & 0xFF) as u8,
                ((fb[pi] >> 16) & 0xFF) as u8,
            );
            if e == ora[pi] {
                continue;
            }
            let x = (pi % 240) as i32;
            let y = (pi / 240) as i32;
            let lx = x - x0;
            let ly = y - y0;
            if lx >= 0 && ly >= 0 && lx < sw && ly < sh {
                let sprc = spr[(ly * sw + lx) as usize];
                if let Some(c) = sprc {
                    if e == c {
                        raw += 1;
                    } else {
                        other += 1;
                    }
                    if shown < 12 {
                        println!(
                            "    ({},{}) emu={:?} ora={:?} spr={:?}",
                            x, y, e, ora[pi], c
                        );
                        shown += 1;
                    }
                } else {
                    spr_t += 1;
                    if shown < 12 {
                        println!(
                            "    ({},{}) emu={:?} ora={:?} spr=trans",
                            x, y, e, ora[pi]
                        );
                        shown += 1;
                    }
                }
            }
        }
        println!(
            "  residual in spr: emu==rawSpr={} other={} sprTrans={}",
            raw, other, spr_t
        );

        // Also check spr10 if present
        let a0b = oam[80] as u16 | ((oam[81] as u16) << 8);
        let a1b = oam[82] as u16 | ((oam[83] as u16) << 8);
        let a2b = oam[84] as u16 | ((oam[85] as u16) << 8);
        let affine = a0b & 0x100 != 0;
        let bit9 = a0b & 0x200 != 0;
        if affine || !bit9 {
            if a0b != 0 || a1b != 0 {
                let shape = (a0b >> 14) & 3;
                let size = (a1b >> 14) & 3;
                let (sw2, sh2): (i32, i32) = match (shape, size) {
                    (0, 2) => (32, 32),
                    (2, 2) => (16, 32),
                    (2, 1) => (8, 32),
                    (2, 0) => (8, 16),
                    _ => (8, 32),
                };
                let y2 = (a0b & 0xFF) as i32;
                let x2 = (a1b & 0x1FF) as i32;
                let tb = (a2b & 0x3FF) as u32;
                let pb = ((a2b >> 12) & 0xF) as u32;
                let s2 = decode_sprite(vram, pal, tb, pb, sw2, sh2, false);
                let (m, n) = match_spr(&s2, &ora, x2, y2, sw2, sh2, 0, 0);
                println!(
                    "  spr10 {}x{} ({},{}) tile={} 2D match {}/{} ({:.1}%)",
                    sw2,
                    sh2,
                    x2,
                    y2,
                    tb,
                    m,
                    n,
                    100.0 * m as f64 / n.max(1) as f64
                );
            }
        }
    }
}
