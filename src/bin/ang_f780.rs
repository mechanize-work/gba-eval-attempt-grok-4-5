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
    let n = 240 * 160;
    let mut out = Vec::with_capacity(n);
    for pi in 0..n {
        out.push((data[pi * 3], data[pi * 3 + 1], data[pi * 3 + 2]));
    }
    out
}

fn fb_rgb(fb: &[u32], pi: usize) -> (u8, u8, u8) {
    let p = fb[pi];
    ((p & 0xFF) as u8, ((p >> 8) & 0xFF) as u8, ((p >> 16) & 0xFF) as u8)
}

fn peq(fb: &[u32], ora: &[(u8, u8, u8)]) -> f64 {
    let n = 240 * 160;
    let mut eq = 0usize;
    for i in 0..n {
        if fb_rgb(fb, i) == ora[i] {
            eq += 1;
        }
    }
    eq as f64 / n as f64
}

fn dump_oam(oam: &[u8], region: Option<(i32, i32, i32, i32)>) {
    for spr in 0..128 {
        let o = spr * 8;
        let a0 = oam[o] as u16 | ((oam[o + 1] as u16) << 8);
        let a1 = oam[o + 2] as u16 | ((oam[o + 3] as u16) << 8);
        let a2 = oam[o + 4] as u16 | ((oam[o + 5] as u16) << 8);
        let affine = a0 & 0x100 != 0;
        let bit9 = a0 & 0x200 != 0;
        if !affine && bit9 {
            continue;
        }
        if a0 == 0 && a1 == 0 && a2 == 0 {
            continue;
        }
        let shape = (a0 >> 14) & 3;
        let size = (a1 >> 14) & 3;
        let (sw, sh) = match (shape, size) {
            (0, 0) => (8, 8),
            (0, 1) => (16, 16),
            (0, 2) => (32, 32),
            (0, 3) => (64, 64),
            (1, 0) => (16, 8),
            (1, 1) => (32, 8),
            (1, 2) => (32, 16),
            (1, 3) => (64, 32),
            (2, 0) => (8, 16),
            (2, 1) => (8, 32),
            (2, 2) => (16, 32),
            (2, 3) => (32, 64),
            _ => (8, 8),
        };
        let double = affine && bit9;
        let aw = if double { sw * 2 } else { sw };
        let ah = if double { sh * 2 } else { sh };
        let y = a0 & 0xFF;
        let x = a1 & 0x1FF;
        let y0 = if y >= 160 { y as i32 - 256 } else { y as i32 };
        let x0 = if x >= 240 { x as i32 - 512 } else { x as i32 };
        if let Some((x1, y1, x2, y2)) = region {
            // overlap with residual bbox
            if x0 + aw <= x1 || x0 >= x2 || y0 + ah <= y1 || y0 >= y2 {
                continue;
            }
        }
        println!(
            "  spr{:3} y={:4} x={:4} {}x{} a0={:04X} a1={:04X} a2={:04X} aff={} mode={} tile={} prio={} mos={} pal={}",
            spr,
            y0,
            x0,
            aw,
            ah,
            a0,
            a1,
            a2,
            affine as u8,
            (a0 >> 10) & 3,
            a2 & 0x3FF,
            (a2 >> 10) & 3,
            (a0 >> 12) & 1,
            (a2 >> 12) & 0xF
        );
    }
}

fn analyze(fb: &[u32], ora: &[(u8, u8, u8)], label: &str, oam: &[u8]) {
    let n = 240 * 160;
    let mut diffs: Vec<(usize, usize, (u8, u8, u8), (u8, u8, u8))> = Vec::new();
    let mut minx = 240i32;
    let mut maxx = 0i32;
    let mut miny = 160i32;
    let mut maxy = 0i32;
    for pi in 0..n {
        let e = fb_rgb(fb, pi);
        let o = ora[pi];
        if e != o {
            let x = (pi % 240) as i32;
            let y = (pi / 240) as i32;
            minx = minx.min(x);
            maxx = maxx.max(x);
            miny = miny.min(y);
            maxy = maxy.max(y);
            diffs.push((x as usize, y as usize, e, o));
        }
    }
    println!(
        "{} peq={:.6} ndiff={} bbox=({},{})-({},{})",
        label,
        1.0 - diffs.len() as f64 / n as f64,
        diffs.len(),
        minx,
        miny,
        maxx,
        maxy
    );
    if diffs.is_empty() {
        return;
    }

    // Shift hypothesis: does shifting emu by (dx,dy) match oracle residual region?
    for (dx, dy) in [
        (1i32, 0),
        (-1, 0),
        (0, 1),
        (0, -1),
        (1, 1),
        (1, -1),
        (-1, 1),
        (-1, -1),
        (2, 0),
        (-2, 0),
        (0, 2),
        (0, -2),
    ] {
        let mut fixed = 0usize;
        let mut still = 0usize;
        for pi in 0..n {
            let e = fb_rgb(fb, pi);
            let o = ora[pi];
            if e == o {
                continue;
            }
            let x = (pi % 240) as i32;
            let y = (pi / 240) as i32;
            let sx = x - dx;
            let sy = y - dy;
            if sx >= 0 && sx < 240 && sy >= 0 && sy < 160 {
                let e2 = fb_rgb(fb, (sy as usize) * 240 + sx as usize);
                if e2 == o {
                    fixed += 1;
                    continue;
                }
            }
            still += 1;
        }
        let total = fixed + still;
        if fixed * 100 / total.max(1) > 30 {
            println!(
                "  shift emu by ({:+}, {:+}): fixes {}/{} residual ({:.1}%)",
                dx,
                dy,
                fixed,
                total,
                100.0 * fixed as f64 / total as f64
            );
        }
    }

    // Also: does shifting oracle match? (sprite in wrong place)
    for (dx, dy) in [(1i32, 0), (-1, 0), (0, 1), (0, -1)] {
        let mut fixed = 0usize;
        let mut still = 0usize;
        for pi in 0..n {
            let e = fb_rgb(fb, pi);
            let o = ora[pi];
            if e == o {
                continue;
            }
            let x = (pi % 240) as i32;
            let y = (pi / 240) as i32;
            let sx = x + dx;
            let sy = y + dy;
            if sx >= 0 && sx < 240 && sy >= 0 && sy < 160 {
                let o2 = ora[(sy as usize) * 240 + sx as usize];
                if e == o2 {
                    fixed += 1;
                    continue;
                }
            }
            still += 1;
        }
        let total = fixed + still;
        if fixed * 100 / total.max(1) > 30 {
            println!(
                "  shift ora by ({:+}, {:+}) matches emu residual: {}/{} ({:.1}%)",
                dx,
                dy,
                fixed,
                total,
                100.0 * fixed as f64 / total as f64
            );
        }
    }

    println!("  first 20 diffs (x,y,emu,ora):");
    for d in diffs.iter().take(20) {
        println!("    {:?}", d);
    }

    println!("  sprites overlapping residual bbox:");
    dump_oam(oam, Some((minx - 4, miny - 4, maxx + 5, maxy + 5)));

    // Per-row residual count in bbox
    println!("  residual rows:");
    for y in miny..=maxy {
        let mut cnt = 0;
        let mut xs = Vec::new();
        for x in minx..=maxx {
            let pi = y as usize * 240 + x as usize;
            if fb_rgb(fb, pi) != ora[pi] {
                cnt += 1;
                xs.push(x);
            }
        }
        if cnt > 0 {
            println!("    y={}: n={} xs={:?}", y, cnt, xs);
        }
    }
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
    let mut ei = 0usize;
    for f in 0..=790u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);

        let ppath = format!(".framedumps/ang_fix920/frame_{:05}.ppm", f);
        if !std::path::Path::new(&ppath).exists() {
            continue;
        }
        if f < 760 {
            if f % 100 == 0 || f == 690 || f == 720 || f == 730 {
                let ora = parse_ppm(&std::fs::read(&ppath).unwrap());
                let p = peq(gba_emu::gba_framebuffer(&h), &ora);
                println!("f{} peq={:.6}", f, p);
            }
            continue;
        }
        let ora = parse_ppm(&std::fs::read(&ppath).unwrap());
        let p = peq(gba_emu::gba_framebuffer(&h), &ora);
        if f == 760 || f == 761 || f == 765 || f == 770 || f == 775 || f >= 778 {
            analyze(
                gba_emu::gba_framebuffer(&h),
                &ora,
                &format!("f{}", f),
                &h.0.bus.oam,
            );
        } else if (p - 1.0).abs() > 1e-9 {
            println!("f{} peq={:.6}", f, p);
        } else {
            println!("f{} peq=1.0", f);
        }
    }
}
