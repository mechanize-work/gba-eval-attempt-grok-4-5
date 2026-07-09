fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    for f in 0..692u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    let vram=h.0.bus.vram.clone();
    let pal=h.0.bus.palette.clone();
    let oam=h.0.bus.oam.clone();
    // disable mosaic bits
    h.0.bus.ppu.bgcnt[2] &= !0x40;
    h.0.bus.ppu.bgcnt[3] &= !0x40;
    h.0.bus.ppu.bldcnt = 0;
    
    // BG3 only
    h.0.bus.ppu.dispcnt = 0x0800;
    for line in 0..160u16 { h.0.bus.ppu.render_scanline(line,&vram,&pal,&oam); }
    let fb=gba_emu::gba_framebuffer(&h);
    print!("BG3 no-mos y45: ");
    for x in 14..32 {
        print!("{:06X} ", fb[45*240+x]&0xFFFFFF);
    }
    println!();
    
    // BG2 only  
    h.0.bus.ppu.dispcnt = 0x0400;
    for line in 0..160u16 { h.0.bus.ppu.render_scanline(line,&vram,&pal,&oam); }
    let fb=gba_emu::gba_framebuffer(&h);
    print!("BG2 no-mos y45: ");
    for x in 14..32 {
        print!("{:06X} ", fb[45*240+x]&0xFFFFFF);
    }
    println!();

    // Both with blend as configured
    h.0.bus.ppu.dispcnt = 0x0D00;
    h.0.bus.ppu.bldcnt = 0x2044;
    h.0.bus.ppu.bldalpha = 0x0F00;
    for line in 0..160u16 { h.0.bus.ppu.render_scanline(line,&vram,&pal,&oam); }
    let fb=gba_emu::gba_framebuffer(&h);
    print!("both blend y45: ");
    for x in 14..32 {
        print!("{:06X} ", fb[45*240+x]&0xFFFFFF);
    }
    println!();
    
    // both no blend
    h.0.bus.ppu.bldcnt = 0;
    for line in 0..160u16 { h.0.bus.ppu.render_scanline(line,&vram,&pal,&oam); }
    let fb=gba_emu::gba_framebuffer(&h);
    print!("both nobld y45: ");
    for x in 14..32 {
        print!("{:06X} ", fb[45*240+x]&0xFFFFFF);
    }
    println!();
}
