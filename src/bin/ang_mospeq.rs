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
fn peq(fb:&[u32], ora:&[(u8,u8,u8)])->(f64,usize) {
    let mut eq=0; for i in 0..240*160 { if rgb(fb[i])==ora[i] {eq+=1;} }
    (eq as f64/(240.0*160.0), 240*160-eq)
}
fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0;
    let mut prev_mos = 0u16;
    for f in 0..=735u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        let mos_before = h.0.bus.ppu.mosaic;
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let mos_after = h.0.bus.ppu.mosaic;
        if f >= 680 && f <= 735 {
            let path = format!(".framedumps/ang_postA/frame_{:05}.ppm", f);
            if let Ok(ppm) = std::fs::read(&path) {
                let ora = parse_ppm(&ppm);
                let fb = gba_emu::gba_framebuffer(&h);
                let (p, res) = peq(fb, &ora);
                let n = ((mos_before & 0xF) + 1) as usize;
                // ora self-mos with N from mos_before
                let mut seq=0;
                for y in 0..160 {
                    for x in 0..240 {
                        if ora[y*240+x]==ora[(y/n*n)*240+(x/n*n)] { seq+=1; }
                    }
                }
                let sp = seq as f64/(240.0*160.0);
                println!("f{} peq={:.6} res={} MOS_vis={:04X}(N={}) MOS_end={:04X} ora_self={:.6} {}",
                    f, p, res, mos_before, n, mos_after, sp,
                    if (p-sp).abs()<1e-9 { "MATCH_SELF" } else { "" });
            }
        }
        prev_mos = mos_after;
        let _ = prev_mos;
    }
}
