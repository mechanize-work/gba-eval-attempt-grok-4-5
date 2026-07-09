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
        if r == er && g == eg && b == eb { eq += 1; }
    }
    eq as f64 / n as f64
}
fn main() {
    for rom in ["anguna", "another-world", "meteorain", "trogdor", "xniq"] {
        let path = format!("dev-roms/{}.gba", rom);
        let data = std::fs::read(&path).unwrap();
        let mut h = gba_emu::create_gba();
        gba_emu::gba_load_rom(&mut h, &data);
        for f in 0..=100u32 {
            gba_emu::gba_run_frame(&mut h);
            let _ = gba_emu::gba_take_audio(&mut h);
            if f == 0 || f == 30 || f == 60 || f == 100 {
                let ppm = std::fs::read(format!(".framedumps/idle_{}/frame_{:05}.ppm", rom, f)).unwrap();
                let peq = peq_ppm(gba_emu::gba_framebuffer(&h), &ppm);
                println!("{:<16} f{:<3} peq={:.6}", rom, f, peq);
            }
        }
    }
}
