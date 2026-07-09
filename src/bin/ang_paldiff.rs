fn bgr_to_rgb(c: u16) -> (u8,u8,u8) {
    let r5=(c&0x1F) as u8; let g5=((c>>5)&0x1F) as u8; let b5=((c>>10)&0x1F) as u8;
    ((r5<<3)|(r5>>2), (g5<<3)|(g5>>2), (b5<<3)|(b5>>2))
}
fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut pals = std::collections::BTreeMap::new();
    for target in [690u32, 691, 694, 700, 735] {
        let mut h = gba_emu::create_gba();
        gba_emu::gba_load_rom(&mut h, &rom);
        let mut ei=0usize;
        for f in 0..=target {
            while ei < events.len() && events[ei].0 == f {
                gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
            }
            gba_emu::gba_run_frame(&mut h);
            let _ = gba_emu::gba_take_audio(&mut h);
        }
        let mut rgb = Vec::new();
        for i in 0..256 {
            let c = h.0.bus.palette[i*2] as u16 | ((h.0.bus.palette[i*2+1] as u16)<<8);
            rgb.push(bgr_to_rgb(c&0x7FFF));
        }
        pals.insert(target, rgb);
        println!("f{} pal0={:?} pal15={:?} pal1={:?}", target, pals[&target][0], pals[&target][15], pals[&target][1]);
    }
    // diff 691 vs 735
    let a=&pals[&691]; let b=&pals[&735];
    let mut diffs=0;
    for i in 0..256 {
        if a[i]!=b[i] {
            diffs+=1;
            if diffs<=20 { println!("pal[{}] 691={:?} 735={:?}", i, a[i], b[i]); }
        }
    }
    println!("total pal diffs 691 vs 735: {}", diffs);
    // residual colors
    let targets = [(198u8,181,132),(107,74,49),(90,49,16),(74,33,0),(82,107,115)];
    for t in targets {
        let i691 = a.iter().position(|&c| c==t);
        let i735 = b.iter().position(|&c| c==t);
        println!("color {:?} in691={:?} in735={:?}", t, i691, i735);
    }
}
