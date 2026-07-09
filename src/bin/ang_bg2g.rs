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
    // BG2 only, no mosaic, no blend
    h.0.bus.ppu.dispcnt = 0x0400;
    h.0.bus.ppu.bgcnt[2] &= !0x40;
    h.0.bus.ppu.bldcnt = 0;
    for line in 0..160u16 { h.0.bus.ppu.render_scanline(line,&vram,&pal,&oam); }
    let fb=gba_emu::gba_framebuffer(&h);
    let mut gold=0; let mut nz=0;
    let mut colors=std::collections::BTreeMap::new();
    for y in 0..160 {
        for x in 0..240 {
            let p=fb[y*240+x]&0xFFFFFF;
            if p!=0 {
                nz+=1;
                *colors.entry(p).or_insert(0)+=1;
                let r=p&0xFF; let g=(p>>8)&0xFF; let b=(p>>16)&0xFF;
                if r>150 && g>100 && b<150 { gold+=1; }
            }
        }
    }
    println!("BG2 no-mos nz={} gold={} unique={}", nz, gold, colors.len());
    for (c,n) in colors.iter().take(15) {
        println!("  {:06X}: {}", c, n);
    }
}
