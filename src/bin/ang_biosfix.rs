fn peq(a: &[u32], b: &[u8]) -> f64 {
    let n=a.len().min(b.len()/4); let mut eq=0usize;
    for i in 0..n {
        let r=b[i*4] as u32|((b[i*4+1] as u32)<<8)|((b[i*4+2] as u32)<<16)|((b[i*4+3] as u32)<<24);
        if a[i]==r {eq+=1;}
    }
    eq as f64/n as f64
}
fn ghosts(oam:&[u8])->usize {
    (0..128).filter(|&s| {
        let o=s*8; let a0=oam[o] as u16|((oam[o+1] as u16)<<8); a0==0x0494
    }).count()
}
fn run_to(end:u32, a_at:Option<u32>) -> (f64, usize, u32) {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    if let Some(af)=a_at {
        events.push((af,0x001));
        events.push((af+1,0x000));
    }
    events.sort_by_key(|e| e.0);
    let mut ei=0usize;
    let refp = format!(".framedumps/ang_post_o/frame_{:05}.rgba", end);
    let ref_fb = std::fs::read(&refp).unwrap_or_default();
    for f in 0..=end {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    let g = ghosts(&h.0.bus.oam);
    let p = if ref_fb.len()>=240*160*4 { peq(gba_emu::gba_framebuffer(&h), &ref_fb) } else { -1.0 };
    // sample oam slots 13-20
    print!("  oam13-20:");
    for s in 13..21 {
        let o=s*8;
        let a0=h.0.bus.oam[o] as u16|((h.0.bus.oam[o+1] as u16)<<8);
        print!(" {:04X}", a0);
    }
    println!();
    println!("  last_bios_read={:08X}", h.0.bus.last_bios_read);
    (p, g, h.0.bus.last_bios_read)
}
fn main() {
    println!("noA f760:");
    let (p,_,_)=run_to(760, None);
    println!("  peq={:.6}", p);
    println!("A@760 f780:");
    let (p,g,_)=run_to(780, Some(760));
    println!("  peq={:.6} ghosts0494={}", p, g);
    println!("noA f780:");
    let (p,g,_)=run_to(780, None);
    println!("  peq={:.6} ghosts0494={}", p, g);
}
