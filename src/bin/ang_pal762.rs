fn expand(c: u16) -> (u8,u8,u8) {
    let r=(c&0x1F) as u8; let g=((c>>5)&0x1F) as u8; let b=((c>>10)&0x1F) as u8;
    ((r<<3)|(r>>2), (g<<3)|(g>>2), (b<<3)|(b>>2))
}
fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
        (760,0x001),(780,0x000),
    ];
    let mut ei=0;
    for f in 0..=762u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    let pal=&h.0.bus.palette;
    println!("OBJ pal banks 0-3:");
    for bank in 0..4 {
        print!("  bank{}: ", bank);
        for i in 0..16 {
            let o = (256 + bank*16 + i)*2;
            let c = pal[o] as u16 | ((pal[o+1] as u16)<<8);
            let e = expand(c & 0x7FFF);
            print!("{:02}:{:04X}{:?} ", i, c, e);
        }
        println!();
    }
    // find colors in full palette
    let targets = [(107u8,66u8,49u8),(214,165,115),(255,214,165),(255,239,214),(132,8,0),(239,156,148)];
    for t in targets {
        print!("find {:?}: ", t);
        for i in 0..512 {
            let o=i*2; let c=pal[o] as u16|((pal[o+1] as u16)<<8);
            if expand(c&0x7FFF)==t { print!("idx{} ", i); }
        }
        println!();
    }
    // dump first non-zero rows of tile 17 (head of attack frame)
    let vram=&h.0.bus.vram;
    for t in [16,17,18,48,49,50] {
        print!("tile{}: ", t);
        let base=0x10000+t*32;
        for row in 0..8 {
            let mut idxs=String::new();
            for fx in 0..8 {
                let b=vram[base+row*4+fx/2];
                let idx=if fx&1!=0 {b>>4} else {b&0xf};
                idxs.push(if idx==0 {'.'} else {format!("{:X}", idx).chars().next().unwrap()});
            }
            print!("{} ", idxs);
        }
        println!();
    }
}
