/// Investigate peq residual around f822 (post-mosaic, MOS=0)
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
        (760,0x001),(780,0x000),
    ];
    let mut ei=0;
    for f in 0..=840u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 810 && f <= 840 {
            let path = format!(".framedumps/ang_postA/frame_{:05}.ppm", f);
            let ora = parse_ppm(&std::fs::read(&path).unwrap());
            let fb = gba_emu::gba_framebuffer(&h);
            let (p, res) = peq(fb, &ora);
            let ppu = &h.0.bus.ppu;
            println!("f{} peq={:.6} res={} MOS={:04X} DC={:04X} BC={:04X} BA={:04X} bgcnt={:04X},{:04X},{:04X},{:04X}",
                f, p, res, ppu.mosaic, ppu.dispcnt, ppu.bldcnt, ppu.bldalpha,
                ppu.bgcnt[0], ppu.bgcnt[1], ppu.bgcnt[2], ppu.bgcnt[3]);
            if f == 822 && res > 0 {
                // residual map
                let mut ys=std::collections::BTreeMap::new();
                let mut samples=0;
                for y in 0..160 {
                    for x in 0..240 {
                        let e=rgb(fb[y*240+x]);
                        if e != ora[y*240+x] {
                            *ys.entry(y).or_insert(0)+=1;
                            if samples < 20 {
                                println!("  res ({},{}) emu={:?} ora={:?}", x,y,e,ora[y*240+x]);
                                samples+=1;
                            }
                        }
                    }
                }
                println!("residual rows: {:?}", ys.iter().take(30).collect::<Vec<_>>());
                // bounding box
                let mut minx=240; let mut maxx=0; let mut miny=160; let mut maxy=0;
                for y in 0..160 {
                    for x in 0..240 {
                        if rgb(fb[y*240+x]) != ora[y*240+x] {
                            minx=minx.min(x); maxx=maxx.max(x);
                            miny=miny.min(y); maxy=maxy.max(y);
                        }
                    }
                }
                println!("bbox ({},{})-({},{})", minx,miny,maxx,maxy);
            }
        }
    }
}
