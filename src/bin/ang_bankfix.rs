fn peq(fb:&[u32], r:&[u8])->f64 {
    let n=fb.len(); let mut eq=0usize;
    for i in 0..n {
        let e=fb[i];
        let rr=r[i*4] as u32|((r[i*4+1] as u32)<<8)|((r[i*4+2] as u32)<<16)|((r[i*4+3] as u32)<<24);
        if e==rr {eq+=1;}
    }
    eq as f64/n as f64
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
    for f in 0..692u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    let ref_fb = std::fs::read(".framedumps/ang_rechk_s/frame_00691.rgba").unwrap();
    let pal=h.0.bus.palette.clone();
    let oam=h.0.bus.oam.clone();
    let mut vram=h.0.bus.vram.clone();
    
    // For BG3 map: if pal bank is 1 and we'd get color 0 from high indices, try bank 0
    // Simpler: XOR pal bank 1 entries to bank 0 only when tile id >= 400
    let mut v2=vram.clone();
    let mut nchg=0;
    for i in 0..32*32 {
        let o=0xE000+i*2;
        let e=v2[o] as u16|((v2[o+1] as u16)<<8);
        let tid=e&0x3FF;
        let pb=(e>>12)&0xF;
        if pb==1 && tid>=0x100 {
            let e2=(e&0x0FFF); // bank 0
            v2[o]=e2 as u8; v2[o+1]=(e2>>8) as u8;
            nchg+=1;
        }
    }
    println!("changed {} map entries", nchg);
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line,&v2,&pal,&oam);
    }
    println!("high-tid bank1->0 peq={:.6}", peq(gba_emu::gba_framebuffer(&h),&ref_fb));

    // try bank 1 -> bank 0 for ALL
    let mut v3=vram.clone();
    for i in 0..32*32 {
        let o=0xE000+i*2;
        let e=v3[o] as u16|((v3[o+1] as u16)<<8);
        if (e>>12)&0xF==1 {
            let e2=e&0x0FFF;
            v3[o]=e2 as u8; v3[o+1]=(e2>>8) as u8;
        }
    }
    // Also need H mosaic OFF to show detail - set mos H=0
    let saved=h.0.bus.ppu.mosaic;
    h.0.bus.ppu.mosaic = 0x00E0; // V=15 H=1
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line,&v3,&pal,&oam);
    }
    println!("all bank1->0 + V-only mos peq={:.6}", peq(gba_emu::gba_framebuffer(&h),&ref_fb));
    
    h.0.bus.ppu.mosaic = 0x00EE;
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line,&v3,&pal,&oam);
    }
    println!("all bank1->0 + full mos peq={:.6}", peq(gba_emu::gba_framebuffer(&h),&ref_fb));

    // bank1->0 with original mos, compare unique colors
    let fb=gba_emu::gba_framebuffer(&h);
    let mut u=std::collections::HashSet::new();
    for &p in fb { u.insert(p&0xFFFFFF); }
    println!("uniq colors {}", u.len());
}
