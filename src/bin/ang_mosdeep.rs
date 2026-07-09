/// Deep residual analysis at f691: where do residual colors come from?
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
fn rerender(h: &mut gba_emu::EmuHandle) {
    // re-latch affine if needed
    for line in 0..160u16 {
        let vram = unsafe { std::slice::from_raw_parts(h.0.bus.vram.as_ptr(), h.0.bus.vram.len()) };
        let pal = unsafe { std::slice::from_raw_parts(h.0.bus.palette.as_ptr(), h.0.bus.palette.len()) };
        let oam = unsafe { std::slice::from_raw_parts(h.0.bus.oam.as_ptr(), h.0.bus.oam.len()) };
        h.0.bus.ppu.render_scanline(line, vram, pal, oam);
    }
}
fn run_to(h: &mut gba_emu::EmuHandle, target: u32) {
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0;
    for f in 0..=target {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(h);
        let _ = gba_emu::gba_take_audio(h);
    }
}
fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    run_to(&mut h, 691);
    let ora = parse_ppm(&std::fs::read(".framedumps/ang_postA/frame_00691.ppm").unwrap());
    let p = &h.0.bus.ppu;
    println!("regs: MOS={:04X} DC={:04X} BC={:04X} BA={:04X}", p.mosaic, p.dispcnt, p.bldcnt, p.bldalpha);
    println!("bgcnt={:04X},{:04X},{:04X},{:04X}", p.bgcnt[0],p.bgcnt[1],p.bgcnt[2],p.bgcnt[3]);
    println!("bd pal0 raw... check palette");
    let pal0 = u16::from_le_bytes([h.0.bus.palette[0], h.0.bus.palette[1]]);
    println!("pal0={:04X}", pal0);

    // Baseline peq
    let fb = gba_emu::gba_framebuffer(&h).to_vec();
    println!("baseline peq={:.6}", peq(&fb, &ora));

    // Trials: mosaic bits
    let base = (p.dispcnt, p.bldcnt, p.bldalpha, p.mosaic, p.bgcnt);
    let trials: Vec<(&str, Box<dyn Fn(&mut gba_emu::EmuHandle)>)> = vec![
        ("no BG2 mos", Box::new(|h| { h.0.bus.ppu.bgcnt[2] &= !0x40; })),
        ("no BG3 mos", Box::new(|h| { h.0.bus.ppu.bgcnt[3] &= !0x40; })),
        ("no both mos", Box::new(|h| { h.0.bus.ppu.bgcnt[2]&=!0x40; h.0.bus.ppu.bgcnt[3]&=!0x40; })),
        ("only BG3 mos", Box::new(|h| { h.0.bus.ppu.bgcnt[2]&=!0x40; h.0.bus.ppu.bgcnt[3]|=0x40; })),
        ("only BG2 mos", Box::new(|h| { h.0.bus.ppu.bgcnt[2]|=0x40; h.0.bus.ppu.bgcnt[3]&=!0x40; })),
        ("MOS=0", Box::new(|h| { h.0.bus.ppu.mosaic = 0; })),
        ("MOS=FF", Box::new(|h| { h.0.bus.ppu.mosaic = 0x00FF; })),
        ("MOS=EE", Box::new(|h| { h.0.bus.ppu.mosaic = 0x00EE; })),
        ("no blend", Box::new(|h| { h.0.bus.ppu.bldcnt = 0; })),
        ("blend BG3 2nd", Box::new(|h| { h.0.bus.ppu.bldcnt = 0x0844; })), // BG2 1st BG3 2nd
        ("blend BG3 2nd EVA0", Box::new(|h| { h.0.bus.ppu.bldcnt = 0x0844; h.0.bus.ppu.bldalpha=0x0F00; })),
        ("BG3 only no mos", Box::new(|h| {
            h.0.bus.ppu.dispcnt = (h.0.bus.ppu.dispcnt & !0x1F00) | 0x800;
            h.0.bus.ppu.bgcnt[3] &= !0x40;
            h.0.bus.ppu.bldcnt = 0;
        })),
        ("BG3 only with mos", Box::new(|h| {
            h.0.bus.ppu.dispcnt = (h.0.bus.ppu.dispcnt & !0x1F00) | 0x800;
            h.0.bus.ppu.bgcnt[3] |= 0x40;
            h.0.bus.ppu.bldcnt = 0;
        })),
        ("BG2 only no mos", Box::new(|h| {
            h.0.bus.ppu.dispcnt = (h.0.bus.ppu.dispcnt & !0x1F00) | 0x400;
            h.0.bus.ppu.bgcnt[2] &= !0x40;
            h.0.bus.ppu.bldcnt = 0;
        })),
        ("BG2+BG3 no blend no mos", Box::new(|h| {
            h.0.bus.ppu.bgcnt[2]&=!0x40; h.0.bus.ppu.bgcnt[3]&=!0x40;
            h.0.bus.ppu.bldcnt = 0;
        })),
        ("BG2+BG3 no blend both mos", Box::new(|h| {
            h.0.bus.ppu.bgcnt[2]|=0x40; h.0.bus.ppu.bgcnt[3]|=0x40;
            h.0.bus.ppu.bldcnt = 0;
        })),
    ];
    for (name, f) in &trials {
        // restore
        h.0.bus.ppu.dispcnt = base.0;
        h.0.bus.ppu.bldcnt = base.1;
        h.0.bus.ppu.bldalpha = base.2;
        h.0.bus.ppu.mosaic = base.3;
        h.0.bus.ppu.bgcnt = base.4;
        f(&mut h);
        rerender(&mut h);
        let p = peq(gba_emu::gba_framebuffer(&h), &ora);
        println!("{:<28} peq={:.6}", name, p);
    }

    // Find residual color (198,181,132) in palette
    let target = (198u8,181u8,132u8);
    println!("\nPalette entries matching residual-ish:");
    for i in 0..256 {
        let raw = u16::from_le_bytes([h.0.bus.palette[i*2], h.0.bus.palette[i*2+1]]);
        let r5=(raw&0x1F) as u8; let g5=((raw>>5)&0x1F) as u8; let b5=((raw>>10)&0x1F) as u8;
        let r=r5<<3|r5>>2; let g=g5<<3|g5>>2; let b=b5<<3|b5>>2;
        if (r,g,b)==target {
            println!("  pal[{i}] = {raw:04X} -> {r},{g},{b}");
        }
    }

    // Compare f690 ora vs f691 ora at residual of f691
    let ora690 = parse_ppm(&std::fs::read(".framedumps/ang_postA/frame_00690.ppm").unwrap());
    let mut match690=0; let mut tot=0;
    let n=15usize;
    for y in 0..160 {
        for x in 0..240 {
            let ox=x/n*n; let oy=y/n*n;
            if ora[y*240+x] != ora[oy*240+ox] {
                tot+=1;
                if ora[y*240+x]==ora690[y*240+x] { match690+=1; }
            }
        }
    }
    println!("\nresidual pixels equal to ora690 same pos: {}/{}", match690, tot);

    // Is residual equal to ora690 mosaiced at N=16?
    let mut match690m=0;
    for y in 0..160 {
        for x in 0..240 {
            let ox=x/n*n; let oy=y/n*n;
            if ora[y*240+x] != ora[oy*240+ox] {
                // N16 origin of 690
                let sx=x/16*16; let sy=y/16*16;
                if ora[y*240+x]==ora690[sy*240+sx] { match690m+=1; }
            }
        }
    }
    println!("residual eq ora690 N16-origin: {}/{}", match690m, tot);

    // What if residual = ora at (x,y) with N=16 mosaic of something?
    // Check: does ora691 equal N16-mosaic of ora690? 
    let mut eq=0;
    for y in 0..160 {
        for x in 0..240 {
            let sx=x/16*16; let sy=y/16*16;
            if ora[y*240+x]==ora690[sy*240+sx] { eq+=1; }
        }
    }
    println!("ora691 vs N16-mos(ora690): {:.6}", eq as f64/(240.0*160.0));

    // ora691 vs N15-mos(ora690)
    let mut eq=0;
    for y in 0..160 {
        for x in 0..240 {
            let sx=x/15*15; let sy=y/15*15;
            if ora[y*240+x]==ora690[sy*240+sx] { eq+=1; }
        }
    }
    println!("ora691 vs N15-mos(ora690): {:.6}", eq as f64/(240.0*160.0));

    // peq of our f690 vs ora690
    // re-run to 690
    let mut h2 = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h2, &rom);
    run_to(&mut h2, 690);
    let fb690 = gba_emu::gba_framebuffer(&h2).to_vec();
    println!("our f690 peq={:.6} MOS={:04X}", peq(&fb690, &ora690), h2.0.bus.ppu.mosaic);

    // At residual positions of f691: is ora691 equal to our f690 pixel?
    let mut m=0;
    for y in 0..160 {
        for x in 0..240 {
            let ox=x/n*n; let oy=y/n*n;
            if ora[y*240+x] != ora[oy*240+ox] {
                if rgb(fb690[y*240+x])==ora[y*240+x] { m+=1; }
            }
        }
    }
    println!("residual == our f690 pixel: {}/{}", m, tot);

    // residual == our f690 N15 origin?
    let mut m=0;
    for y in 0..160 {
        for x in 0..240 {
            let ox=x/n*n; let oy=y/n*n;
            if ora[y*240+x] != ora[oy*240+ox] {
                if rgb(fb690[oy*240+ox])==ora[y*240+x] { m+=1; }
            }
        }
    }
    println!("residual == our f690 N15-origin: {}/{}", m, tot);

    // Dump a 15x15 block of ora691, ora690, our fb691, our fullres
    println!("\nBlock (15,45) 15x8 colors (ora691 R values):");
    for dy in 0..8 {
        for dx in 0..15 {
            print!("{:3},", ora[(45+dy)*240+15+dx].0);
        }
        println!();
    }
    println!("ora690:");
    for dy in 0..8 {
        for dx in 0..15 {
            print!("{:3},", ora690[(45+dy)*240+15+dx].0);
        }
        println!();
    }
}
