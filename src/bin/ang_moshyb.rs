/// Patch mosaic in render_bg_text via dual-fetch hybrid and measure peq.
/// We reimplement text BG put with hybrids by calling into a forked approach:
/// disable mosaic, get fullres layers, apply hybrid, re-composite via PPU... hard.
/// Instead: temporarily modify ppu mosaic sampling with a runtime flag if present,
/// or binary-patch by copying ppu logic.
///
/// Practical approach: for each residual frame size, brute hybrids on fullres layers
/// with correct blend using the real compose by writing into dots.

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
fn enc(c: u16) -> (u8, u8, u8) {
    let r = (c & 0x1F) as u8;
    let g = ((c >> 5) & 0x1F) as u8;
    let b = ((c >> 10) & 0x1F) as u8;
    ((r << 3) | (r >> 2), (g << 3) | (g >> 2), (b << 3) | (b >> 2))
}
fn peq_u32(fb: &[u32], ora: &[(u8, u8, u8)]) -> f64 {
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
    println!("baseline={:.6}", peq_u32(gba_emu::gba_framebuffer(&h), &ora));

    let vram = h.0.bus.vram.clone();
    let pal = h.0.bus.palette.clone();
    let oam = h.0.bus.oam.clone();
    let ppu = &h.0.bus.ppu;

    // Snapshot per-BG raw color (0 = transparent) without mosaic for every pixel
    // by decoding maps directly.
    fn sample_bg(
        bgcnt: u16,
        bghofs: u16,
        bgvofs: u16,
        bg: usize,
        x: u16,
        line: u16,
        vram: &[u8],
        palette: &[u8],
        force_x: Option<u16>,
        force_y: Option<u16>,
    ) -> Option<u16> {
        let cnt = bgcnt;
        let char_base = ((cnt >> 2) & 3) as u32 * 0x4000;
        let colors256 = (cnt & 0x80) != 0;
        let screen_base = ((cnt >> 8) & 0x1F) as u32 * 0x800;
        let size = (cnt >> 14) & 3;
        let (map_w, map_h) = match size {
            0 => (32u32, 32u32),
            1 => (64, 32),
            2 => (32, 64),
            _ => (64, 64),
        };
        let xx = force_x.unwrap_or(x);
        let y = force_y.unwrap_or(line);
        let scroll_y = (y as u32).wrapping_add(bgvofs as u32) % (map_h * 8);
        let scroll_x = (xx as u32).wrapping_add(bghofs as u32) % (map_w * 8);
        let _ = bg;
        let tile_x = scroll_x / 8;
        let tile_y = scroll_y / 8;
        let fine_x = scroll_x % 8;
        let fine_y = scroll_y % 8;
        let (sx, sy, local_tx, local_ty) = if map_w == 32 && map_h == 32 {
            (0u32, 0u32, tile_x, tile_y)
        } else if map_w == 64 && map_h == 32 {
            (tile_x / 32, 0, tile_x % 32, tile_y)
        } else if map_w == 32 && map_h == 64 {
            (0, tile_y / 32, tile_x, tile_y % 32)
        } else {
            (tile_x / 32, tile_y / 32, tile_x % 32, tile_y % 32)
        };
        let screen_block = sy * (map_w / 32) + sx;
        let entry_off = screen_base + screen_block * 0x800 + (local_ty * 32 + local_tx) * 2;
        let entry = u16::from_le_bytes([
            *vram.get(entry_off as usize).unwrap_or(&0),
            *vram.get(entry_off as usize + 1).unwrap_or(&0),
        ]);
        let tile_id = (entry & 0x3FF) as u32;
        let flip_h = entry & 0x400 != 0;
        let flip_v = entry & 0x800 != 0;
        let pal_bank = ((entry >> 12) & 0xF) as u32;
        let fx = if flip_h { 7 - fine_x } else { fine_x };
        let fy = if flip_v { 7 - fine_y } else { fine_y };
        let color_idx = if colors256 {
            let toff = char_base + tile_id * 64 + fy * 8 + fx;
            *vram.get(toff as usize).unwrap_or(&0)
        } else {
            let toff = char_base + tile_id * 32 + fy * 4 + (fx / 2);
            let b = *vram.get(toff as usize).unwrap_or(&0);
            if fx & 1 != 0 {
                b >> 4
            } else {
                b & 0xF
            }
        };
        if color_idx == 0 {
            return None;
        }
        let col = if colors256 {
            let i = color_idx as usize * 2;
            u16::from_le_bytes([palette[i], palette[i + 1]])
        } else {
            let i = (pal_bank as usize * 16 + color_idx as usize) * 2;
            u16::from_le_bytes([palette[i], palette[i + 1]])
        };
        Some(col)
    }

    let n = ((ppu.mosaic & 0xF) + 1) as u16;
    let nv = (((ppu.mosaic >> 4) & 0xF) + 1) as u16;
    println!("nH={n} nV={nv} MOS={:04X}", ppu.mosaic);

    // Hybrid modes for mosaicked BGs:
    // 0: pure UL (baseline)
    // 1: color@origin, skip if local transparent
    // 2: if origin transparent use local else origin
    // 3: color@origin always if origin opaque; else first opaque to the right in block
    // 4: sample at (x/n*n + (n-1).min) right edge of block for color if origin transp
    type Mode = u8;
    let modes: &[(Mode, &str)] = &[
        (0, "pure_ul"),
        (1, "color_ul_transp_local"),
        (2, "ul_or_local_if_ul_transp"),
        (3, "ul_or_first_opaque_right"),
        (4, "ul_or_right_edge"),
        (5, "always_local_H_ul_V"), // V mos only
        (6, "hold_last_opaque_in_scan"),
    ];

    let sb = |bg: usize, x: u16, line: u16, fx: Option<u16>, fy: Option<u16>| {
        sample_bg(
            ppu.bgcnt[bg],
            ppu.bghofs[bg],
            ppu.bgvofs[bg],
            bg,
            x,
            line,
            &vram,
            &pal,
            fx,
            fy,
        )
    };

    for &(mode, name) in modes {
        // Manual compose with hybrid mosaic sampling:
        let bd = u16::from_le_bytes([pal[0], pal[1]]);
        let mut fb = vec![0u32; 240 * 160];
        for line in 0..160u16 {
            let y_ul = line / nv * nv;
            // For hold_last_opaque: per-bg running hold
            let mut hold: [Option<u16>; 4] = [None; 4];
            for x in 0..240u16 {
                let x_ul = x / n * n;
                let mut layers: Vec<(u8, u8, u16)> = vec![]; // prio, bg, color
                for bg in 0..4usize {
                    if ppu.dispcnt & (1 << (8 + bg)) == 0 {
                        continue;
                    }
                    let mos_on = ppu.bgcnt[bg] & 0x40 != 0;
                    let col = if !mos_on {
                        sb(bg, x, line, None, None)
                    } else {
                        match mode {
                            0 => sb(bg, x, line, Some(x_ul), Some(y_ul)),
                            1 => {
                                let local_t = sb(bg, x, line, None, Some(y_ul));
                                if local_t.is_none() {
                                    None
                                } else {
                                    sb(bg, x, line, Some(x_ul), Some(y_ul))
                                }
                            }
                            2 => {
                                let o = sb(bg, x, line, Some(x_ul), Some(y_ul));
                                if o.is_some() {
                                    o
                                } else {
                                    sb(bg, x, line, None, Some(y_ul))
                                }
                            }
                            3 => {
                                let o = sb(bg, x, line, Some(x_ul), Some(y_ul));
                                if o.is_some() {
                                    o
                                } else {
                                    let mut found = None;
                                    for sx in x_ul..(x_ul + n).min(240) {
                                        if let Some(c) = sb(bg, sx, line, None, Some(y_ul)) {
                                            found = Some(c);
                                            break;
                                        }
                                    }
                                    found
                                }
                            }
                            4 => {
                                let o = sb(bg, x, line, Some(x_ul), Some(y_ul));
                                if o.is_some() {
                                    o
                                } else {
                                    let re = (x_ul + n - 1).min(239);
                                    sb(bg, re, line, None, Some(y_ul))
                                }
                            }
                            5 => sb(bg, x, line, None, Some(y_ul)),
                            6 => {
                                if x % n == 0 {
                                    hold[bg] = sb(bg, x, line, None, Some(y_ul));
                                } else if let Some(c) = sb(bg, x, line, None, Some(y_ul)) {
                                    hold[bg] = Some(c);
                                }
                                hold[bg]
                            }
                            _ => None,
                        }
                    };
                    if let Some(c) = col {
                        let prio = (ppu.bgcnt[bg] & 3) as u8;
                        layers.push((prio, bg as u8, c));
                    }
                }
                layers.sort_by_key(|t| (t.0, t.1));
                let top = layers.first().copied();
                let bot = layers.get(1).copied();
                let (top_c, top_l) = top.map(|t| (t.2, t.1)).unwrap_or((bd, 5));
                let (bot_c, bot_l) = bot.map(|t| (t.2, t.1)).unwrap_or((bd, 5));
                // blend
                let effect = (ppu.bldcnt >> 6) & 3;
                let is1 = |l: u8| l < 5 && ppu.bldcnt & (1 << l) != 0;
                let is2 = |l: u8| {
                    if l < 5 {
                        ppu.bldcnt & (1 << (8 + l)) != 0
                    } else {
                        ppu.bldcnt & (1 << 13) != 0
                    }
                };
                let final_c = if effect == 1 && is1(top_l) && is2(bot_l) {
                    let eva = (ppu.bldalpha & 0x1F).min(16) as u32;
                    let evb = ((ppu.bldalpha >> 8) & 0x1F).min(16) as u32;
                    let ra = (top_c & 0x1F) as u32;
                    let ga = ((top_c >> 5) & 0x1F) as u32;
                    let ba = ((top_c >> 10) & 0x1F) as u32;
                    let rb = (bot_c & 0x1F) as u32;
                    let gb = ((bot_c >> 5) & 0x1F) as u32;
                    let bb = ((bot_c >> 10) & 0x1F) as u32;
                    let r = ((ra * eva + rb * evb) / 16).min(31) as u16;
                    let g = ((ga * eva + gb * evb) / 16).min(31) as u16;
                    let b = ((ba * eva + bb * evb) / 16).min(31) as u16;
                    r | (g << 5) | (b << 10)
                } else {
                    top_c
                };
                let (r, g, b) = enc(final_c);
                fb[line as usize * 240 + x as usize] =
                    r as u32 | ((g as u32) << 8) | ((b as u32) << 16);
            }
        }
        let p = peq_u32(&fb, &ora);
        println!("mode {mode} {name}: peq={p:.6}");
        if p > 0.927 {
            // show residual count
            let res = (0..240 * 160)
                .filter(|&i| rgb(fb[i]) != ora[i])
                .count();
            println!("  IMPROVED res={res}");
        }
    }
}
