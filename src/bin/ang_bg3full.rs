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
    let vram=h.0.bus.vram.clone();
    let pal=h.0.bus.palette.clone();
    let oam=h.0.bus.oam.clone();
    // BG3 only, no mosaic
    h.0.bus.ppu.dispcnt = 0x0800;
    h.0.bus.ppu.bgcnt[3] &= !0x40;
    h.0.bus.ppu.bldcnt = 0;
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
    }
    let fb=&h.0.bus.ppu.framebuffer;
    let r=std::fs::read(".framedumps/ang_rechk2/frame_00691.rgba").unwrap();
    // Among pixels where oracle != mos15(oracle), how many match fullres BG3?
    let mut tot=0; let mut hit=0; let mut hit_mos=0;
    for y in 0..160 {
        for x in 0..240 {
            let i=y*240+x;
            let x0=x/15*15; let y0=y/15*15;
            let i0=y0*240+x0;
            let or=(r[i*4],r[i*4+1],r[i*4+2]);
            let oro=(r[i0*4],r[i0*4+1],r[i0*4+2]);
            if or != oro {
                tot+=1;
                let er=(fb[i]&0xFF) as u8;
                let eg=((fb[i]>>8)&0xFF) as u8;
                let eb=((fb[i]>>16)&0xFF) as u8;
                if (er,eg,eb)==or { hit+=1; }
                // mosaiced bg3 origin
                let er0=(fb[i0]&0xFF) as u8;
                let eg0=((fb[i0]>>8)&0xFF) as u8;
                let eb0=((fb[i0]>>16)&0xFF) as u8;
                if (er0,eg0,eb0)==or { hit_mos+=1; }
            }
        }
    }
    println!("oracle non-mosaic pixels: {}", tot);
    println!("  match fullres BG3: {} ({:.1}%)", hit, 100.0*hit as f64/tot as f64);
    println!("  match BG3 at block origin: {} ({:.1}%)", hit_mos, 100.0*hit_mos as f64/tot as f64);
}
