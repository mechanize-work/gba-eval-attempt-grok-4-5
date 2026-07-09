fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    let mut vram691 = Vec::new();
    let mut vram734 = Vec::new();
    let mut vram735 = Vec::new();
    for f in 0..736u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f == 691 { vram691 = h.0.bus.vram.clone(); }
        if f == 734 { vram734 = h.0.bus.vram.clone(); }
        if f == 735 { vram735 = h.0.bus.vram.clone(); }
    }
    println!("691==734 {}", vram691==vram734);
    println!("734==735 {}", vram734==vram735);
    let mut diffs=0u32;
    for i in 0..vram691.len() {
        if vram691[i]!=vram735[i] { diffs+=1; }
    }
    println!("691 vs 735 byte diffs {}", diffs);
    
    // Compare peq of rendering vram691 with MOS=0 vs oracle f735
    // and vs oracle f691
    let ref691 = std::fs::read(".framedumps/ang_rechk_s/frame_00691.rgba").unwrap();
    let ref735 = std::fs::read(".framedumps/ang_post_s/frame_00735.rgba").unwrap();
    let pal = h.0.bus.palette.clone();
    let oam = h.0.bus.oam.clone();
    
    // Use PPU state from f735 but VRAM from f691
    h.0.bus.ppu.mosaic = 0;
    h.0.bus.ppu.dispcnt = 0x0D00; // f691 style
    // restore bgcnt from typical
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram691, &pal, &oam);
    }
    let fb = gba_emu::gba_framebuffer(&h);
    let peq = |fb: &[u32], r: &[u8]| {
        let mut eq=0usize;
        for i in 0..fb.len() {
            let e=fb[i];
            let rr=r[i*4] as u32|((r[i*4+1] as u32)<<8)|((r[i*4+2] as u32)<<16)|((r[i*4+3] as u32)<<24);
            if e==rr {eq+=1;}
        }
        eq as f64 / fb.len() as f64
    };
    println!("vram691 MOS0 vs ref691 peq={:.6}", peq(fb, &ref691));
    println!("vram691 MOS0 vs ref735 peq={:.6}", peq(fb, &ref735));
    
    h.0.bus.ppu.mosaic = 0xEE;
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram691, &pal, &oam);
    }
    let fb = gba_emu::gba_framebuffer(&h);
    println!("vram691 MOS_EE vs ref691 peq={:.6}", peq(fb, &ref691));
    
    // vram735 MOS0
    h.0.bus.ppu.mosaic = 0;
    // need f735 dispcnt etc - still 0D00 at f735?
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram735, &pal, &oam);
    }
    let fb = gba_emu::gba_framebuffer(&h);
    println!("vram735 MOS0 vs ref735 peq={:.6}", peq(fb, &ref735));
}
