/// Where is tan (198,181,132) in our renders vs oracle?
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
fn rerender(h: &mut gba_emu::EmuHandle) {
    for line in 0..160u16 {
        let vram = unsafe { std::slice::from_raw_parts(h.0.bus.vram.as_ptr(), h.0.bus.vram.len()) };
        let pal = unsafe { std::slice::from_raw_parts(h.0.bus.palette.as_ptr(), h.0.bus.palette.len()) };
        let oam = unsafe { std::slice::from_raw_parts(h.0.bus.oam.as_ptr(), h.0.bus.oam.len()) };
        h.0.bus.ppu.render_scanline(line, vram, pal, oam);
    }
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
    for f in 0..=691u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    let ora = parse_ppm(&std::fs::read(".framedumps/ang_postA/frame_00691.ppm").unwrap());
    let tan = (198u8,181,132);
    // our mosaiced
    let fb = gba_emu::gba_framebuffer(&h).to_vec();
    let mut our_tan=0; let mut ora_tan=0;
    let mut our_tan_pos=vec![]; let mut ora_tan_only=vec![];
    for y in 0..160 {
        for x in 0..240 {
            let e=rgb(fb[y*240+x]);
            if e==tan { our_tan+=1; if our_tan_pos.len()<5 { our_tan_pos.push((x,y)); } }
            if ora[y*240+x]==tan {
                ora_tan+=1;
                if e!=tan && ora_tan_only.len()<10 { ora_tan_only.push((x,y,e)); }
            }
        }
    }
    println!("our tan px={} ora tan px={}", our_tan, ora_tan);
    println!("our tan samples: {:?}", our_tan_pos);
    println!("ora tan where we differ samples: {:?}", ora_tan_only);

    // fullres
    h.0.bus.ppu.bgcnt[2]&=!0x40; h.0.bus.ppu.bgcnt[3]&=!0x40;
    rerender(&mut h);
    let fr = gba_emu::gba_framebuffer(&h).to_vec();
    let mut fr_tan=0; let mut fr_pos=vec![];
    for y in 0..160 {
        for x in 0..240 {
            if rgb(fr[y*240+x])==tan {
                fr_tan+=1;
                if fr_pos.len()<20 { fr_pos.push((x,y)); }
            }
        }
    }
    println!("fullres tan px={} samples: {:?}", fr_tan, fr_pos);

    // BG3 only fullres: where is tan?
    h.0.bus.ppu.dispcnt = (h.0.bus.ppu.dispcnt & !0x1F00) | 0x800;
    h.0.bus.ppu.bldcnt = 0;
    h.0.bus.ppu.bgcnt[3]&=!0x40;
    rerender(&mut h);
    let b3 = gba_emu::gba_framebuffer(&h).to_vec();
    let mut b3_tan=0; let mut b3_pos=vec![];
    let mut b3_at_res=0; let mut res_tot=0;
    let n=15usize;
    for y in 0..160 {
        for x in 0..240 {
            if rgb(b3[y*240+x])==tan {
                b3_tan+=1;
                if b3_pos.len()<15 { b3_pos.push((x,y)); }
            }
            let ox=x/n*n; let oy=y/n*n;
            // residual of baseline: need baseline mosaic again - use ora non-self
            if ora[y*240+x]!=ora[oy*240+ox] {
                res_tot+=1;
                if rgb(b3[y*240+x])==ora[y*240+x] { b3_at_res+=1; }
            }
        }
    }
    println!("BG3 fullres tan px={} samples: {:?}", b3_tan, b3_pos);
    println!("residual positions where BG3 fullres==ora: {}/{}", b3_at_res, res_tot);

    // BG3 mosaiced only
    h.0.bus.ppu.bgcnt[3]|=0x40;
    h.0.bus.ppu.mosaic=0x00EE;
    rerender(&mut h);
    let b3m = gba_emu::gba_framebuffer(&h).to_vec();
    let mut eq=0;
    for i in 0..240*160 { if rgb(b3m[i])==ora[i] {eq+=1;} }
    println!("BG3 mos only peq={:.6}", eq as f64/(240.0*160.0));

    // Check: for residual, is ora color equal to BG3 fullres at some offset?
    // Search nearest tan in BG3 fullres for first residual
    let (rx,ry)=(16,45);
    println!("ora({},{})={:?} BG3full={:?}", rx,ry, ora[ry*240+rx], rgb(b3[ry*240+rx]));
    // find nearest tan in BG3
    let mut best=9999; let mut bp=(0,0);
    for y in 0..160 {
        for x in 0..240 {
            if rgb(b3[y*240+x])==tan {
                let d=(x as i32-rx as i32).abs()+(y as i32-ry as i32).abs();
                if d<best { best=d; bp=(x,y); }
            }
        }
    }
    println!("nearest BG3 tan to (16,45): {:?} dist={}", bp, best);

    // Scanline of y=45: print where non-black in ora, our mos, BG3 full, BG3 mos
    // restore full composite mos
    println!("\ny=45 row analysis (x=0..60): show ora R, b3full R");
    print!("ora: ");
    for x in 0..60 { print!("{:3}", ora[45*240+x].0); }
    println!();
    print!("b3f: ");
    for x in 0..60 { print!("{:3}", rgb(b3[45*240+x]).0); }
    println!();
    
    // With mosaic, what x does BG3 sample for each screen x?
    // And what color at tilemap for each x fullres
    // Count how many residual pixels have ora color present in BG3 fullres at all
    let mut anywhere=0;
    for y in 0..160 {
        for x in 0..240 {
            let ox=x/n*n; let oy=y/n*n;
            if ora[y*240+x]!=ora[oy*240+ox] {
                let c=ora[y*240+x];
                let mut found=false;
                for i in 0..240*160 {
                    if rgb(b3[i])==c { found=true; break; }
                }
                if found { anywhere+=1; }
            }
        }
    }
    println!("residual ora color exists in BG3 fullres: {}/{}", anywhere, res_tot);
}
