fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    for f in 0..692u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    // Compare VRAM[0..32768] to ROM[0x77128..]
    let mut mism=0u32;
    let mut first=None;
    for i in 0..32768 {
        let r = rom[0x77128+i];
        let v = h.0.bus.vram[i];
        if r!=v {
            mism+=1;
            if first.is_none() { first=Some((i,r,v)); }
        }
    }
    println!("VRAM vs ROM tile DMA: mismatches={}/32768 first={:?}", mism, first);

    // Dump a few BG3 map rows
    let sb3 = 0xE000;
    print!("BG3 map row0: ");
    for x in 0..16 {
        let e = h.0.bus.vram[sb3+x*2] as u16 | ((h.0.bus.vram[sb3+x*2+1] as u16)<<8);
        print!("{:04X} ", e);
    }
    println!();
    print!("BG3 map row5 (y=40): ");
    for x in 0..16 {
        let e = h.0.bus.vram[sb3+(5*32+x)*2] as u16 | ((h.0.bus.vram[sb3+(5*32+x)*2+1] as u16)<<8);
        print!("{:04X} ", e);
    }
    println!();
    print!("BG3 map row6 (y=48): ");
    for x in 0..16 {
        let e = h.0.bus.vram[sb3+(6*32+x)*2] as u16 | ((h.0.bus.vram[sb3+(6*32+x)*2+1] as u16)<<8);
        print!("{:04X} ", e);
    }
    println!();

    // Render color at each pixel of row 45 without mosaic - already know
    // Decode tile at map position for screen (15,45)
    // map_x=15, map_y=45 → tile (1, 5), fine (7, 5)
    let entry_off = sb3 + (5*32+1)*2;
    let entry = h.0.bus.vram[entry_off] as u16 | ((h.0.bus.vram[entry_off+1] as u16)<<8);
    println!("map tile (1,5) entry={:04X} id={} pal={} fh={} fv={}", entry, entry&0x3FF, entry>>12, (entry>>10)&1, (entry>>11)&1);
    
    // tile pixel at fine 7,5
    let tid = (entry & 0x3FF) as u32;
    let fy=5u32; let fx=7u32;
    let toff = tid*32 + fy*4 + fx/2;
    let b = h.0.bus.vram[toff as usize];
    let idx = if fx&1!=0 { b>>4 } else { b&0xf };
    println!("tile pixel idx={} byte={:02X}", idx, b);
}
