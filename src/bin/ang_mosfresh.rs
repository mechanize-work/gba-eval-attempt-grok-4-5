/// Fresh mosaic residual analysis at f691-730.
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
fn peq(fb: &[u32], ora: &[(u8,u8,u8)]) -> (f64, usize) {
    let mut eq=0; let mut nd=0;
    for i in 0..240*160 {
        let e=((fb[i]&0xFF) as u8, ((fb[i]>>8)&0xFF) as u8, ((fb[i]>>16)&0xFF) as u8);
        if e==ora[i] { eq+=1; } else { nd+=1; }
    }
    (eq as f64/(240.0*160.0), nd)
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
    for f in 0..=730u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f < 685 || f > 730 { continue; }
        let p = &h.0.bus.ppu;
        let ora = parse_ppm(&std::fs::read(format!(".framedumps/ang_postA/frame_{:05}.ppm", f)).unwrap());
        let (peq, nd) = peq(gba_emu::gba_framebuffer(&h), &ora);
        let mos = p.mosaic;
        let bh = (mos & 0xF) + 1;
        let bv = ((mos >> 4) & 0xF) + 1;
        let oh = ((mos >> 8) & 0xF) + 1;
        let ov = ((mos >> 12) & 0xF) + 1;
        println!("f{} peq={:.6} nd={} MOS={:04X} BGhv={},{ } OBJhv={},{} DISPCNT={:04X} BLDCNT={:04X} ALPHA={:04X}",
            f, peq, nd, mos, bh, bv, oh, ov, p.dispcnt, p.bldcnt, p.bldalpha);
        for i in 0..4 {
            let c = p.bgcnt[i];
            println!("  BG{} cnt={:04X} prio={} mos={} hofs={} vofs={} en={}",
                i, c, c&3, (c&0x40)!=0, p.bghofs[i], p.bgvofs[i],
                (p.dispcnt >> (8+i)) & 1);
        }
        if f == 691 || f == 697 || f == 700 || f == 720 {
            // residual bbox
            let fb = gba_emu::gba_framebuffer(&h);
            let mut minx=240i32; let mut maxx=0; let mut miny=160; let mut maxy=0;
            let mut by_row = vec![0u32;160];
            for pi in 0..240*160 {
                let e=((fb[pi]&0xFF) as u8, ((fb[pi]>>8)&0xFF) as u8, ((fb[pi]>>16)&0xFF) as u8);
                if e != ora[pi] {
                    let x=(pi%240) as i32; let y=(pi/240) as i32;
                    minx=minx.min(x); maxx=maxx.max(x); miny=miny.min(y); maxy=maxy.max(y);
                    by_row[y as usize]+=1;
                }
            }
            println!("  residual bbox=({},{})-({},{})", minx, miny, maxx, maxy);
            // check if residual aligns to mosaic grid
            let mut mod_h = [0u32;16];
            let mut mod_v = [0u32;16];
            for pi in 0..240*160 {
                let e=((fb[pi]&0xFF) as u8, ((fb[pi]>>8)&0xFF) as u8, ((fb[pi]>>16)&0xFF) as u8);
                if e != ora[pi] {
                    let x=pi%240; let y=pi/240;
                    mod_h[x % (bh as usize).max(1)] += 1;
                    mod_v[y % (bv as usize).max(1)] += 1;
                }
            }
            print!("  residual x%BGh: ");
            for i in 0..(bh as usize).min(16) { print!("{}:{} ", i, mod_h[i]); }
            println!();
            print!("  residual y%BGv: ");
            for i in 0..(bv as usize).min(16) { print!("{}:{} ", i, mod_v[i]); }
            println!();
            // sample diffs
            let mut shown=0;
            for pi in 0..240*160 {
                let e=((fb[pi]&0xFF) as u8, ((fb[pi]>>8)&0xFF) as u8, ((fb[pi]>>16)&0xFF) as u8);
                if e != ora[pi] {
                    let x=pi%240; let y=pi/240;
                    // also show mosaic-origin pixel from emu
                    let ox = x / bh as usize * bh as usize;
                    let oy = y / bv as usize * bv as usize;
                    let oi = oy*240+ox;
                    let eo=((fb[oi]&0xFF) as u8, ((fb[oi]>>8)&0xFF) as u8, ((fb[oi]>>16)&0xFF) as u8);
                    let oo=ora[oi];
                    println!("    ({},{}) emu={:?} ora={:?} | origin({},{}) emu={:?} ora={:?}",
                        x,y,e,ora[pi], ox,oy,eo,oo);
                    shown+=1;
                    if shown>=8 { break; }
                }
            }
        }
    }
}
