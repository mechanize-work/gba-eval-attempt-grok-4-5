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
    // enable MOS write trace
    h.0.bus.trace_io_bld = true;
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0;
    for f in 0..=695u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        // clear event log if any
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 685 && f <= 695 {
            let p=&h.0.bus.ppu;
            println!("f{} end MOS={:04X} bgcnt2={:04X} bgcnt3={:04X}", f, p.mosaic, p.bgcnt[2], p.bgcnt[3]);
        }
    }
    // re-run without trace to 691 for peq with post-process experiments
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut ei=0;
    for f in 0..=691u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    let ora = parse_ppm(&std::fs::read(".framedumps/ang_postA/frame_00691.ppm").unwrap());
    println!("baseline {:.6}", peq(gba_emu::gba_framebuffer(&h), &ora));

    // Post-process experiment on fullres: for each mos block, if origin is black,
    // use majority color or first non-black in block
    h.0.bus.ppu.bgcnt[2]&=!0x40; h.0.bus.ppu.bgcnt[3]&=!0x40;
    rerender(&mut h);
    let full: Vec<_> = (0..240*160).map(|i| rgb(gba_emu::gba_framebuffer(&h)[i])).collect();
    
    // restore mos render
    h.0.bus.ppu.bgcnt[2]|=0x40; h.0.bus.ppu.bgcnt[3]|=0x40;
    rerender(&mut h);
    let mos: Vec<_> = (0..240*160).map(|i| rgb(gba_emu::gba_framebuffer(&h)[i])).collect();

    let n=15usize;
    // Experiment A: standard mos of fullres
    let mut eq=0;
    for y in 0..160 {
        for x in 0..240 {
            let c = full[(y/n*n)*240+(x/n*n)];
            if c==ora[y*240+x] {eq+=1;}
        }
    }
    println!("fullres TL-mos: {:.6}", eq as f64/(240.*160.));

    // Experiment B: for each pixel, use fullres at origin; if that is black, use fullres at pixel
    let mut eq=0;
    for y in 0..160 {
        for x in 0..240 {
            let o = full[(y/n*n)*240+(x/n*n)];
            let c = if o==(0,0,0) { full[y*240+x] } else { o };
            if c==ora[y*240+x] {eq+=1;}
        }
    }
    println!("mos-skip-trans-origin: {:.6}", eq as f64/(240.*160.));

    // Experiment C: first non-black in block (row-major) for whole block
    let mut blockcol = vec![(0u8,0u8,0u8); ((160+n-1)/n)*((240+n-1)/n)];
    let bw=(240+n-1)/n;
    for by in 0..((160+n-1)/n) {
        for bx in 0..bw {
            let mut col=(0,0,0);
            's: for dy in 0..n {
                for dx in 0..n {
                    let x=bx*n+dx; let y=by*n+dy;
                    if x<240 && y<160 {
                        let c=full[y*240+x];
                        if c!=(0,0,0) { col=c; break 's; }
                    }
                }
            }
            blockcol[by*bw+bx]=col;
        }
    }
    let mut eq=0;
    for y in 0..160 {
        for x in 0..240 {
            if blockcol[(y/n)*bw+(x/n)]==ora[y*240+x] {eq+=1;}
        }
    }
    println!("first-nonblack-in-block: {:.6}", eq as f64/(240.*160.));

    // Experiment D: compare ora to itself - which pixels differ from pure mos - 
    // are they equal to FULLRES of a neighboring block's content?
    // For residual, check if ora[y,x] equals ora at (x+dx) for small dx when that is a mos origin
    let mut hit=0; let mut tot=0;
    for y in 0..160 {
        for x in 0..240 {
            let ox=x/n*n; let oy=y/n*n;
            if ora[y*240+x]!=ora[oy*240+ox] {
                tot+=1;
                // check next block origin to the right
                let nx=ox+n;
                if nx<240 && ora[y*240+x]==ora[oy*240+nx] { hit+=1; }
            }
        }
    }
    println!("residual==right-block-origin: {}/{}", hit, tot);

    let mut hit=0;
    for y in 0..160 {
        for x in 0..240 {
            let ox=x/n*n; let oy=y/n*n;
            if ora[y*240+x]!=ora[oy*240+ox] {
                // sample at (ox+1, oy) - one past origin
                if ox+1<240 && ora[y*240+x]==ora[oy*240+ox+1] { hit+=1; }
            }
        }
    }
    println!("residual==ora(ox+1,oy): {}/{}", hit, tot);

    // Experiment E: mosaic sample at (ox+1, oy) instead of (ox,oy) when available
    let mut eq=0;
    for y in 0..160 {
        for x in 0..240 {
            let ox=x/n*n; let oy=y/n*n;
            let sx = if ox+1<240 { ox+1 } else { ox };
            if ora[oy*240+sx]==ora[y*240+x] {eq+=1;} // self consistency of this rule on ora
        }
    }
    println!("ora self with sample ox+1: {:.6}", eq as f64/(240.*160.));

    // On our fullres with sample (ox+1,oy) or first non-zero along top row of block
    let mut eq=0;
    for y in 0..160 {
        for x in 0..240 {
            let ox=x/n*n; let oy=y/n*n;
            // find first non-black on top row of block
            let mut c=full[oy*240+ox];
            for dx in 0..n {
                if ox+dx<240 {
                    let p=full[oy*240+ox+dx];
                    if p!=(0,0,0) { c=p; break; }
                }
            }
            if c==ora[y*240+x] {eq+=1;}
        }
    }
    println!("fullres first-nonblack-on-toprow-mos: {:.6}", eq as f64/(240.*160.));

    // Dump: for residual (16,45), show ora colors of all origins nearby
    println!("ora around (15,45):");
    for y in 40..50 {
        for x in 10..35 {
            let m = if x==15 && y==45 { '*' } else if x%15==0 && y%15==0 { 'O' } else { ' ' };
            print!("{:3}{}", ora[y*240+x].0, m);
        }
        println!();
    }
}
