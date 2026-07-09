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
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if matches!(f, 690|691|700|735) {
            let pal = &h.0.bus.palette;
            // dump all unique 15-bit colors expanded
            let mut cols = std::collections::BTreeSet::new();
            for i in 0..512 {
                let c = u16::from_le_bytes([pal[i*2], pal[i*2+1]]) & 0x7FFF;
                let r = (c & 0x1F) as u8;
                let g = ((c >> 5) & 0x1F) as u8;
                let b = ((c >> 10) & 0x1F) as u8;
                let er = (r << 3) | (r >> 2);
                let eg = (g << 3) | (g >> 2);
                let eb = (b << 3) | (b >> 2);
                cols.insert((er, eg, eb, c));
            }
            println!("f{} pal unique {}:", f, cols.len());
            for (er,eg,eb,c) in &cols {
                println!("  ({},{},{}) raw={:04X}", er, eg, eb, c);
            }
            // check targets
            for t in &[(74u8,33,0),(90,49,16),(107,74,49),(198,181,132),(82,107,115)] {
                let found = cols.iter().any(|(r,g,b,_)| (*r,*g,*b)==(t.0,t.1,t.2));
                println!("  target {:?} in pal? {}", t, found);
            }
        }
    }
}
