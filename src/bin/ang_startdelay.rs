fn peq_ppm(fb: &[u32], ppm: &[u8]) -> f64 {
    assert_eq!(&ppm[0..3], b"P6\n");
    let mut pos = 3usize;
    let mut tokens = 0u32;
    while tokens < 3 && pos < ppm.len() {
        while pos < ppm.len() && ppm[pos].is_ascii_whitespace() { pos += 1; }
        if pos < ppm.len() && ppm[pos] == b'#' {
            while pos < ppm.len() && ppm[pos] != b'\n' { pos += 1; }
            continue;
        }
        while pos < ppm.len() && !ppm[pos].is_ascii_whitespace() { pos += 1; }
        tokens += 1;
    }
    if pos < ppm.len() { pos += 1; }
    let data = &ppm[pos..];
    let n = 240 * 160;
    let mut eq = 0usize;
    for pi in 0..n {
        let (r, g, b) = (data[pi * 3], data[pi * 3 + 1], data[pi * 3 + 2]);
        let er = (fb[pi] & 0xFF) as u8;
        let eg = ((fb[pi] >> 8) & 0xFF) as u8;
        let eb = ((fb[pi] >> 16) & 0xFF) as u8;
        if r == er && g == eg && b == eb {
            eq += 1;
        }
    }
    eq as f64 / n as f64
}
fn max_red(fb: &[u32]) -> u8 {
    let mut m = 0u8;
    for &p in fb.iter().take(240 * 160) {
        let r = (p & 0xFF) as u8;
        let g = ((p >> 8) & 0xFF) as u8;
        let b = ((p >> 16) & 0xFF) as u8;
        if r > 50 && g < 30 && b < 30 {
            m = m.max(r);
        }
    }
    m
}
fn run(tag: &str, events: &[(u32, u16)], until: u32) {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut ei = 0usize;
    let mut first_fade = None;
    for f in 0..=until {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let fb = gba_emu::gba_framebuffer(&h);
        let mr = max_red(fb);
        if first_fade.is_none() && f > 100 && mr > 0 && mr < 239 {
            first_fade = Some((f, mr));
        }
        if f == 246 || f == 247 || f == 251 || f == 269 || f == 279 || f == 300 || f == until {
            let ppm_path = format!(".framedumps/ang_fres691/frame_{:05}.ppm", f);
            let peq = if std::path::Path::new(&ppm_path).exists() {
                peq_ppm(fb, &std::fs::read(&ppm_path).unwrap())
            } else {
                -1.0
            };
            println!(
                "{} f{} max_red={} peq={:.4} BLDALPHA={:04X}",
                tag, f, mr, peq, h.0.bus.ppu.bldalpha
            );
        }
    }
    println!("{} first_fade={:?}", tag, first_fade);
}
fn main() {
    // no keys
    run("nokey", &[], 300);
    // start at 150 as usual
    run("s150", &[(150, 0x008), (170, 0x000)], 300);
    // start at 244 (3 frames before oracle fade)
    run("s244", &[(244, 0x008), (264, 0x000)], 300);
    // start at 240
    run("s240", &[(240, 0x008), (260, 0x000)], 300);
    // hold start from 150 forever
    run("hold150", &[(150, 0x008)], 300);
}
