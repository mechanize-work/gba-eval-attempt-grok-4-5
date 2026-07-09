fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    let mut prev_vram: Option<Vec<u8>> = None;
    let mut prev_pal: Option<Vec<u8>> = None;
    for f in 0..=740u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 685 && f <= 740 {
            let v = &h.0.bus.vram;
            let p = &h.0.bus.palette;
            if let Some(ref pv) = prev_vram {
                let mut vd=0usize;
                for i in 0..v.len() { if v[i]!=pv[i] { vd+=1; } }
                let mut pd=0usize;
                for i in 0..p.len() { if p[i]!=prev_pal.as_ref().unwrap()[i] { pd+=1; } }
                if vd>0 || pd>0 || f<=695 || f==735 {
                    println!("f{} vram_diff_from_prev={} pal_diff={} MOS={:04X}", f, vd, pd, h.0.bus.ppu.mosaic);
                }
            }
            prev_vram = Some(v.clone());
            prev_pal = Some(p.clone());
        }
    }
    // Also compare f691 vram to f735
    // re-run
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut ei=0usize;
    let mut v691: Option<Vec<u8>>=None;
    for f in 0..=735u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f==691 { v691=Some(h.0.bus.vram.clone()); }
        if f==735 {
            let v=v691.as_ref().unwrap();
            let mut d=0;
            for i in 0..v.len() { if v[i]!=h.0.bus.vram[i] { d+=1; } }
            println!("f691 vs f735 vram diffs: {}", d);
        }
    }
}
