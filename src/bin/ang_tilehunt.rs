/// Search which tile base / size / pos best matches oracle at f762.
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
fn expand(c: u16) -> (u8,u8,u8) {
    let r=(c&0x1F) as u8; let g=((c>>5)&0x1F) as u8; let b=((c>>10)&0x1F) as u8;
    ((r<<3)|(r>>2),(g<<3)|(g>>2),(b<<3)|(b>>2))
}
fn match_at(vram:&[u8], pal:&[u8], ora:&[(u8,u8,u8)], tile:u32, sw:i32, sh:i32, x0:i32, y0:i32, map1d:bool) -> (usize,usize) {
    let tw = sw/8; let th = sh/8;
    let mut m=0usize; let mut n=0usize;
    for ty in 0..th {
        for tx in 0..tw {
            let tn = if map1d { tile + (ty as u32)*(tw as u32) + tx as u32 }
                     else { tile + (ty as u32)*32 + tx as u32 };
            if tn >= 1024 { continue; }
            for fy in 0..8i32 {
                for fx in 0..8i32 {
                    let toff = 0x10000 + tn*32 + (fy as u32)*4 + (fx as u32)/2;
                    let b = vram[toff as usize];
                    let idx = if fx&1!=0 { b>>4 } else { b&0xf };
                    if idx==0 { continue; }
                    let po = (256 + idx as u32) as usize * 2; // pal bank 0
                    let c = expand((pal[po] as u16)|((pal[po+1] as u16)<<8));
                    let sx = x0 + tx*8 + fx; let sy = y0 + ty*8 + fy;
                    if sx<0||sy<0||sx>=240||sy>=160 { continue; }
                    n+=1;
                    if c == ora[(sy*240+sx) as usize] { m+=1; }
                }
            }
        }
    }
    (m,n)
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
    for f in 0..=762u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    let vram = h.0.bus.vram.clone();
    let pal = h.0.bus.palette.clone();
    let ora = parse_ppm(&std::fs::read(".framedumps/ang_fix920/frame_00762.ppm").unwrap());
    // search tile bases 0..64, positions near (120,19), sizes 32x32 and 16x32, 2D
    let mut best: Vec<(f64, u32, i32, i32, i32, i32, bool)> = Vec::new();
    for tile in 0u32..64 {
        for &(sw,sh) in &[(32i32,32),(16,32),(32,16),(16,16)] {
            for dx in -3i32..=3 {
                for dy in -3i32..=3 {
                    let x0 = 120 + dx; let y0 = 19 + dy;
                    for map1d in [false, true] {
                        let (m,n) = match_at(&vram, &pal, &ora, tile, sw, sh, x0, y0, map1d);
                        if n < 50 { continue; }
                        let r = m as f64 / n as f64;
                        if r > 0.6 {
                            best.push((r, tile, sw, sh, x0, y0, map1d));
                        }
                    }
                }
            }
        }
    }
    best.sort_by(|a,b| b.0.partial_cmp(&a.0).unwrap());
    println!("top matches for f762:");
    for (r,tile,sw,sh,x0,y0,m1d) in best.iter().take(20) {
        println!("  {:.1}% tile={} {}x{} at ({},{}) {}D", r*100.0, tile, sw, sh, x0, y0, if *m1d {1} else {2});
    }
    // also try tile=9 (standing) at various pos for f762 - maybe attack hasn't started in ora
    println!("standing tile9 at f760 pos:");
    let (m,n) = match_at(&vram, &pal, &ora, 9, 16, 32, 124, 19, false);
    println!("  tile9 16x32 (124,19) 2D: {}/{} ({:.1}%)", m, n, 100.0*m as f64/n as f64);
    let (m,n) = match_at(&vram, &pal, &ora, 9, 16, 32, 120, 19, false);
    println!("  tile9 16x32 (120,19) 2D: {}/{} ({:.1}%)", m, n, 100.0*m as f64/n as f64);
    // Compare oracle f762 vs f760 peq - is ora still standing?
    let ora760 = parse_ppm(&std::fs::read(".framedumps/ang_fix920/frame_00760.ppm").unwrap());
    let mut eq=0; for i in 0..240*160 { if ora[i]==ora760[i] { eq+=1; } }
    println!("ora f762 vs f760 peq={:.6}", eq as f64/(240.0*160.0));
    let ora761 = parse_ppm(&std::fs::read(".framedumps/ang_fix920/frame_00761.ppm").unwrap());
    let mut eq=0; for i in 0..240*160 { if ora761[i]==ora760[i] { eq+=1; } }
    println!("ora f761 vs f760 peq={:.6}", eq as f64/(240.0*160.0));
    let mut eq=0; for i in 0..240*160 { if ora[i]==ora761[i] { eq+=1; } }
    println!("ora f762 vs f761 peq={:.6}", eq as f64/(240.0*160.0));
}
