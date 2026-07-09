fn peq(fb: &[u32], r: &[u8]) -> f64 {
    let mut eq=0usize;
    for i in 0..240*160 {
        let e=((fb[i]&0xFF) as u8, ((fb[i]>>8)&0xFF) as u8, ((fb[i]>>16)&0xFF) as u8);
        let o=(r[i*4],r[i*4+1],r[i*4+2]);
        if e==o {eq+=1;}
    }
    eq as f64/(240.0*160.0)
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
    let vram=h.0.bus.vram.clone();
    let pal=h.0.bus.palette.clone();
    let oam=h.0.bus.oam.clone();
    let r=std::fs::read(".framedumps/ang_rechk2/frame_00691.rgba").unwrap();
    // full res composite
    for bg in 0..4 { h.0.bus.ppu.bgcnt[bg] &= !0x40; }
    h.0.bus.ppu.bldcnt=0x2044; h.0.bus.ppu.bldalpha=0x0F00;
    h.0.bus.ppu.dispcnt=0x0D00;
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
    }
    let full: Vec<u32> = h.0.bus.ppu.framebuffer[..240*160].to_vec();
    println!("fullres peq={:.6}", peq(&full, &r));

    // post-process mosaic on fullres
    for (mh,mv,label) in [(15u32,15,"H15V15"),(15,1,"H15 only"),(1,15,"V15 only"),(16,16,"H16V16")] {
        let mut out=full.clone();
        for y in 0..160u32 {
            let y0=y/mv*mv;
            for x in 0..240u32 {
                let x0=x/mh*mh;
                out[(y*240+x) as usize]=full[(y0*240+x0) as usize];
            }
        }
        println!("{} peq={:.6}", label, peq(&out, &r));
    }
}
