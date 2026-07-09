/// Full peq scan vs ang_postA with complete ang_post.rep (incl A@820).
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
    let events: Vec<(u32, u16)> = std::fs::read_to_string(".framedumps/ang_post.rep")
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let mut p = l.split_whitespace();
            (
                p.next().unwrap().parse().unwrap(),
                u16::from_str_radix(p.next().unwrap(), 16).unwrap(),
            )
        })
        .collect();
    println!("events: {events:?}");

    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut ei = 0;
    let mut bad = vec![];
    let mut last_good = 0u32;
    let nframes = 920u32;
    for f in 0..nframes {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);

        let path = format!(".framedumps/ang_postA/frame_{:05}.ppm", f);
        let Ok(data) = std::fs::read(&path) else {
            println!("missing ora f{f}");
            break;
        };
        let ora = parse_ppm(&data);
        let fb = gba_emu::gba_framebuffer(&h);
        let mut eq = 0usize;
        let mut minx = 240usize;
        let mut maxx = 0usize;
        let mut miny = 160usize;
        let mut maxy = 0usize;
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
            last_good = f;
        } else {
            let mos = h.0.bus.ppu.mosaic;
            let dc = h.0.bus.ppu.dispcnt;
            let bc = h.0.bus.ppu.bldcnt;
            let ba = h.0.bus.ppu.bldalpha;
            println!(
                "f{f} peq={p:.6} res={res} bbox=({minx},{miny})-({maxx},{maxy}) MOS={mos:04X} DC={dc:04X} BC={bc:04X} BA={ba:04X}"
            );
            bad.push((f, p, res));
        }
        if f % 100 == 0 || f == nframes - 1 {
            println!("… f{f} peq={p:.6} (last perfect={last_good})");
        }
    }
    println!("\n=== summary: {} imperfect frames ===", bad.len());
    // group consecutive
    if !bad.is_empty() {
        let mut start = bad[0].0;
        let mut prev = bad[0].0;
        let mut min_p = bad[0].1;
        let mut max_res = bad[0].2;
        for &(f, p, res) in &bad[1..] {
            if f == prev + 1 {
                prev = f;
                min_p = min_p.min(p);
                max_res = max_res.max(res);
            } else {
                println!(
                    "  f{start}-{prev}: min_peq={min_p:.6} max_res={max_res}"
                );
                start = f;
                prev = f;
                min_p = p;
                max_res = res;
            }
        }
        println!("  f{start}-{prev}: min_peq={min_p:.6} max_res={max_res}");
    }
}
