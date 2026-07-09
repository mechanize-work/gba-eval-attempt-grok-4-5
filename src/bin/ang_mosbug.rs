/// Brute-force buggy mosaic formulas on fullres vs ora f691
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
fn peq_img(a: &[(u8,u8,u8)], b: &[(u8,u8,u8)]) -> f64 {
    let mut eq=0; for i in 0..a.len() { if a[i]==b[i] {eq+=1;} } eq as f64/a.len() as f64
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
    // fullres
    h.0.bus.ppu.bgcnt[2]&=!0x40; h.0.bus.ppu.bgcnt[3]&=!0x40;
    rerender(&mut h);
    let full: Vec<_> = (0..240*160).map(|i| rgb(gba_emu::gba_framebuffer(&h)[i])).collect();
    // also BG3 only fullres
    let dc=h.0.bus.ppu.dispcnt;
    h.0.bus.ppu.dispcnt = (dc & !0x1F00) | 0x800;
    h.0.bus.ppu.bldcnt = 0;
    rerender(&mut h);
    let b3: Vec<_> = (0..240*160).map(|i| rgb(gba_emu::gba_framebuffer(&h)[i])).collect();
    h.0.bus.ppu.dispcnt = (dc & !0x1F00) | 0x400;
    rerender(&mut h);
    let b2: Vec<_> = (0..240*160).map(|i| rgb(gba_emu::gba_framebuffer(&h)[i])).collect();

    let n=15i32;
    let mut best = 0.0f64;
    let mut best_desc = String::new();

    // Apply formula F to fullres / b3 / composite variants
    let sources = [("full",&full), ("b3",&b3), ("b2",&b2), ("ora",&ora)];

    // Formula variants: map (x,y) -> sample (sx,sy)
    type Q = Box<dyn Fn(i32,i32)->(i32,i32)>;
    let mut formulas: Vec<(&str, Q)> = vec![];
    
    // standard
    formulas.push(("std", Box::new(move |x,y| (x/n*n, y/n*n))));
    // bitwise
    formulas.push(("bitmask", Box::new(move |x,y| (x & !(n-1), y & !(n-1)))));
    // x% style same as std
    formulas.push(("mod", Box::new(move |x,y| (x - x.rem_euclid(n), y - y.rem_euclid(n)))));
    // sample center
    formulas.push(("center", Box::new(move |x,y| ((x/n*n + n/2).min(239), (y/n*n + n/2).min(159)))));
    // nibble as size without +1 → size 14 for EE
    let n14=14i32;
    formulas.push(("n14", Box::new(move |x,y| (x/n14*n14, y/n14*n14))));
    // size 16
    let n16=16i32;
    formulas.push(("n16", Box::new(move |x,y| (x/n16*n16, y/n16*n16))));
    // H only
    formulas.push(("Honly", Box::new(move |x,y| (x/n*n, y))));
    // V only  
    formulas.push(("Vonly", Box::new(move |x,y| (x, y/n*n))));
    // sticky-from-left: for each y, scan x and hold; at block start take sample (same as std for opaque)
    
    // Floor with offset series
    for ph in 0..15 {
        let p=ph;
        let name = format!("phx{}", p);
        // leak name
        let _ = name;
    }

    for (sname, src) in &sources {
        for (fname, f) in &formulas {
            let mut img = vec![(0u8,0u8,0u8); 240*160];
            for y in 0..160i32 {
                for x in 0..240i32 {
                    let (mut sx, mut sy) = f(x,y);
                    sx = sx.clamp(0,239);
                    sy = sy.clamp(0,159);
                    img[(y*240+x) as usize] = src[(sy*240+sx) as usize];
                }
            }
            let p = peq_img(&img, &ora);
            if p > best {
                best = p;
                best_desc = format!("{sname}/{fname}");
            }
            if p > 0.92 {
                println!("{sname}/{fname}: {:.6}", p);
            }
        }
    }
    println!("best so far: {best_desc} {best:.6}");

    // Layered: BG3 mosaiced + BG2 mosaiced with blend EVA=0 → BD when BG2 opaque
    // Simulate: for each pixel, if b2_mos opaque (non-black?), output black; else b3_mos
    // Actually with EVA=0 EVB=15 and BD 2nd: when BG2 is top opaque, result≈BD black.
    // When BG2 transparent, BG3 shows (if BG3 not 2nd target, no blend - just top which is BG3).
    let mut img = vec![(0u8,0u8,0u8); 240*160];
    for y in 0..160i32 {
        for x in 0..240i32 {
            let sx = x/n*n; let sy = y/n*n;
            let c2 = b2[(sy*240+sx) as usize];
            let c3 = b3[(sy*240+sx) as usize];
            // if BG2 has color at origin, output black (blend to BD); else BG3
            img[(y*240+x) as usize] = if c2 != (0,0,0) { (0,0,0) } else { c3 };
        }
    }
    println!("b2mos punch black over b3mos: {:.6}", peq_img(&img, &ora));

    // Same but BG3 NOT mosaiced
    let mut img = vec![(0u8,0u8,0u8); 240*160];
    for y in 0..160i32 {
        for x in 0..240i32 {
            let sx = x/n*n; let sy = y/n*n;
            let c2 = b2[(sy*240+sx) as usize];
            let c3 = b3[(y*240+x) as usize]; // fullres BG3
            img[(y*240+x) as usize] = if c2 != (0,0,0) { (0,0,0) } else { c3 };
        }
    }
    println!("b2mos punch over b3 fullres: {:.6}", peq_img(&img, &ora));

    // BG2 fullres punch over BG3 mos
    let mut img = vec![(0u8,0u8,0u8); 240*160];
    for y in 0..160i32 {
        for x in 0..240i32 {
            let sx = x/n*n; let sy = y/n*n;
            let c2 = b2[(y*240+x) as usize];
            let c3 = b3[(sy*240+sx) as usize];
            img[(y*240+x) as usize] = if c2 != (0,0,0) { (0,0,0) } else { c3 };
        }
    }
    println!("b2 fullres punch over b3mos: {:.6}", peq_img(&img, &ora));

    // BOTH fullres punch
    let mut img = vec![(0u8,0u8,0u8); 240*160];
    for y in 0..160i32 {
        for x in 0..240i32 {
            let c2 = b2[(y*240+x) as usize];
            let c3 = b3[(y*240+x) as usize];
            img[(y*240+x) as usize] = if c2 != (0,0,0) { (0,0,0) } else { c3 };
        }
    }
    println!("b2 fullres punch over b3 fullres: {:.6}", peq_img(&img, &ora));

    // Compare: does ora residual match b3 fullres when our mos is black?
    let mut hit=0; let mut tot=0;
    for y in 0..160 {
        for x in 0..240 {
            let ox=x/15*15; let oy=y/15*15;
            if ora[y*240+x] != ora[oy*240+ox] {
                tot+=1;
                if b3[y*240+x]==ora[y*240+x] { hit+=1; }
            }
        }
    }
    println!("residual == b3 fullres pos: {}/{}", hit, tot);

    // residual == b3 at (ox+1,oy)?
    let mut hit=0;
    for y in 0..160 {
        for x in 0..240 {
            let ox=x/15*15; let oy=y/15*15;
            if ora[y*240+x] != ora[oy*240+ox] {
                let sx=(ox+1).min(239);
                if b3[oy*240+sx]==ora[y*240+x] { hit+=1; }
            }
        }
    }
    println!("residual == b3(ox+1,oy): {}/{}", hit, tot);

    // Search: for each residual, find nearest b3 pixel with matching color
    let mut dists = vec![];
    for y in 0..160i32 {
        for x in 0..240i32 {
            let ox=x/n*n; let oy=y/n*n;
            if ora[(y*240+x) as usize] != ora[(oy*240+ox) as usize] {
                let target = ora[(y*240+x) as usize];
                let mut best=9999;
                // search in radius 20
                for dy in -20..=20 {
                    for dx in -20..=20 {
                        let nx=x+dx; let ny=y+dy;
                        if nx>=0 && nx<240 && ny>=0 && ny<160 {
                            if b3[(ny*240+nx) as usize]==target {
                                let d=dx.abs()+dy.abs();
                                if d<best { best=d; }
                            }
                        }
                    }
                }
                if best<9999 { dists.push(best); }
            }
        }
    }
    dists.sort();
    println!("residual nearest b3 match: count={} median={} p90={} max={}",
        dists.len(),
        dists.get(dists.len()/2).unwrap_or(&-1),
        dists.get(dists.len()*9/10).unwrap_or(&-1),
        dists.last().unwrap_or(&-1));

    // Same for full composite fullres
    let mut dists = vec![];
    for y in 0..160i32 {
        for x in 0..240i32 {
            let ox=x/n*n; let oy=y/n*n;
            if ora[(y*240+x) as usize] != ora[(oy*240+ox) as usize] {
                let target = ora[(y*240+x) as usize];
                let mut best=9999;
                for dy in -30..=30 {
                    for dx in -30..=30 {
                        let nx=x+dx; let ny=y+dy;
                        if nx>=0 && nx<240 && ny>=0 && ny<160 {
                            if full[(ny*240+nx) as usize]==target {
                                let d=dx.abs()+dy.abs();
                                if d<best { best=d; }
                            }
                        }
                    }
                }
                if best<9999 { dists.push(best); }
            }
        }
    }
    dists.sort();
    println!("residual nearest full match: count={}/{} median={} p90={}",
        dists.len(), tot,
        dists.get(dists.len()/2).unwrap_or(&-1),
        dists.get(dists.len()*9/10).unwrap_or(&-1));
}
