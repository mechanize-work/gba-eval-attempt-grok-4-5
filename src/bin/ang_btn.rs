fn peq(a: &[u32], b: &[u8]) -> f64 {
    let n=a.len().min(b.len()/4); let mut eq=0usize;
    for i in 0..n {
        let r=b[i*4] as u32|((b[i*4+1] as u32)<<8)|((b[i*4+2] as u32)<<16)|((b[i*4+3] as u32)<<24);
        if a[i]==r {eq+=1;}
    }
    eq as f64/n as f64
}
fn run(extra: &[(u32,u16)], label: &str, ref_fb: &[u8]) {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    events.extend_from_slice(extra);
    events.sort_by_key(|e| e.0);
    let mut ei=0usize;
    for f in 0..=780u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    // ghost?
    let mut ng=0;
    for spr in 0..128 {
        let o=spr*8;
        let a0=h.0.bus.oam[o] as u16|((h.0.bus.oam[o+1] as u16)<<8);
        if a0==0x0494 {ng+=1;}
    }
    println!("{} peq={:.6} ghosts={} uniq~", label, peq(gba_emu::gba_framebuffer(&h), ref_fb), ng);
}
fn main() {
    let ref_fb = std::fs::read(".framedumps/ang_post_o/frame_00780.rgba").unwrap();
    run(&[], "no btn", &ref_fb);
    run(&[(760,0x001),(780,0x000)], "A@760", &ref_fb);
    run(&[(740,0x001),(760,0x000)], "A@740", &ref_fb);
    run(&[(760,0x008),(780,0x000)], "Start@760", &ref_fb);
    run(&[(760,0x001)], "A hold from 760", &ref_fb);
    run(&[(750,0x001),(770,0x000)], "A@750", &ref_fb);
    run(&[(760,0x003),(780,0x000)], "A+B@760", &ref_fb);
}
