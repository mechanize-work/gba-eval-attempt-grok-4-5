/// Longer anguna run with extended inputs; dump peq vs oracle session.
/// Uses oracle session for frames beyond ang_postA (920).
fn rgb(p: u32) -> (u8, u8, u8) {
    ((p & 0xFF) as u8, ((p >> 8) & 0xFF) as u8, ((p >> 16) as u8))
}
fn rgba_to_rgb(rgba: &[u8]) -> Vec<(u8, u8, u8)> {
    (0..240 * 160)
        .map(|i| (rgba[i * 4], rgba[i * 4 + 1], rgba[i * 4 + 2]))
        .collect()
}
fn main() {
    // Extended replay: continue walking + attacking after f840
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
        // continue
        (900, 0x010), // right
        (920, 0x000),
        (950, 0x001), // A
        (970, 0x000),
        (1000, 0x020), // left
        (1020, 0x000),
        (1050, 0x001),
        (1070, 0x000),
        (1100, 0x010),
        (1120, 0x000),
        (1150, 0x001),
        (1170, 0x000),
    ];

    // Write replay for oracle
    let mut rep = String::new();
    for (f, k) in &events {
        rep.push_str(&format!("{f} {k:03X}\n"));
    }
    std::fs::write(".framedumps/ang_long.rep", &rep).unwrap();

    let nframes = 1200u32;
    // Oracle dump
    let status = std::process::Command::new("oracle")
        .args([
            "run",
            "dev-roms/anguna.gba",
            &nframes.to_string(),
            "--replay",
            ".framedumps/ang_long.rep",
            "--dump-frames",
            ".framedumps/ang_long_o",
        ])
        .status()
        .expect("oracle");
    assert!(status.success());

    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut ei = 0;
    let mut bad = vec![];
    let mut last_perfect = 0u32;
    for f in 0..nframes {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);

        // Oracle dumps PPM or RGBA? --dump-frames writes PPM per help
        let path_ppm = format!(".framedumps/ang_long_o/frame_{:05}.ppm", f);
        let path_rgba = format!(".framedumps/ang_long_o/frame_{:05}.rgba", f);
        let ora = if std::path::Path::new(&path_ppm).exists() {
            let ppm = std::fs::read(&path_ppm).unwrap();
            // parse ppm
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
                .collect::<Vec<_>>()
        } else {
            let rgba = std::fs::read(&path_rgba).unwrap();
            rgba_to_rgb(&rgba)
        };

        let fb = gba_emu::gba_framebuffer(&h);
        let mut eq = 0;
        let mut minx = 240;
        let mut maxx = 0;
        let mut miny = 160;
        let mut maxy = 0;
        for y in 0..160 {
            for x in 0..240 {
                let i = y * 240 + x;
                if rgb(fb[i]) == ora[i] {
                    eq += 1;
                } else {
                    minx = minx.min(x);
                    maxx = maxx.max(x);
                    miny = miny.min(y);
                    maxy = maxy.max(y);
                }
            }
        }
        let p = eq as f64 / (240.0 * 160.0);
        let res = 240 * 160 - eq;
        if res == 0 {
            last_perfect = f;
        } else {
            let mos = h.0.bus.ppu.mosaic;
            if bad.len() < 40 || f % 50 == 0 {
                println!(
                    "f{f} peq={p:.6} res={res} bbox=({minx},{miny})-({maxx},{maxy}) MOS={mos:04X}"
                );
            }
            bad.push((f, p, res));
        }
        if f % 100 == 0 {
            println!("… f{f} peq={p:.6} last_perfect={last_perfect}");
        }
    }
    println!("\nbad frames: {}", bad.len());
    // group
    if !bad.is_empty() {
        let mut start = bad[0].0;
        let mut prev = bad[0].0;
        let mut min_p = bad[0].1;
        for &(f, p, _) in &bad[1..] {
            if f == prev + 1 {
                prev = f;
                min_p = min_p.min(p);
            } else {
                println!("  f{start}-{prev} min_peq={min_p:.6}");
                start = f;
                prev = f;
                min_p = p;
            }
        }
        println!("  f{start}-{prev} min_peq={min_p:.6}");
    }
}
