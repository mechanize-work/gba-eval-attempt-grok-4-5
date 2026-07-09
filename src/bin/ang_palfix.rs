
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
    let vram=&h.0.bus.vram;
    let pal=&h.0.bus.palette;
    // For screen (120,150) and (15,45) compare tile usage
    for &(sx,sy) in &[(120u32,150),(15,45),(16,45),(112,45)] {
        let sb=0xE000u32;
        let tx=sx/8; let ty=sy/8; let fx=sx%8; let fy=sy%8;
        let e=vram[(sb+(ty*32+tx)*2) as usize] as u16|((vram[(sb+(ty*32+tx)*2+1) as usize] as u16)<<8);
        let tid=(e&0x3FF) as u32; let pb=(e>>12)&0xF;
        let toff=tid*32+fy*4+fx/2;
        let b=vram[toff as usize];
        let idx=if fx&1!=0{b>>4}else{b&0xf};
        let pidx=pb*16+idx as u16;
        let col=pal[pidx as usize*2] as u16|((pal[pidx as usize*2+1] as u16)<<8);
        println!("({},{}) tile=({},{}) entry={:04X} tid={} pb={} fx={} fy={} idx={} col={:04X}",
            sx,sy,tx,ty,e,tid,pb,fx,fy,idx,col);
    }
    // Hypothesis: force all BG3 map palette banks to 0 and re-render
    let mut vram2 = h.0.bus.vram.clone();
    for i in 0..32*32 {
        let o=0xE000+i*2;
        let e=vram2[o] as u16|((vram2[o+1] as u16)<<8);
        let e2=e & 0x0FFF; // clear pal bank
        vram2[o]=e2 as u8; vram2[o+1]=(e2>>8) as u8;
    }
    let ref_fb=std::fs::read(".framedumps/ang_rechk_s/frame_00691.rgba").unwrap();
    let oam=h.0.bus.oam.clone();
    let palc=h.0.bus.palette.clone();
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line,&vram2,&palc,&oam);
    }
    let fb=gba_emu::gba_framebuffer(&h);
    let mut eq=0; let n=fb.len();
    for i in 0..n {
        let e=fb[i];
        let r=ref_fb[i*4] as u32|((ref_fb[i*4+1] as u32)<<8)|((ref_fb[i*4+2] as u32)<<16)|((ref_fb[i*4+3] as u32)<<24);
        if e==r {eq+=1;}
    }
    println!("force pal bank 0 peq={:.6}", eq as f64/n as f64);

    // force bank 2 for entries that had bank 1
    let mut vram3=h.0.bus.vram.clone();
    for i in 0..32*32 {
        let o=0xE000+i*2;
        let e=vram3[o] as u16|((vram3[o+1] as u16)<<8);
        let pb=(e>>12)&0xF;
        let e2=if pb==1 { (e & 0x0FFF) | 0x2000 } else { e };
        vram3[o]=e2 as u8; vram3[o+1]=(e2>>8) as u8;
    }
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line,&vram3,&palc,&oam);
    }
    let fb=gba_emu::gba_framebuffer(&h);
    let mut eq=0;
    for i in 0..n {
        let e=fb[i];
        let r=ref_fb[i*4] as u32|((ref_fb[i*4+1] as u32)<<8)|((ref_fb[i*4+2] as u32)<<16)|((ref_fb[i*4+3] as u32)<<24);
        if e==r {eq+=1;}
    }
    println!("bank1->bank2 peq={:.6}", eq as f64/n as f64);

    // Also try: treat palette color 0 as use bank0 same index (hack)
}
