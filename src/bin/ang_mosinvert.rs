/// Invert oracle fullres from power-of-2 mosaic frames; compare to our fullres.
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
    // Power-of-2 mosaic frames from mospeq:
    // f688-690 N=16, f712-714 N=8, f724-726 N=4, f730-732 N=2
    let samples = [
        (690u32, 16usize),
        (712, 8),
        (724, 4),
        (730, 2),
    ];
    let mut inferred = vec![None; 240 * 160];
    for &(f, n) in &samples {
        let ora = parse_ppm(
            &std::fs::read(format!(".framedumps/ang_postA/frame_{:05}.ppm", f)).unwrap(),
        );
        // At pure mosaic, ora[x,y] = fullres[x/n*n, y/n*n]
        // So we learn fullres at all mosaic origins
        for y in (0..160).step_by(n) {
            for x in (0..240).step_by(n) {
                let c = ora[y * 240 + x];
                let idx = y * 240 + x;
                if let Some(prev) = inferred[idx] {
                    if prev != c {
                        // content changed across frames
                    }
                }
                inferred[idx] = Some(c);
            }
        }
        // Also verify purity
        let mut impure = 0;
        for y in 0..160 {
            for x in 0..240 {
                let ox = x / n * n;
                let oy = y / n * n;
                if ora[y * 240 + x] != ora[oy * 240 + ox] {
                    impure += 1;
                }
            }
        }
        println!("ora f{f} N={n}: impure_px={impure}");
    }
    let known = inferred.iter().filter(|c| c.is_some()).count();
    println!("inferred known pixels from pow2 origins: {known}/{}", 240 * 160);

    // Our fullres at f691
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
    let mut fulls = std::collections::HashMap::new();
    for f in 0..=732u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f == 690 || f == 691 || f == 712 || f == 724 || f == 730 {
            let vram = h.0.bus.vram.clone();
            let pal = h.0.bus.palette.clone();
            let oam = h.0.bus.oam.clone();
            let base = h.0.bus.ppu.bgcnt;
            for bg in 0..4 {
                h.0.bus.ppu.bgcnt[bg] &= !0x40;
            }
            let mos = h.0.bus.ppu.mosaic;
            h.0.bus.ppu.mosaic = 0;
            for line in 0..160u16 {
                h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
            }
            let full: Vec<_> = (0..240 * 160)
                .map(|i| rgb(gba_emu::gba_framebuffer(&h)[i]))
                .collect();
            fulls.insert(f, full);
            h.0.bus.ppu.bgcnt = base;
            h.0.bus.ppu.mosaic = mos;
        }
    }

    // Compare our fullres at f690 to inferred from ora690 N=16
    let ora690 = parse_ppm(&std::fs::read(".framedumps/ang_postA/frame_00690.ppm").unwrap());
    let full690 = &fulls[&690];
    let mut match16 = 0;
    let mut tot16 = 0;
    for y in (0..160).step_by(16) {
        for x in (0..240).step_by(16) {
            tot16 += 1;
            if full690[y * 240 + x] == ora690[y * 240 + x] {
                match16 += 1;
            }
        }
    }
    println!("f690 fullres vs ora at N16 origins: {match16}/{tot16}");

    // At N=2 origins from f730, compare to our f730 fullres
    let ora730 = parse_ppm(&std::fs::read(".framedumps/ang_postA/frame_00730.ppm").unwrap());
    let full730 = &fulls[&730];
    let mut match2 = 0;
    let mut tot2 = 0;
    let mut mismatch_samples = vec![];
    for y in (0..160).step_by(2) {
        for x in (0..240).step_by(2) {
            tot2 += 1;
            if full730[y * 240 + x] == ora730[y * 240 + x] {
                match2 += 1;
            } else if mismatch_samples.len() < 5 {
                mismatch_samples.push((
                    x,
                    y,
                    full730[y * 240 + x],
                    ora730[y * 240 + x],
                ));
            }
        }
    }
    println!("f730 fullres vs ora at N2 origins: {match2}/{tot2}");
    println!("  mismatches: {mismatch_samples:?}");

    // VRAM change across fade
    // re-run counting vram diffs
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    ei = 0;
    let mut prev = vec![];
    for f in 0..=732u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 687 && f <= 732 {
            if !prev.is_empty() {
                let d = h.0.bus.vram.iter().zip(prev.iter()).filter(|(a, b)| a != b).count();
                let pd = h.0.bus.palette.iter().zip(prev.iter().skip(0)).count(); // dummy
                let _ = pd;
                if d > 0 {
                    println!("f{}: vram_delta={}", f, d);
                }
            }
            prev = h.0.bus.vram.clone();
        }
    }

    // Build dense inferred fullres from f730 (N=2 pure): every even pixel known,
    // and since pure, ora[x]=ora[x/2*2], so odd pixels equal previous even.
    // That means for N=2 pure, we know ALL pixels of the mosaicked image = fullres at even origins
    // only. Odd positions in fullres are NEVER visible under N=2!
    // Under N=15, we sample x=0,15,30,45,... which includes odd positions 15,45,...
    // x=15 is odd - NEVER constrained by any power-of-2 mosaic!
    // x=15 is odd, not multiple of 2! N=2 origins are even only.
    // So fullres[15] is unconstrained by pow2 mosaic frames!
    
    println!("\n=== key: N=15 origins mod 2 ===");
    let mut odd_origins = 0;
    let mut even_origins = 0;
    for x in (0..240).step_by(15) {
        if x % 2 == 0 {
            even_origins += 1;
        } else {
            odd_origins += 1;
        }
        print!("x={x} ");
    }
    println!("\neven_origins={even_origins} odd_origins={odd_origins}");
    println!("N=15 origins that are NOT N=2 origins (odd): unconstrained by pow2 peq!");

    // Check our fullres[15,45] vs neighbors
    let full691 = &fulls[&691];
    println!(
        "full691 around (15,45): {:?}",
        (10..25)
            .map(|x| full691[45 * 240 + x])
            .collect::<Vec<_>>()
    );
    println!(
        "full691 around (15,32): {:?}",
        (10..25)
            .map(|x| full691[32 * 240 + x])
            .collect::<Vec<_>>()
    );
}
