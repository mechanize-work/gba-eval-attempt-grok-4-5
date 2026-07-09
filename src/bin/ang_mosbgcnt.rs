/// Check which BGs have mosaic, residual color analysis for f691.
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
    let p = &h.0.bus.ppu;
    println!(
        "DISPCNT={:04X} MOS={:04X} BLDCNT={:04X} BLDALPHA={:04X} BLDY={:04X}",
        p.dispcnt, p.mosaic, p.bldcnt, p.bldalpha, p.bldy
    );
    for bg in 0..4 {
        let c = p.bgcnt[bg];
        println!(
            "BG{bg}: cnt={c:04X} prio={} char={} mos={} c256={} screen={} size={} hofs={} vofs={}",
            c & 3,
            (c >> 2) & 3,
            (c >> 6) & 1,
            (c >> 7) & 1,
            (c >> 8) & 0x1F,
            (c >> 14) & 3,
            p.bghofs[bg],
            p.bgvofs[bg]
        );
    }
    // backdrop
    let bd = u16::from_le_bytes([h.0.bus.palette[0], h.0.bus.palette[1]]);
    println!("backdrop pal0={bd:04X}");

    let ora = parse_ppm(&std::fs::read(".framedumps/ang_postA/frame_00691.ppm").unwrap());
    let fb = gba_emu::gba_framebuffer(&h).to_vec();
    let n = 15usize;

    // Classify residual: is emu showing BD while ora shows something?
    let bd_rgb = (
        ((bd & 0x1F) << 3) as u8 | ((bd & 0x1F) >> 2) as u8,
        (((bd >> 5) & 0x1F) << 3) as u8 | (((bd >> 5) & 0x1F) >> 2) as u8,
        (((bd >> 10) & 0x1F) << 3) as u8 | (((bd >> 10) & 0x1F) >> 2) as u8,
    );
    println!("bd_rgb={bd_rgb:?}");

    let mut emu_is_bd = 0;
    let mut emu_is_origin = 0;
    let mut samples = 0;
    // Also: for residual, check H-self and V-self of ora separately
    let mut ora_h_break = 0;
    let mut ora_v_break = 0;
    let mut ora_both_ok = 0;
    for y in 0..160 {
        for x in 0..240 {
            let e = rgb(fb[y * 240 + x]);
            let o = ora[y * 240 + x];
            let ox = x / n * n;
            let oy = y / n * n;
            let o_h = ora[y * 240 + ox];
            let o_v = ora[oy * 240 + x];
            let o_o = ora[oy * 240 + ox];
            if e != o {
                if e == bd_rgb {
                    emu_is_bd += 1;
                }
                if e == rgb(fb[oy * 240 + ox]) {
                    emu_is_origin += 1;
                }
                if o != o_h {
                    ora_h_break += 1;
                }
                if o != o_v {
                    ora_v_break += 1;
                }
                if o == o_h && o == o_v {
                    ora_both_ok += 1;
                }
                if samples < 8 {
                    println!(
                        "  res({x},{y}) emu={e:?} ora={o:?} oraH={o_h:?} oraV={o_v:?} oraO={o_o:?} emuO={:?}",
                        rgb(fb[oy * 240 + ox])
                    );
                    samples += 1;
                }
            }
        }
    }
    let res = (0..240 * 160)
        .filter(|&i| rgb(fb[i]) != ora[i])
        .count();
    println!(
        "res={res}: emu_is_bd={emu_is_bd} emu_is_origin={emu_is_origin} ora_H_break={ora_h_break} ora_V_break={ora_v_break} ora_self_ok_in_res={ora_both_ok}"
    );

    // Try bitmask mosaic H: x & !(n-1) i.e. x & !(14) 
    // For n=15, mask = !14 = clear bits of 14 = x & !0xE 
    // Common wrong: x & !(n-1) when n pow2 works
    let mask = !(n as u16 - 1);
    println!("bitmask would be {mask:04X}");

    // Re-render with forced mosaic formula variants via temporarily patching
    // by post-comparing: if we take our full composite and... can't change formula post.

    // Force disable mosaic on each BG via bgcnt, re-render, apply post mosaic
    let vram = h.0.bus.vram.clone();
    let pal = h.0.bus.palette.clone();
    let oam = h.0.bus.oam.clone();
    let base_cnt = h.0.bus.ppu.bgcnt;

    // Disable all BG mosaic bits, render fullres composite
    for bg in 0..4 {
        h.0.bus.ppu.bgcnt[bg] &= !0x40;
    }
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
    }
    let full: Vec<(u8, u8, u8)> = (0..240 * 160)
        .map(|i| rgb(gba_emu::gba_framebuffer(&h)[i]))
        .collect();
    h.0.bus.ppu.bgcnt = base_cnt;

    // Apply various post mosaic formulas to fullres and compare to ora
    let formulas: &[(&str, Box<dyn Fn(usize, usize) -> (usize, usize)>)] = &[
        (
            "div",
            Box::new(|x, y| (x / n * n, y / n * n)),
        ),
        (
            "bitmask",
            Box::new(move |x, y| {
                let m = !(n - 1);
                (x & m, y & m)
            }),
        ),
        (
            "div_h_only",
            Box::new(|x, y| (x / n * n, y)),
        ),
        (
            "div_v_only",
            Box::new(|x, y| (x, y / n * n)),
        ),
        (
            "bit_h_div_v",
            Box::new(move |x, y| {
                let m = !(n - 1);
                (x & m, y / n * n)
            }),
        ),
        (
            "center",
            Box::new(|x, y| {
                let ox = x / n * n + n / 2;
                let oy = y / n * n + n / 2;
                (ox.min(239), oy.min(159))
            }),
        ),
        (
            "div_off1",
            Box::new(|x, y| {
                let ox = x.saturating_add(1) / n * n;
                let oy = y.saturating_add(1) / n * n;
                (ox.min(239), oy.min(159))
            }),
        ),
    ];
    for (name, f) in formulas {
        let mut eq = 0;
        for y in 0..160 {
            for x in 0..240 {
                let (sx, sy) = f(x, y);
                if full[sy * 240 + sx] == ora[y * 240 + x] {
                    eq += 1;
                }
            }
        }
        println!(
            "post-mos {name}: peq={:.6}",
            eq as f64 / (240.0 * 160.0)
        );
    }

    // Also: does ora residual color match fullres at bitmask origin?
    let m = !(n - 1);
    let mut bit_hit = 0;
    let mut div_hit = 0;
    let mut res_n = 0;
    for y in 0..160 {
        for x in 0..240 {
            if rgb(fb[y * 240 + x]) != ora[y * 240 + x] {
                res_n += 1;
                let bx = x & m;
                let by = y & m;
                if full[by * 240 + bx] == ora[y * 240 + x] {
                    bit_hit += 1;
                }
                let dx = x / n * n;
                let dy = y / n * n;
                if full[dy * 240 + dx] == ora[y * 240 + x] {
                    div_hit += 1;
                }
            }
        }
    }
    println!("residual ora==fullres@bitmask_origin: {bit_hit}/{res_n}");
    println!("residual ora==fullres@div_origin: {div_hit}/{res_n}");

    // Sample residual: show fullres neighborhood
    println!("\nNeighborhood of first residual:");
    'outer: for y in 0..160 {
        for x in 0..240 {
            if rgb(fb[y * 240 + x]) != ora[y * 240 + x] {
                let ox = x / n * n;
                let oy = y / n * n;
                println!("res ({x},{y}) block origin ({ox},{oy})");
                for yy in oy..(oy + 3).min(160) {
                    for xx in ox..(ox + n).min(240) {
                        print!("{:?} ", full[yy * 240 + xx]);
                    }
                    println!("  y={yy}");
                }
                println!(
                    "ora row y={y}: {:?}",
                    (ox..(ox + n).min(240))
                        .map(|xx| ora[y * 240 + xx])
                        .collect::<Vec<_>>()
                );
                println!(
                    "emu row y={y}: {:?}",
                    (ox..(ox + n).min(240))
                        .map(|xx| rgb(fb[y * 240 + xx]))
                        .collect::<Vec<_>>()
                );
                break 'outer;
            }
        }
    }
}
