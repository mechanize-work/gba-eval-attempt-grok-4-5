fn peq(a: &[u32], b: &[u8]) -> f64 {
    let n=a.len().min(b.len()/4); let mut eq=0usize;
    for i in 0..n {
        let r=b[i*4] as u32|((b[i*4+1] as u32)<<8)|((b[i*4+2] as u32)<<16)|((b[i*4+3] as u32)<<24);
        if a[i]==r {eq+=1;}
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
    for f in 0..=691u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f == 690 || f == 691 {
            println!("f{} MOS={:04X} DISPCNT={:04X} BG0CNT={:04X} BG1CNT={:04X} BG2CNT={:04X} BG3CNT={:04X}",
                f, h.0.bus.ppu.mosaic, h.0.bus.ppu.dispcnt,
                h.0.bus.ppu.bgcnt[0], h.0.bus.ppu.bgcnt[1],
                h.0.bus.ppu.bgcnt[2], h.0.bus.ppu.bgcnt[3]);
            println!("  HOFS {:?} VOFS {:?}", h.0.bus.ppu.bghofs, h.0.bus.ppu.bgvofs);
        }
    }
    let fb = gba_emu::gba_framebuffer(&h);
    // save
    let mut out=Vec::with_capacity(240*160*4);
    for &p in fb {
        out.push((p&0xFF) as u8);
        out.push(((p>>8)&0xFF) as u8);
        out.push(((p>>16)&0xFF) as u8);
        out.push(((p>>24)&0xFF) as u8);
    }
    std::fs::create_dir_all(".framedumps/ang_mosfix").ok();
    std::fs::write(".framedumps/ang_mosfix/e_00691.rgba", &out).unwrap();
    let r = std::fs::read(".framedumps/ang_rechk2/frame_00691.rgba").unwrap();
    println!("peq={:.6}", peq(fb, &r));
    // diff stats
    let mut nd=0usize;
    let mut xs=Vec::new();
    let mut ys=Vec::new();
    for i in 0..240*160 {
        let er=out[i*4]; let eg=out[i*4+1]; let eb=out[i*4+2];
        let rr=r[i*4]; let rg=r[i*4+1]; let rb=r[i*4+2];
        if er!=rr || eg!=rg || eb!=rb {
            nd+=1;
            xs.push(i%240); ys.push(i/240);
        }
    }
    if !xs.is_empty() {
        println!("diffs={} x=[{}..{}] y=[{}..{}]", nd,
            xs.iter().min().unwrap(), xs.iter().max().unwrap(),
            ys.iter().min().unwrap(), ys.iter().max().unwrap());
    }
}
