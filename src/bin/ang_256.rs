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
    let vram=h.0.bus.vram.clone();
    let pal=h.0.bus.palette.clone();
    let oam=h.0.bus.oam.clone();
    
    // force 256 color on bg3
    h.0.bus.ppu.bgcnt[3] |= 0x80;
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line,&vram,&pal,&oam);
    }
    println!("BG3 256col peq={:.6}", peq(gba_emu::gba_framebuffer(&h),&ref_fb));

    // force 256 on bg2 too
    h.0.bus.ppu.bgcnt[2] |= 0x80;
    h.0.bus.ppu.bgcnt[3] |= 0x80;
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line,&vram,&pal,&oam);
    }
    println!("BG2+3 256col peq={:.6}", peq(gba_emu::gba_framebuffer(&h),&ref_fb));

    // nibble swap experiment - can't without code change
}
