fn peq_fb(a: &[u32], b: &[u32]) -> usize {
    a.iter().zip(b).filter(|(x,y)| x!=y).count()
}
fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0;
    let mut snap690_vram=Vec::new(); let mut snap690_pal=Vec::new(); let mut snap690_oam=Vec::new();
    let mut snap690_ppu_mos=0u16; let mut snap690_dc=0u16; let mut snap690_bc=0u16;
    let mut snap690_ba=0u16; let mut snap690_bgcnt=[0u16;4]; let mut snap690_hofs=[0u16;4]; let mut snap690_vofs=[0u16;4];
    let mut live690=Vec::new(); let mut live691=Vec::new();
    for f in 0..=691u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f==690 {
            live690 = gba_emu::gba_framebuffer(&h).to_vec();
            snap690_vram = h.0.bus.vram.clone();
            snap690_pal = h.0.bus.palette.clone();
            snap690_oam = h.0.bus.oam.clone();
            let p=&h.0.bus.ppu;
            snap690_ppu_mos=p.mosaic; snap690_dc=p.dispcnt; snap690_bc=p.bldcnt; snap690_ba=p.bldalpha;
            snap690_bgcnt=p.bgcnt; snap690_hofs=p.bghofs; snap690_vofs=p.bgvofs;
        }
        if f==691 {
            live691 = gba_emu::gba_framebuffer(&h).to_vec();
        }
    }
    println!("live690 vs live691: {}", peq_fb(&live690, &live691));
    // re-render with f691 end state
    let rerender = |h: &mut gba_emu::EmuHandle| {
        for line in 0..160u16 {
            let vram = unsafe { std::slice::from_raw_parts(h.0.bus.vram.as_ptr(), h.0.bus.vram.len()) };
            let pal = unsafe { std::slice::from_raw_parts(h.0.bus.palette.as_ptr(), h.0.bus.palette.len()) };
            let oam = unsafe { std::slice::from_raw_parts(h.0.bus.oam.as_ptr(), h.0.bus.oam.len()) };
            h.0.bus.ppu.render_scanline(line, vram, pal, oam);
        }
        gba_emu::gba_framebuffer(h).to_vec()
    };
    let rr691 = rerender(&mut h);
    println!("live691 vs re-render691: {}", peq_fb(&live691, &rr691));
    // restore f690 state and re-render
    h.0.bus.vram.copy_from_slice(&snap690_vram);
    h.0.bus.palette.copy_from_slice(&snap690_pal);
    h.0.bus.oam.copy_from_slice(&snap690_oam);
    {
        let p=&mut h.0.bus.ppu;
        p.mosaic=snap690_ppu_mos; p.dispcnt=snap690_dc; p.bldcnt=snap690_bc; p.bldalpha=snap690_ba;
        p.bgcnt=snap690_bgcnt; p.bghofs=snap690_hofs; p.bgvofs=snap690_vofs;
    }
    let rr690 = rerender(&mut h);
    println!("live690 vs re-render690: {}", peq_fb(&live690, &rr690));
    println!("re-render690 vs re-render691: {}", peq_fb(&rr690, &rr691));
    println!("live690 vs re-render691: {}", peq_fb(&live690, &rr691));

    // Compare VRAM snap690 vs current (was 691)
    // already know 0. Check palette bank and IWRAM? 
    // Check if BG2 is actually affine somehow - bgcnt 1B41
    // bit 0-1 prio=1, bit 2-3 char=0, bit 6 mosaic=1, bit 7 colors=0 (16), bit 8-12 screen=0x1B=27, bit 14-15 size=0
    println!("bg2 cnt decode: char_base={}, screen={}, size={}, mos={}, 256={}",
        ((0x1B41u16>>2)&3)*0x4000, ((0x1B41u16>>8)&0x1F)*0x800, (0x1B41u16>>14)&3,
        (0x1B41u16&0x40)!=0, (0x1B41u16&0x80)!=0);
    
    // Count unique colors in live690 vs live691
    use std::collections::HashSet;
    let mut s0=HashSet::new(); let mut s1=HashSet::new();
    for &p in &live690 { s0.insert(p); }
    for &p in &live691 { s1.insert(p); }
    println!("unique colors f690={} f691={}", s0.len(), s1.len());
}
