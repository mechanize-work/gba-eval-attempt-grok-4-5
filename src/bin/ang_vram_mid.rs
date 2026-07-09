fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    for f in 0..691u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    // Manually run frame 691 scanline by scanline... we don't have that API easily.
    // Instead: check VRAM writes by instrumenting - count nonzero diffs if we
    // clone before and after full frame - already know BG stable across frames.
    
    // Compare palette at f691 vs colors oracle uses that we don't show
    let pal = &h.0.bus.palette;
    println!("After f690 (about to run 691), check BG3 map entries near gold");
    // run one more
    gba_emu::gba_run_frame(&mut h);
    let vram = &h.0.bus.vram;
    // Dump map row 5 fully for BG3
    let sb = 0xE000usize;
    print!("BG3 row5 entries: ");
    for tx in 0..30 {
        let e = u16::from_le_bytes([vram[sb+(5*32+tx)*2], vram[sb+(5*32+tx)*2+1]]);
        print!("{:04X} ", e);
    }
    println!();
    // BG2 row5
    let sb2 = 0xD800usize;
    print!("BG2 row5 entries: ");
    for tx in 0..30 {
        let e = u16::from_le_bytes([vram[sb2+(5*32+tx)*2], vram[sb2+(5*32+tx)*2+1]]);
        print!("{:04X} ", e);
    }
    println!();
}
