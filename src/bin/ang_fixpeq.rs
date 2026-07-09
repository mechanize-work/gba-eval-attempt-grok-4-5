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
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32, u16)> = vec![
        (150, 0x008), (170, 0x000), (250, 0x001), (270, 0x000),
        (350, 0x001), (370, 0x000), (450, 0x001), (470, 0x000),
        (550, 0x001), (570, 0x000), (650, 0x001), (670, 0x000),
    ];
    let mut ei = 0usize;
    let checkpoints = [0u32, 100, 150, 153, 160, 200, 250, 279, 300, 400, 500, 600, 650, 680, 688, 690, 691, 694, 700];
    for f in 0..=700u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if checkpoints.contains(&f) {
            let p = format!(".framedumps/ang_fix691/frame_{:05}.ppm", f);
            let peq = peq_ppm(gba_emu::gba_framebuffer(&h), &std::fs::read(&p).unwrap());
            println!("f{} peq={:.6} MOS={:04X} DISPCNT={:04X} BLDALPHA={:04X}",
                f, peq, h.0.bus.ppu.mosaic, h.0.bus.ppu.dispcnt, h.0.bus.ppu.bldalpha);
        }
    }
}
