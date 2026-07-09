fn peq(a: &[u32], b: &[u8]) -> f64 {
    let n = a.len().min(b.len()/4);
    let mut eq=0usize;
    for i in 0..n {
        let r = b[i*4] as u32|((b[i*4+1] as u32)<<8)|((b[i*4+2] as u32)<<16)|((b[i*4+3] as u32)<<24);
        if a[i]==r {eq+=1;}
    }
    eq as f64 / n as f64
}
fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut ei=0usize;
    let ref780 = std::fs::read(".framedumps/ang_post_o/frame_00780.rgba").unwrap();
    let ref760 = std::fs::read(".framedumps/ang_post_o/frame_00760.rgba").unwrap();
    for f in 0..=780u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f==760 {
            println!("noA f760 peq vs ora(withA)={:.6}", peq(gba_emu::gba_framebuffer(&h), &ref760));
        }
        if f==780 {
            println!("noA f780 peq vs ora(withA)={:.6}", peq(gba_emu::gba_framebuffer(&h), &ref780));
            let mut s=std::collections::HashSet::new();
            for &p in gba_emu::gba_framebuffer(&h) { s.insert(p&0xFFFFFF); }
            println!("noA f780 uniq={}", s.len());
        }
    }
}
