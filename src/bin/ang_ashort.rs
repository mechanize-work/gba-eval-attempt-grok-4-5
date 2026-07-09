fn ghosts(oam: &[u8]) -> usize {
    (0..128).filter(|&s| {
        let o=s*8; let a0=oam[o] as u16|((oam[o+1] as u16)<<8); a0==0x0494
    }).count()
}
fn peq(a: &[u32], b: &[u8]) -> f64 {
    let n=a.len().min(b.len()/4); let mut eq=0usize;
    for i in 0..n {
        let r=b[i*4] as u32|((b[i*4+1] as u32)<<8)|((b[i*4+2] as u32)<<16)|((b[i*4+3] as u32)<<24);
        if a[i]==r {eq+=1;}
    }
    eq as f64 / n as f64
}
fn run(hold: u32, start: u32) {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
        (start,0x001),(start+hold,0x000),
    ];
    events.sort_by_key(|e| e.0);
    let mut ei=0usize;
    let mut first_g=None;
    let ref_fb = std::fs::read(".framedumps/ang_post_o/frame_00780.rgba").unwrap();
    for f in 0..=780u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let g = ghosts(&h.0.bus.oam);
        if g>0 && first_g.is_none() { first_g=Some((f,g)); }
    }
    let g = ghosts(&h.0.bus.oam);
    println!("A@{} hold={} peq={:.6} ghosts={} first={:?}",
        start, hold, peq(gba_emu::gba_framebuffer(&h), &ref_fb), g, first_g);
}
fn main() {
    for hold in [1u32,2,3,4,5,8,10,15,20] {
        run(hold, 760);
    }
    // Also try A only on odd frames / pulse
    run(1, 761);
    run(1, 762);
    run(1, 759);
}
