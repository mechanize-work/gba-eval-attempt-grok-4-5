fn rgba(fb: &[u32], i: usize) -> (u8,u8,u8) {
    ((fb[i]&0xFF) as u8, ((fb[i]>>8)&0xFF) as u8, ((fb[i]>>16)&0xFF) as u8)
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
    let vram = h.0.bus.vram.clone();
    let pal = h.0.bus.palette.clone();
    let oam = h.0.bus.oam.clone();
    let r = std::fs::read(".framedumps/ang_rechk2/frame_00691.rgba").unwrap();
    let normal: Vec<u32> = h.0.bus.ppu.framebuffer[..240*160].to_vec();

    // fullres: clear mosaic bits
    let bgcnt = h.0.bus.ppu.bgcnt;
    for i in 0..4 { h.0.bus.ppu.bgcnt[i] &= !0x40; }
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
    }
    let full: Vec<u32> = h.0.bus.ppu.framebuffer[..240*160].to_vec();
    h.0.bus.ppu.bgcnt = bgcnt;

    // palette as RGB
    let mut pal_rgb = std::collections::HashSet::new();
    for i in 0..256 {
        let c = pal[i*2] as u16 | ((pal[i*2+1] as u16)<<8);
        let r5=(c&0x1F) as u8; let g5=((c>>5)&0x1F) as u8; let b5=((c>>10)&0x1F) as u8;
        // bgr555_to_abgr expansion - check ppu
        let rr = (r5<<3)|(r5>>2);
        let gg = (g5<<3)|(g5>>2);
        let bb = (b5<<3)|(b5>>2);
        pal_rgb.insert((rr,gg,bb));
    }

    let mut res_hit_full=0; let mut res_hit_pal=0; let mut res_tot=0;
    let mut missing = std::collections::HashMap::new();
    let mut samples = Vec::new();
    for y in 0..160 {
        for x in 0..240 {
            let i=y*240+x;
            let x0=x/15*15; let y0=y/15*15;
            let o=(r[i*4], r[i*4+1], r[i*4+2]);
            let oo=(r[(y0*240+x0)*4], r[(y0*240+x0)*4+1], r[(y0*240+x0)*4+2]);
            if o != oo {
                res_tot += 1;
                let f = rgba(&full, i);
                let n = rgba(&normal, i);
                if f == o { res_hit_full += 1; }
                if pal_rgb.contains(&o) { res_hit_pal += 1; }
                else { *missing.entry(o).or_insert(0) += 1; }
                if samples.len() < 15 {
                    samples.push((x,y,o,n,f,oo));
                }
            }
        }
    }
    println!("residual pixels: {}", res_tot);
    println!("  match fullres (no mos): {} ({:.1}%)", res_hit_full, 100.0*res_hit_full as f64/res_tot as f64);
    println!("  oracle color in palette: {} ({:.1}%)", res_hit_pal, 100.0*res_hit_pal as f64/res_tot as f64);
    println!("  missing from palette top: {:?}", {
        let mut v: Vec<_>=missing.into_iter().collect();
        v.sort_by_key(|(_,c)| -*c);
        v.into_iter().take(8).collect::<Vec<_>>()
    });
    println!("samples (x,y, ora, normal, full, ora_origin):");
    for s in samples { println!("  {:?}", s); }

    // Also: for residual, does fullres at that pixel match ora if we use BG2 only fullres or BG3 only?
    // Check if residual is blend of two fullres layers
}
