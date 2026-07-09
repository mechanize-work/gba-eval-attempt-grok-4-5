/// Compare ora690 (N=16) vs ora691 (N=15) at residual sites; find where tan comes from.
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
    let ora690 = parse_ppm(&std::fs::read(".framedumps/ang_postA/frame_00690.ppm").unwrap());
    let ora691 = parse_ppm(&std::fs::read(".framedumps/ang_postA/frame_00691.ppm").unwrap());
    let ora688 = parse_ppm(&std::fs::read(".framedumps/ang_postA/frame_00688.ppm").unwrap());

    // Row 45, x=0..40 for ora688/690/691
    for (name, ora) in [("688", &ora688), ("690", &ora690), ("691", &ora691)] {
        print!("ora{name} y45 x0-39: ");
        for x in 0..40 {
            let c = ora[45 * 240 + x];
            if c == (0, 0, 0) {
                print!(".");
            } else if c == (198, 181, 132) {
                print!("T");
            } else if c == (66, 57, 41) {
                print!("b");
            } else {
                print!("#");
            }
        }
        println!();
    }

    // For residual positions of emu vs ora691: what is ora690 at same pos?
    // Need emu - run quick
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
    let fb = gba_emu::gba_framebuffer(&h).to_vec();

    // Characterise residual: unique (emu, ora, ora690) triples
    use std::collections::HashMap;
    let mut trips: HashMap<((u8, u8, u8), (u8, u8, u8), (u8, u8, u8)), usize> = HashMap::new();
    let mut xpos = HashMap::new();
    for y in 0..160 {
        for x in 0..240 {
            let e = rgb(fb[y * 240 + x]);
            let o = ora691[y * 240 + x];
            if e != o {
                let o0 = ora690[y * 240 + x];
                *trips.entry((e, o, o0)).or_insert(0) += 1;
                xpos.entry(x % 15).and_modify(|c| *c += 1).or_insert(1);
            }
        }
    }
    let mut trips: Vec<_> = trips.into_iter().collect();
    trips.sort_by_key(|t| std::cmp::Reverse(t.1));
    println!("top residual (emu,ora691,ora690) triples:");
    for (t, n) in trips.iter().take(15) {
        println!("  n={n} emu={:?} ora691={:?} ora690={:?}", t.0, t.1, t.2);
    }
    println!("residual x%15 distribution: {:?}", {
        let mut v: Vec<_> = xpos.into_iter().collect();
        v.sort();
        v
    });

    // Is residual always at x%15 != 0? (non-origin for N=15)
    let mut at_origin = 0;
    let mut not_origin = 0;
    for y in 0..160 {
        for x in 0..240 {
            if rgb(fb[y * 240 + x]) != ora691[y * 240 + x] {
                if x % 15 == 0 && y % 15 == 0 {
                    at_origin += 1;
                } else {
                    not_origin += 1;
                }
            }
        }
    }
    println!("residual at N=15 origin: {at_origin} non-origin: {not_origin}");

    // Check: does ora691 residual equal ora688 mosaicked with N=15 from ora688 full?
    // We don't have unmosaiced oracle. Approximate: use ora688 as if it were N=16 pure,
    // try to invert... hard.

    // Compare: if we take ora690 (N=16 pure mosaic of some fullres F),
    // and re-mosaic F with N=15, we'd need F.
    // Approx F: within each 16x16 block of ora690, color is constant = F at origin.
    // So F_approx(x,y) = ora690[y/16*16*240 + x/16*16] — only recovers at 16-aligned.
    // Better: F_approx = ora690 itself for power-of-2 (already mosaicked).

    // Build F from ora690 by treating each 16-block as constant (already is).
    // Apply N=15 mosaic to ora690-as-fullres:
    let mut eq = 0;
    for y in 0..160 {
        for x in 0..240 {
            let sx = x / 15 * 15;
            let sy = y / 15 * 15;
            if ora690[sy * 240 + sx] == ora691[y * 240 + x] {
                eq += 1;
            }
        }
    }
    println!(
        "ora690 re-mos N=15 vs ora691: peq={:.6}",
        eq as f64 / (240.0 * 160.0)
    );

    // What if ora691 is NOT remosaic of same content but content changed?
    let mut d = 0;
    for i in 0..240 * 160 {
        if ora690[i] != ora691[i] {
            d += 1;
        }
    }
    println!("ora690 vs ora691 raw diff px: {d}");

    // At positions where ora691 has tan and emu black: look at tile/map under BG3
    // Decode BG3 map at scroll 0, y=45
    let ppu = &h.0.bus.ppu;
    let cnt = ppu.bgcnt[3];
    let char_base = ((cnt >> 2) & 3) as u32 * 0x4000;
    let screen_base = ((cnt >> 8) & 0x1F) as u32 * 0x800;
    println!(
        "BG3 char_base={char_base:X} screen_base={screen_base:X} cnt={cnt:04X}"
    );
    let vram = &h.0.bus.vram;
    for x in 15..30 {
        let scroll_x = x as u32;
        let scroll_y = 45u32;
        let tile_x = scroll_x / 8;
        let tile_y = scroll_y / 8;
        let fine_x = scroll_x % 8;
        let fine_y = scroll_y % 8;
        let entry_off = screen_base + (tile_y * 32 + tile_x) * 2;
        let entry = u16::from_le_bytes([
            vram[entry_off as usize],
            vram[entry_off as usize + 1],
        ]);
        let tid = entry & 0x3FF;
        let pal = (entry >> 12) & 0xF;
        let toff = char_base + tid as u32 * 32 + fine_y * 4 + fine_x / 2;
        let b = vram[toff as usize];
        let idx = if fine_x & 1 != 0 { b >> 4 } else { b & 0xF };
        let col = if idx == 0 {
            0
        } else {
            let pi = (pal as usize * 16 + idx as usize) * 2;
            u16::from_le_bytes([h.0.bus.palette[pi], h.0.bus.palette[pi + 1]])
        };
        println!(
            "  x={x} tile=({tile_x},{tile_y}) tid={tid} pal={pal} idx={idx} col={col:04X} rgb={:?}",
            if col == 0 {
                (0, 0, 0)
            } else {
                let r = (col & 0x1F) as u8;
                let g = ((col >> 5) & 0x1F) as u8;
                let b = ((col >> 10) & 0x1F) as u8;
                ((r << 3) | (r >> 2), (g << 3) | (g >> 2), (b << 3) | (b >> 2))
            }
        );
    }

    // Also check: maybe residual tan is from BG2 with different priority/blend
    // Scan all BGs at y=45 for non-zero
    for bg in 0..4 {
        let cnt = ppu.bgcnt[bg];
        let char_base = ((cnt >> 2) & 3) as u32 * 0x4000;
        let screen_base = ((cnt >> 8) & 0x1F) as u32 * 0x800;
        let mut nonzero = 0;
        for x in 0..240u32 {
            let tile_x = x / 8;
            let tile_y = 45u32 / 8;
            let fine_x = x % 8;
            let fine_y = 45u32 % 8;
            let entry_off = screen_base + (tile_y * 32 + tile_x) * 2;
            if entry_off as usize + 1 >= vram.len() {
                continue;
            }
            let entry = u16::from_le_bytes([
                vram[entry_off as usize],
                vram[entry_off as usize + 1],
            ]);
            let tid = (entry & 0x3FF) as u32;
            let pal = (entry >> 12) & 0xF;
            let toff = char_base + tid * 32 + fine_y * 4 + fine_x / 2;
            if toff as usize >= vram.len() {
                continue;
            }
            let b = vram[toff as usize];
            let idx = if fine_x & 1 != 0 { b >> 4 } else { b & 0xF };
            if idx != 0 {
                nonzero += 1;
                if nonzero <= 3 {
                    let pi = (pal as usize * 16 + idx as usize) * 2;
                    let col = u16::from_le_bytes([h.0.bus.palette[pi], h.0.bus.palette[pi + 1]]);
                    println!("BG{bg} x={x} tid={tid} idx={idx} col={col:04X}");
                }
            }
        }
        println!("BG{bg} nonzero on y=45: {nonzero}");
    }
}
