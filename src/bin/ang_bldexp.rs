fn peq(fb: &[u32], r: &[u8]) -> f64 {
    let mut eq=0usize;
    for i in 0..240*160 {
        let er=(fb[i]&0xFF) as u8; let eg=((fb[i]>>8)&0xFF) as u8; let eb=((fb[i]>>16)&0xFF) as u8;
        if er==r[i*4]&&eg==r[i*4+1]&&eb==r[i*4+2]{eq+=1;}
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
    let tests = [
        ("as-is", None, None),
        ("no blend", Some(0u16), None),
        ("eva=16 evb=0", None, Some(0x0010u16)),
        ("eva=8 evb=8", None, Some(0x0808u16)),
        ("eva=0 evb=16", None, Some(0x1000u16)),
        ("disable BG2", None, None), // special
    ];
    for (label, bldcnt, bldalpha) in tests {
        if let Some(c)=bldcnt { h.0.bus.ppu.bldcnt=c; }
        else { h.0.bus.ppu.bldcnt=0x2044; }
        if let Some(a)=bldalpha { h.0.bus.ppu.bldalpha=a; }
        else { h.0.bus.ppu.bldalpha=0x0F00; }
        let mut disp=h.0.bus.ppu.dispcnt;
        if label=="disable BG2" {
            disp &= !0x0400;
            h.0.bus.ppu.dispcnt=disp;
            h.0.bus.ppu.bldcnt=0x2044;
            h.0.bus.ppu.bldalpha=0x0F00;
        } else {
            h.0.bus.ppu.dispcnt = 0x0D00 | (disp & !0x1F00);
        }
        for line in 0..160u16 {
            h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
        }
        println!("{} peq={:.6}", label, peq(&h.0.bus.ppu.framebuffer, &r));
        // restore disp
        h.0.bus.ppu.dispcnt = 0x0D00;
    }
}
