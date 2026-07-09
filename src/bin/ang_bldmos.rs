fn peq_ppm(fb: &[u32], ppm: &[u8]) -> f64 {
    assert_eq!(&ppm[0..3], b"P6\n");
    let mut pos = 3usize;
    let mut tokens = 0u32;
    while tokens < 3 && pos < ppm.len() {
        while pos < ppm.len() && ppm[pos].is_ascii_whitespace() { pos += 1; }
        if pos < ppm.len() && ppm[pos] == b'#' {
            while pos < ppm.len() && ppm[pos] != b'\n' { pos += 1; }
            continue;
        }
        while pos < ppm.len() && !ppm[pos].is_ascii_whitespace() { pos += 1; }
        tokens += 1;
    }
    if pos < ppm.len() { pos += 1; }
    let data = &ppm[pos..];
    let n = 240 * 160;
    let mut eq = 0usize;
    for pi in 0..n {
        let (r, g, b) = (data[pi * 3], data[pi * 3 + 1], data[pi * 3 + 2]);
        let er = (fb[pi] & 0xFF) as u8;
        let eg = ((fb[pi] >> 8) & 0xFF) as u8;
        let eb = ((fb[pi] >> 16) & 0xFF) as u8;
        if r == er && g == eg && b == eb { eq += 1; }
    }
    eq as f64 / n as f64
}
fn residual_hit(fb: &[u32], ppm: &[u8]) -> (usize, usize) {
    // parse ppm same way
    assert_eq!(&ppm[0..3], b"P6\n");
    let mut pos = 3usize;
    let mut tokens = 0u32;
    while tokens < 3 && pos < ppm.len() {
        while pos < ppm.len() && ppm[pos].is_ascii_whitespace() { pos += 1; }
        if pos < ppm.len() && ppm[pos] == b'#' {
            while pos < ppm.len() && ppm[pos] != b'\n' { pos += 1; }
            continue;
        }
        while pos < ppm.len() && !ppm[pos].is_ascii_whitespace() { pos += 1; }
        tokens += 1;
    }
    if pos < ppm.len() { pos += 1; }
    let data = &ppm[pos..];
    let mut tot=0; let mut hit=0;
    for y in 0..160 {
        for x in 0..240 {
            let i=y*240+x;
            let j=(y/15*15)*240+(x/15*15);
            let o=(data[i*3],data[i*3+1],data[i*3+2]);
            let oo=(data[j*3],data[j*3+1],data[j*3+2]);
            if o!=oo {
                tot+=1;
                let e=((fb[i]&0xFF) as u8,((fb[i]>>8)&0xFF) as u8,((fb[i]>>16)&0xFF) as u8);
                if e==o { hit+=1; }
            }
        }
    }
    (hit,tot)
}
fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    for f in 0..=691u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    let ppm = std::fs::read(".framedumps/ang_fix691/frame_00691.ppm").unwrap();
    let vram=h.0.bus.vram.clone();
    let pal=h.0.bus.palette.clone();
    let oam=h.0.bus.oam.clone();
    let base_disc=h.0.bus.ppu.dispcnt;
    let base_bld=h.0.bus.ppu.bldcnt;
    let base_alpha=h.0.bus.ppu.bldalpha;
    let base_bg=h.0.bus.ppu.bgcnt;
    let base_mos=h.0.bus.ppu.mosaic;

    let trials: &[(&str, u16, u16, u16, [u16;4])] = &[
        ("baseline", base_disc, base_bld, base_alpha, base_bg),
        ("alpha F0", base_disc, base_bld, 0x000F, base_bg),
        ("alpha 88", base_disc, base_bld, 0x0808, base_bg),
        ("no blend", base_disc, 0, base_alpha, base_bg),
        ("darken", base_disc, 0x00C4, 0, base_bg), // mode3 darken BG2
        ("BG3 2nd", base_disc, 0x2444, base_alpha, base_bg), // BG2 1st, BG3 2nd
        ("both 1st", base_disc, 0x204C, base_alpha, base_bg),
        ("no BG2 mos", base_disc, base_bld, base_alpha, {let mut b=base_bg; b[2]&=!0x40; b}),
        ("no BG3 mos", base_disc, base_bld, base_alpha, {let mut b=base_bg; b[3]&=!0x40; b}),
        ("no mos bits", base_disc, base_bld, base_alpha, {let mut b=base_bg; for i in 0..4 {b[i]&=!0x40;} b}),
        ("+BG1", base_disc|0x200, base_bld, base_alpha, base_bg),
        ("OBJ on", base_disc|0x1000, base_bld, base_alpha, base_bg),
    ];
    for (name, disc, bld, alpha, bg) in trials {
        h.0.bus.ppu.dispcnt = *disc;
        h.0.bus.ppu.bldcnt = *bld;
        h.0.bus.ppu.bldalpha = *alpha;
        h.0.bus.ppu.bgcnt = *bg;
        h.0.bus.ppu.mosaic = base_mos;
        for line in 0..160u16 {
            h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
        }
        let fb = gba_emu::gba_framebuffer(&h);
        let (hit,tot) = residual_hit(fb, &ppm);
        println!("{:<14} peq={:.6} res_hit={}/{}", name, peq_ppm(fb, &ppm), hit, tot);
    }
}
