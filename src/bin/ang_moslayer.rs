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
fn peq(fb: &[u32], ora: &[(u8,u8,u8)]) -> f64 {
    let mut eq=0; for i in 0..240*160 {
        let e=((fb[i]&0xFF) as u8, ((fb[i]>>8)&0xFF) as u8, ((fb[i]>>16)&0xFF) as u8);
        if e==ora[i] { eq+=1; }
    }
    eq as f64/(240.0*160.0)
}
fn rerender(h: &mut gba_emu::EmuHandle) {
    for line in 0..160u16 {
        let vram = unsafe { std::slice::from_raw_parts(h.0.bus.vram.as_ptr(), h.0.bus.vram.len()) };
        let pal = unsafe { std::slice::from_raw_parts(h.0.bus.palette.as_ptr(), h.0.bus.palette.len()) };
        let oam = unsafe { std::slice::from_raw_parts(h.0.bus.oam.as_ptr(), h.0.bus.oam.len()) };
        h.0.bus.ppu.render_scanline(line, vram, pal, oam);
    }
}
fn rgb(p:u32)->(u8,u8,u8){((p&0xFF) as u8,((p>>8)&0xFF) as u8,((p>>16)&0xFF) as u8)}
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
    let base_dc = h.0.bus.ppu.dispcnt;
    let base_bc = h.0.bus.ppu.bldcnt;
    let base_mos = h.0.bus.ppu.mosaic;

    // Render each BG alone (no blend)
    h.0.bus.ppu.bldcnt = 0;
    for bg in 0..4 {
        h.0.bus.ppu.dispcnt = (base_dc & !0x1F00) | (1 << (8+bg));
        rerender(&mut h);
        let fb = gba_emu::gba_framebuffer(&h);
        // at residual points, does this layer match ora?
        let mut match_res=0; let mut n_res=0;
        let full = gba_emu::gba_framebuffer(&h).to_vec(); // need full composite residual
        let _ = full;
        // count non-transparent looking (non-bd)
        let mut nonzero=0;
        for i in 0..240*160 {
            let e=rgb(fb[i]);
            if e != (0,0,0) { nonzero+=1; }
            if e == ora[i] { /* */ }
        }
        // How many residual pixels of full composite equal this layer?
        println!("BG{} alone nonzero_px={} peq_vs_ora={:.4}", bg, nonzero, peq(fb, &ora));
    }

    // Full with various mosaic origin offsets
    h.0.bus.ppu.dispcnt = base_dc;
    h.0.bus.ppu.bldcnt = base_bc;
    // Try mosaic: (x+ox)/n*n - ox  (shifted phase)
    // Implement by hacking: for each ox,oy in 0..n, modify render... 
    // Easier: post-process approach won't work for layer mosaic.
    // Try changing mosaic size interpretation: size = nibble (not nibble+1)
    for add in [0u16, 1] {
        // if add==0: use raw nibble as size (0 means 0? or 16?)
        // We'll patch by setting MOS register to produce desired size with +1 formula
        // size k with +1 formula needs reg = k-1
        // size k with no+1 would need different code path - skip for now
        let _ = add;
    }

    // Try EVA/EVB variants
    for (eva, evb) in [(0u16,15),(15,0),(16,0),(0,16),(8,8),(0,0)] {
        h.0.bus.ppu.bldalpha = eva | (evb << 8);
        h.0.bus.ppu.bldcnt = base_bc;
        rerender(&mut h);
        let p = peq(gba_emu::gba_framebuffer(&h), &ora);
        if p > 0.92 { println!("EVA={} EVB={}: peq={:.6}", eva, evb, p); }
    }
    h.0.bus.ppu.bldalpha = 0x0F00;

    // Critical test: render WITHOUT mosaic, then for residual pixels check if ora color
    // appears in the fullres at any position in the mosaic block
    h.0.bus.ppu.bgcnt[2] &= !0x40;
    h.0.bus.ppu.bgcnt[3] &= !0x40;
    rerender(&mut h);
    let fullres: Vec<(u8,u8,u8)> = (0..240*160).map(|i| {
        let p = gba_emu::gba_framebuffer(&h)[i];
        rgb(p)
    }).collect();
    h.0.bus.ppu.bgcnt[2] |= 0x40;
    h.0.bus.ppu.bgcnt[3] |= 0x40;

    // restore normal and get residual
    rerender(&mut h);
    let fb = gba_emu::gba_framebuffer(&h);
    let n=15usize;
    let mut found_in_block=0;
    let mut found_at_pos=0;
    let mut total=0;
    let mut found_at_origin=0;
    let mut sample=0;
    for y in 0..160 {
        for x in 0..240 {
            let e=rgb(fb[y*240+x]);
            if e != ora[y*240+x] {
                total+=1;
                let ox=x/n*n; let oy=y/n*n;
                // is ora color in fullres anywhere in block?
                let mut ok=false;
                for by in oy..(oy+n).min(160) {
                    for bx in ox..(ox+n).min(240) {
                        if fullres[by*240+bx]==ora[y*240+x] { ok=true; }
                    }
                }
                if ok { found_in_block+=1; }
                if fullres[y*240+x]==ora[y*240+x] { found_at_pos+=1; }
                if fullres[oy*240+ox]==ora[y*240+x] { found_at_origin+=1; }
                if sample<8 {
                    println!("  res({},{}) ora={:?} fullres_here={:?} fullres_origin={:?} mos_emu={:?}",
                        x,y,ora[y*240+x], fullres[y*240+x], fullres[oy*240+ox], e);
                    sample+=1;
                }
            }
        }
    }
    println!("residual={}: ora_in_fullres_block={} ora_eq_fullres_pos={} ora_eq_fullres_origin={}",
        total, found_in_block, found_at_pos, found_at_origin);

    // What if mosaic samples fullres at (x,y) for tile but... 
    // Try: mosaic copies fullres[ox, y] (horizontal only) or fullres[x, oy] (vertical only)
    for (label, f) in [
        ("H-only", (true, false)),
        ("V-only", (false, true)),
        ("both", (true, true)),
        ("none", (false, false)),
    ] {
        let (mh, mv) = f;
        let mut eq=0;
        for y in 0..160 {
            for x in 0..240 {
                let sx = if mh { x/n*n } else { x };
                let sy = if mv { y/n*n } else { y };
                if fullres[sy*240+sx]==ora[y*240+x] { eq+=1; }
            }
        }
        println!("fullres-mos {} peq={:.6}", label, eq as f64/(240.0*160.0));
    }
}
