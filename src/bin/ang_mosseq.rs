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
    for f in 0..=735u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        // capture MOS at start of frame (before run) vs after
        let mos_before = h.0.bus.ppu.mosaic;
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let mos_after = h.0.bus.ppu.mosaic;
        if f >= 685 && f <= 735 {
            let p = format!(".framedumps/ang_rechk2/frame_{:05}.rgba", f);
            if let Ok(r) = std::fs::read(&p) {
                let peq = peq(gba_emu::gba_framebuffer(&h), &r);
                // self-consistency of oracle with mos size from register used during frame
                // MOS during frame = mos_before (changes happen in VBlank of previous)
                let mh = ((mos_before & 0xF) + 1) as usize;
                let mv = (((mos_before >> 4) & 0xF) + 1) as usize;
                let mut ora_self=0usize;
                for y in 0..160 {
                    for x in 0..240 {
                        let i=y*240+x;
                        let x0=x/mh*mh; let y0=y/mv*mv;
                        let j=y0*240+x0;
                        if r[i*4]==r[j*4]&&r[i*4+1]==r[j*4+1]&&r[i*4+2]==r[j*4+2] { ora_self+=1; }
                    }
                }
                println!("f{} MOS {:04X}->{:04X} (render size {}x{}) peq={:.6} ora_self={:.6}",
                    f, mos_before, mos_after, mh, mv, peq, ora_self as f64/(240.0*160.0));
            }
        }
    }
}
