/// Why is spr9 frozen f822-837 while oracle animates?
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
fn peq(fb: &[u32], ora: &[(u8, u8, u8)]) -> (f64, usize) {
    let mut eq = 0;
    for i in 0..240 * 160 {
        if rgb(fb[i]) == ora[i] {
            eq += 1;
        }
    }
    (eq as f64 / (240.0 * 160.0), 240 * 160 - eq)
}
fn oam_spr(oam: &[u8], i: usize) -> (u16, u16, u16) {
    let a0 = u16::from_le_bytes([oam[i * 8], oam[i * 8 + 1]]);
    let a1 = u16::from_le_bytes([oam[i * 8 + 2], oam[i * 8 + 3]]);
    let a2 = u16::from_le_bytes([oam[i * 8 + 4], oam[i * 8 + 5]]);
    (a0, a1, a2)
}
fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    // Full ang_post.rep including A@820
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
        (820, 0x001),
        (840, 0x000),
    ];

    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut ei = 0;
    let mut prev_oam = vec![];
    let mut prev_tile = vec![];
    let mut prev_iw = vec![];
    let mut prev_ew = vec![];
    let mut prev_dma = [0u32; 4];

    // Oracle residual bbox evolution (frame-to-frame)
    println!("=== oracle residual bbox evolution vs f821 ===");
    let ora821 = parse_ppm(
        &std::fs::read(".framedumps/ang_postA/frame_00821.ppm").unwrap(),
    );
    for f in 815..=845u32 {
        let path = format!(".framedumps/ang_postA/frame_{:05}.ppm", f);
        let Ok(data) = std::fs::read(&path) else {
            continue;
        };
        let ora = parse_ppm(&data);
        let mut minx = 240usize;
        let mut maxx = 0usize;
        let mut miny = 160usize;
        let mut maxy = 0usize;
        let mut n = 0usize;
        let mut vs821 = 0usize;
        for y in 0..160 {
            for x in 0..240 {
                let i = y * 240 + x;
                if ora[i] != ora821[i] {
                    n += 1;
                    minx = minx.min(x);
                    maxx = maxx.max(x);
                    miny = miny.min(y);
                    maxy = maxy.max(y);
                }
                // also peq vs 821
                if ora[i] == ora821[i] {
                    vs821 += 1;
                }
            }
        }
        let peq821 = vs821 as f64 / (240.0 * 160.0);
        if n > 0 {
            println!(
                "ora f{} vs821 peq={:.6} diff_px={} bbox=({},{})-({},{})",
                f, peq821, n, minx, miny, maxx, maxy
            );
        } else if f >= 820 {
            println!("ora f{} == f821", f);
        }
    }

    // Also ora frame-to-frame adjacent diffs in bbox region
    println!("\n=== oracle adjacent-frame diffs in (100,10)-(160,60) ===");
    let mut prev_ora: Option<Vec<(u8, u8, u8)>> = None;
    for f in 815..=845u32 {
        let path = format!(".framedumps/ang_postA/frame_{:05}.ppm", f);
        let Ok(data) = std::fs::read(&path) else {
            continue;
        };
        let ora = parse_ppm(&data);
        if let Some(ref p) = prev_ora {
            let mut n = 0;
            let mut samples = vec![];
            for y in 10..60 {
                for x in 100..160 {
                    let i = y * 240 + x;
                    if ora[i] != p[i] {
                        n += 1;
                        if samples.len() < 3 {
                            samples.push((x, y, p[i], ora[i]));
                        }
                    }
                }
            }
            if n > 0 {
                println!("ora f{}-1→f{} region_diff={n} samples={samples:?}", f, f);
            }
        }
        prev_ora = Some(ora);
    }

    println!("\n=== emu run with full replay ===");
    for f in 0..=850u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);

        if f < 810 || f > 845 {
            continue;
        }

        let path = format!(".framedumps/ang_postA/frame_{:05}.ppm", f);
        let ora = parse_ppm(&std::fs::read(&path).unwrap());
        let fb = gba_emu::gba_framebuffer(&h).to_vec();
        let (p, res) = peq(&fb, &ora);

        let oam = h.0.bus.oam.clone();
        let (a0, a1, a2) = oam_spr(&oam, 9);
        let (_b0, _b1, b2) = oam_spr(&oam, 10);
        let tile = h.0.bus.vram[0x10000..0x10000 + 32 * 16].to_vec(); // tiles 0-15
        let mut th: u64 = 0;
        for &b in &tile {
            th = th.wrapping_mul(16777619) ^ (b as u64);
        }

        // DMA registers
        let mut dma_info = String::new();
        for ch in 0..4usize {
            let sad = h.0.bus.dma_sad[ch];
            let dad = h.0.bus.dma_dad[ch];
            let cnt = h.0.bus.dma_cnt[ch] as u32
                | ((h.0.bus.dma_ctrl[ch] as u32) << 16);
            if cnt != prev_dma[ch] || (cnt & 0x80000000) != 0 {
                dma_info.push_str(&format!(
                    " DMA{ch}:sad={sad:08X} dad={dad:08X} cnt={cnt:08X}"
                ));
            }
            prev_dma[ch] = cnt;
        }

        let iw = h.0.bus.iwram.clone();
        let ew = h.0.bus.ewram[..0x4000].to_vec(); // first 16KB EWRAM
        let iw_d = if !prev_iw.is_empty() {
            iw.iter().zip(prev_iw.iter()).filter(|(a, b)| a != b).count()
        } else {
            0
        };
        let ew_d = if !prev_ew.is_empty() {
            ew.iter().zip(prev_ew.iter()).filter(|(a, b)| a != b).count()
        } else {
            0
        };
        let oam_d = if !prev_oam.is_empty() {
            oam.iter().zip(prev_oam.iter()).filter(|(a, b)| a != b).count()
        } else {
            0
        };
        let tile_d = if !prev_tile.is_empty() {
            tile.iter()
                .zip(prev_tile.iter())
                .filter(|(a, b)| a != b)
                .count()
        } else {
            0
        };

        let mut spr_chg = vec![];
        if !prev_oam.is_empty() {
            for i in 0..128 {
                if oam[i * 8..i * 8 + 8] != prev_oam[i * 8..i * 8 + 8] {
                    spr_chg.push(i);
                }
            }
        }

        // IRQ / IE / IF / IME
        let ie = h.0.bus.ie;
        let if_ = h.0.bus.if_;
        let ime = h.0.bus.ime;
        let halted = h.0.cpu.halted;
        let pc = h.0.cpu.r[15];

        println!(
            "f{} peq={:.6} res={} spr9 y={} x={} tid={} a2={:04X} spr10 tid={} tileh={:016X} oam_d={} tile_d={} iw_d={} ew_d={} spr_chg={:?} IE={:04X} IF={:04X} IME={} halt={} PC={:08X}{}",
            f,
            p,
            res,
            a0 & 0xFF,
            a1 & 0x1FF,
            a2 & 0x3FF,
            a2,
            b2 & 0x3FF,
            th,
            oam_d,
            tile_d,
            iw_d,
            ew_d,
            spr_chg,
            ie,
            if_,
            ime,
            halted,
            pc,
            dma_info
        );

        // bbox residual
        if res > 0 && res < 500 {
            let mut minx = 240;
            let mut maxx = 0;
            let mut miny = 160;
            let mut maxy = 0;
            for y in 0..160 {
                for x in 0..240 {
                    if rgb(fb[y * 240 + x]) != ora[y * 240 + x] {
                        minx = minx.min(x);
                        maxx = maxx.max(x);
                        miny = miny.min(y);
                        maxy = maxy.max(y);
                    }
                }
            }
            println!("  res bbox ({minx},{miny})-({maxx},{maxy})");
        }

        prev_oam = oam;
        prev_tile = tile;
        prev_iw = iw;
        prev_ew = ew;
    }

    // Dump all visible sprites at f822
    println!("\n=== all visible OAM at end ===");
    let oam = &h.0.bus.oam;
    for i in 0..128 {
        let (a0, a1, a2) = oam_spr(oam, i);
        let y = (a0 & 0xFF) as i32;
        let x = (a1 & 0x1FF) as i32;
        let shape = (a0 >> 14) & 3;
        let size = (a1 >> 14) & 3;
        let affine = a0 & 0x100 != 0;
        if y >= 160 && !affine {
            continue;
        }
        let (w, h) = match (shape, size) {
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
            _ => (0, 0),
        };
        let xx = if x >= 240 { x - 512 } else { x };
        if xx + w > 0 && xx < 240 && y + h as i32 > 0 && y < 160 {
            println!(
                "  spr{i}: y={y} x={xx} {}x{} mode={} tid={} prio={} pal={} a0={a0:04X} a1={a1:04X} a2={a2:04X}",
                w,
                h,
                (a0 >> 8) & 3,
                a2 & 0x3FF,
                (a2 >> 10) & 3,
                (a2 >> 12) & 0xF
            );
        }
    }
}
