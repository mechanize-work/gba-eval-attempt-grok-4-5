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
    println!("as-is MOS={:04X} peq={:.6}", h.0.bus.ppu.mosaic, peq(gba_emu::gba_framebuffer(&h),&ref_fb));
    
    for &mos in &[0x00E0u16, 0x000E, 0x0E00, 0xE000, 0x00E1, 0x01E0, 0x00F0, 0x0000, 0x00EE, 0x00FF] {
        h.0.bus.ppu.mosaic = mos;
        for line in 0..160u16 {
            h.0.bus.ppu.render_scanline(line,&vram,&pal,&oam);
        }
        let p=peq(gba_emu::gba_framebuffer(&h),&ref_fb);
        let mh=(mos&0xF)+1; let mv=((mos>>4)&0xF)+1;
        println!("MOS={:04X} (H={} V={}) peq={:.6}", mos, mh, mv, p);
    }
}
