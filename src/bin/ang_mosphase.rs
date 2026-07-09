/// Brute-force mosaic origin phase and alternate formulas at f691.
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
fn peq(fb: &[(u8,u8,u8)], ora: &[(u8,u8,u8)]) -> f64 {
    let mut eq=0; for i in 0..fb.len() { if fb[i]==ora[i] { eq+=1; } }
    eq as f64 / fb.len() as f64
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
    // fullres
    h.0.bus.ppu.bgcnt[2] &= !0x40;
    h.0.bus.ppu.bgcnt[3] &= !0x40;
    rerender(&mut h);
    let full: Vec<(u8,u8,u8)> = (0..240*160).map(|i| rgb(gba_emu::gba_framebuffer(&h)[i])).collect();
    h.0.bus.ppu.bgcnt[2] |= 0x40;
    h.0.bus.ppu.bgcnt[3] |= 0x40;

    let n = 15i32;
    // Phase: sample at ((x+phx)/n*n - phx) etc.
    let mut best = 0.0f64;
    let mut bestp = (0i32,0i32);
    for phx in 0..n {
        for phy in 0..n {
            let mut eq=0;
            for y in 0..160i32 {
                for x in 0..240i32 {
                    let sx = ((x + phx) / n * n - phx).clamp(0, 239);
                    let sy = ((y + phy) / n * n - phy).clamp(0, 159);
                    if full[(sy*240+sx) as usize] == ora[(y*240+x) as usize] { eq+=1; }
                }
            }
            let p = eq as f64 / (240.0*160.0);
            if p > best { best = p; bestp = (phx, phy); }
            if p > 0.95 || (phx==0 && phy==0) {
                println!("phase ({},{}) peq={:.6}", phx, phy, p);
            }
        }
    }
    println!("best phase {:?} peq={:.6}", bestp, best);

    // Try: mosaic sample from RIGHT/BOTTOM of cell
    for (label, fx, fy) in [
        ("TL", 0i32, 0i32),
        ("TR", n-1, 0),
        ("BL", 0, n-1),
        ("BR", n-1, n-1),
        ("center", n/2, n/2),
    ] {
        let mut eq=0;
        for y in 0..160i32 {
            for x in 0..240i32 {
                let sx = (x / n * n + fx).min(239);
                let sy = (y / n * n + fy).min(159);
                if full[(sy*240+sx) as usize] == ora[(y*240+x) as usize] { eq+=1; }
            }
        }
        println!("corner {} peq={:.6}", label, eq as f64/(240.0*160.0));
    }

    // Compare ora self-mosaic with various phases
    for phx in 0..3 {
        for phy in 0..3 {
            let mut eq=0;
            for y in 0..160i32 {
                for x in 0..240i32 {
                    let sx = ((x + phx) / n * n - phx).clamp(0,239);
                    let sy = ((y + phy) / n * n - phy).clamp(0,159);
                    if ora[(sy*240+sx) as usize] == ora[(y*240+x) as usize] { eq+=1; }
                }
            }
            let p = eq as f64/(240.0*160.0);
            if p > 0.93 || (phx+phy==0) {
                println!("ora self-mos phase ({},{}) = {:.6}", phx, phy, p);
            }
        }
    }

    // Is residual only where fullres has content that differs from origin?
    // Also: try if ora equals mosaic of SOME unknown image - recover by using ora at origins
    // and check consistency
    let mut origin_mos: Vec<(u8,u8,u8)> = vec![(0,0,0); 240*160];
    for y in 0..160i32 {
        for x in 0..240i32 {
            let sx = x / n * n;
            let sy = y / n * n;
            origin_mos[(y*240+x) as usize] = ora[(sy*240+sx) as usize];
        }
    }
    println!("ora vs its TL-origin-mos: peq={:.6}", peq(&origin_mos, &ora));
    // our fullres mosaiced
    let mut our_mos = vec![(0u8,0u8,0u8); 240*160];
    for y in 0..160i32 {
        for x in 0..240i32 {
            let sx = x / n * n;
            let sy = y / n * n;
            our_mos[(y*240+x) as usize] = full[(sy*240+sx) as usize];
        }
    }
    println!("our fullres-mos vs ora: peq={:.6}", peq(&our_mos, &ora));
    // at mosaic origins only
    let mut oeq=0; let mut on=0;
    for y in (0..160).step_by(n as usize) {
        for x in (0..240).step_by(n as usize) {
            on+=1;
            if full[y*240+x]==ora[y*240+x] { oeq+=1; }
        }
    }
    println!("origin-only fullres vs ora: {}/{} ({:.6})", oeq, on, oeq as f64/on as f64);

    // How many ora residual colors appear ANYWHERE in our fullres?
    let mut anywhere=0; let mut tot=0;
    use std::collections::HashSet;
    let fullset: HashSet<_> = full.iter().cloned().collect();
    for y in 0..160 {
        for x in 0..240 {
            if our_mos[y*240+x] != ora[y*240+x] {
                tot+=1;
                if fullset.contains(&ora[y*240+x]) { anywhere+=1; }
            }
        }
    }
    println!("residual ora colors present somewhere in fullres: {}/{}", anywhere, tot);
}
