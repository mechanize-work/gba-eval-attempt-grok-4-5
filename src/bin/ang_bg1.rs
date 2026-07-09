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
    println!("BG1CNT={:04X} DISPCNT={:04X}", h.0.bus.ppu.bgcnt[1], h.0.bus.ppu.dispcnt);
    // enable BG1
    h.0.bus.ppu.dispcnt |= 1<<9;
    for line in 0..160u16 { h.0.bus.ppu.render_scanline(line,&vram,&pal,&oam); }
    let fb=gba_emu::gba_framebuffer(&h);
    println!("with BG1 peq={:.6}", peq(fb,&ref_fb));
    println!("(16,45)={:06X}", fb[45*240+16]&0xFFFFFF);
    // BG1 alone
    h.0.bus.ppu.dispcnt = 1<<9;
    h.0.bus.ppu.bldcnt = 0;
    for line in 0..160u16 { h.0.bus.ppu.render_scanline(line,&vram,&pal,&oam); }
    let fb=gba_emu::gba_framebuffer(&h);
    let nz=fb.iter().filter(|&&p| p&0xFFFFFF!=0).count();
    println!("BG1 alone nz={} (16,45)={:06X}", nz, fb[45*240+16]&0xFFFFFF);
}
