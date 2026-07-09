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
fn rgb(p:u32)->(u8,u8,u8){((p&0xFF) as u8,((p>>8)&0xFF) as u8,((p>>16)&0xFF) as u8)}
fn peq(fb:&[u32], ora:&[(u8,u8,u8)])->f64 {
    let mut eq=0; for i in 0..240*160 { if rgb(fb[i])==ora[i] {eq+=1;} } eq as f64/(240.0*160.0)
}
fn main() {
    // anguna postA key frames
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
        (760,0x001),(780,0x000),
    ];
    let mut ei=0;
    let mut sum=0.0; let mut n=0.0; let mut minp=1.0; let mut minf=0u32;
    for f in 0..=920u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f % 50 == 0 || (f>=680 && f<=735) || f>=750 {
            let path = format!(".framedumps/ang_postA/frame_{:05}.ppm", f);
            if let Ok(ppm) = std::fs::read(&path) {
                let p = peq(gba_emu::gba_framebuffer(&h), &parse_ppm(&ppm));
                if f>=680 && f<=735 {
                    if p < minp { minp=p; minf=f; }
                    sum+=p; n+=1.0;
                }
                if f % 50 == 0 || p < 0.999 {
                    println!("ang f{} peq={:.6} MOS={:04X}", f, p, h.0.bus.ppu.mosaic);
                }
            }
        }
    }
    println!("mosaic range avg peq={:.6} min={:.6}@f{}", sum/n, minp, minf);
}
