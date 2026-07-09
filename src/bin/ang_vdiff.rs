fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    let mut v0 = Vec::new();
    for f in 0..736u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f == 734 { v0 = h.0.bus.vram.clone(); }
        if f == 735 {
            let v1 = &h.0.bus.vram;
            let mut regions = std::collections::BTreeMap::new();
            for i in 0..v0.len() {
                if v0[i] != v1[i] {
                    let r = i / 0x800 * 0x800;
                    *regions.entry(r).or_insert(0) += 1;
                }
            }
            println!("diff regions (base => count):");
            for (b,c) in regions {
                println!("  {:05X}-{:05X}: {} bytes", b, b+0x800, c);
            }
            // BG3 map diffs
            let mut mapdiffs=0;
            for i in 0..32*32 {
                let o=0xE000+i*2;
                let a=v0[o] as u16|((v0[o+1] as u16)<<8);
                let b=v1[o] as u16|((v1[o+1] as u16)<<8);
                if a!=b {
                    mapdiffs+=1;
                    if mapdiffs<=20 {
                        println!("  map3[{},{}] {:04X}->{:04X}", i%32, i/32, a, b);
                    }
                }
            }
            println!("BG3 map entry diffs: {}", mapdiffs);
            let mut map2=0;
            for i in 0..32*32 {
                let o=0xD800+i*2;
                let a=v0[o] as u16|((v0[o+1] as u16)<<8);
                let b=v1[o] as u16|((v1[o+1] as u16)<<8);
                if a!=b { map2+=1; }
            }
            println!("BG2 map entry diffs: {}", map2);
        }
    }
}
