/// Search for horizontal/vertical shift of our fullres (V-mosaiced) vs ora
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
    // V-mosaic only of composite with current blend
    h.0.bus.ppu.bgcnt[2]&=!0x40; h.0.bus.ppu.bgcnt[3]&=!0x40;
    // Actually we need V mosaic - apply as post on fullres, and also try with mos V via register
    // Use post-process for flexibility
    h.0.bus.ppu.bgcnt[2]&=!0x40; h.0.bus.ppu.bgcnt[3]&=!0x40;
    rerender(&mut h);
    let full: Vec<_> = (0..240*160).map(|i| rgb(gba_emu::gba_framebuffer(&h)[i])).collect();
    
    // Also with mosaic bits but only by hacking sizes - set MOS H=0 V=14 (N=1,15)
    h.0.bus.ppu.bgcnt[2]|=0x40; h.0.bus.ppu.bgcnt[3]|=0x40;
    h.0.bus.ppu.mosaic = 0x00E0; // H=1 (nibble0), V=15 (nibble E)
    rerender(&mut h);
    let vmos: Vec<_> = (0..240*160).map(|i| rgb(gba_emu::gba_framebuffer(&h)[i])).collect();
    let mut eq=0; for i in 0..240*160 { if vmos[i]==ora[i] {eq+=1;} }
    println!("V-only mos (MOS=E0) peq={:.6}", eq as f64/(240.0*160.0));

    h.0.bus.ppu.mosaic = 0x000E; // H=15 V=1
    rerender(&mut h);
    let hmos: Vec<_> = (0..240*160).map(|i| rgb(gba_emu::gba_framebuffer(&h)[i])).collect();
    let mut eq=0; for i in 0..240*160 { if hmos[i]==ora[i] {eq+=1;} }
    println!("H-only mos (MOS=0E) peq={:.6}", eq as f64/(240.0*160.0));

    h.0.bus.ppu.mosaic = 0x00EE;
    rerender(&mut h);
    let mut eq=0; for i in 0..240*160 { if rgb(gba_emu::gba_framebuffer(&h)[i])==ora[i] {eq+=1;} }
    println!("both mos peq={:.6}", eq as f64/(240.0*160.0));

    // Shift search on V-mosaiced fullres (post)
    let n=15i32;
    let mut best=0.0; let mut bp=(0,0);
    for dy in -20..=20 {
        for dx in -40..=40 {
            let mut eq=0;
            for y in 0..160i32 {
                for x in 0..240i32 {
                    let sx = (x - dx).clamp(0,239);
                    let sy = (y - dy).clamp(0,159);
                    // V-mosaic then shift, or shift then V-mosaic?
                    // Compare ora (already V-mos) to our fullres shifted then V-mos
                    let my = sy / n * n;
                    let c = full[(my*240+sx) as usize];
                    if c == ora[(y*240+x) as usize] { eq+=1; }
                }
            }
            let p = eq as f64/(240.0*160.0);
            if p > best { best=p; bp=(dx,dy); }
            if p > 0.5 {
                println!("shift ({dx},{dy}) Vmos peq={p:.6}");
            }
        }
    }
    println!("best shift {:?} peq={best:.6}", bp);

    // Also try: our H+V mos shifted
    h.0.bus.ppu.mosaic = 0x00EE;
    rerender(&mut h);
    let both: Vec<_> = (0..240*160).map(|i| rgb(gba_emu::gba_framebuffer(&h)[i])).collect();
    let mut best=0.0; let mut bp=(0,0);
    for dy in -5..=5 {
        for dx in -20..=20 {
            let mut eq=0;
            for y in 0..160i32 {
                for x in 0..240i32 {
                    let sx=(x-dx).clamp(0,239);
                    let sy=(y-dy).clamp(0,159);
                    if both[(sy*240+sx) as usize]==ora[(y*240+x) as usize] { eq+=1; }
                }
            }
            let p=eq as f64/(240.0*160.0);
            if p>best { best=p; bp=(dx,dy); }
        }
    }
    println!("best both-mos shift {:?} peq={best:.6}", bp);

    // Print row y=45: ora R vs our fullres R vs our Vmos R vs our both R
    println!("\ny=45 comparison x=0..48:");
    print!("ora: "); for x in 0..48 { print!("{:3}", ora[45*240+x].0); } println!();
    print!("ful: "); for x in 0..48 { print!("{:3}", full[45*240+x].0); } println!();
    print!("vms: "); for x in 0..48 { print!("{:3}", vmos[45*240+x].0); } println!();
    print!("bth: "); for x in 0..48 { print!("{:3}", both[45*240+x].0); } println!();
}
