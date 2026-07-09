fn parse_ppm(ppm: &[u8]) -> Vec<(u8,u8,u8)> {
    assert_eq!(&ppm[0..3], b"P6\n");
    let mut pos = 3usize; let mut tokens = 0u32;
    while tokens < 3 && pos < ppm.len() {
        while pos < ppm.len() && ppm[pos].is_ascii_whitespace() { pos += 1; }
        if pos < ppm.len() && ppm[pos] == b'#' { while pos < ppm.len() && ppm[pos] != b'\n' { pos += 1; } continue; }
        while pos < ppm.len() && !ppm[pos].is_ascii_whitespace() { pos += 1; }
        tokens += 1;
    }
    if pos < ppm.len() { pos += 1; }
    let data = &ppm[pos..];
    (0..240*160).map(|i| (data[i*3], data[i*3+1], data[i*3+2])).collect()
}
fn peq(fb: &[u32], ora: &[(u8,u8,u8)]) -> f64 {
    let mut eq=0; for i in 0..240*160 {
        let e=((fb[i]&0xFF) as u8, ((fb[i]>>8)&0xFF) as u8, ((fb[i]>>16)&0xFF) as u8);
        if e==ora[i] { eq+=1; }
    }
    eq as f64/(240.0*160.0)
}
fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
        (760,0x001),(780,0x000),(820,0x001),(840,0x000),
    ];
    let mut ei=0;
    let mut min_peq = 1.0f64;
    let mut min_f = 0u32;
    for f in 0..=920u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let p = format!(".framedumps/ang_postA/frame_{:05}.ppm", f);
        if !std::path::Path::new(&p).exists() { continue; }
        let peq = peq(gba_emu::gba_framebuffer(&h), &parse_ppm(&std::fs::read(&p).unwrap()));
        if peq < min_peq { min_peq = peq; min_f = f; }
        if f % 50 == 0 || f >= 755 && f <= 850 || (peq - 1.0).abs() > 1e-9 {
            if f % 50 == 0 || f >= 755 && f <= 850 || peq < 0.999 {
                println!("f{} peq={:.6}", f, peq);
            }
        }
    }
    println!("min peq={:.6} at f{}", min_peq, min_f);
}
