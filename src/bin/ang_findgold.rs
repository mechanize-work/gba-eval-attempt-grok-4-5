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
    }
    // gold = 0x42D8 in 15-bit: R=24,G=22,B=16
    let target = 0x42D8u16;
    let pal = &h.0.bus.palette;
    let mut pal_idxs = Vec::new();
    for i in 0..256 {
        let c = u16::from_le_bytes([pal[i*2], pal[i*2+1]]) & 0x7FFF;
        if c == target { pal_idxs.push(i); }
    }
    println!("palette indices with gold: {:?}", pal_idxs);
    // For 4bpp, pal bank * 16 + idx
    // Search BG2 map at D800 and BG3 at E000 for tiles; check if any pixel in tile uses gold
    let vram = &h.0.bus.vram;
    for (name, sb, cb) in [("BG2", 0xD800usize, 0usize), ("BG3", 0xE000, 0), ("BG0", 0xC000, 0x8000)] {
        let mut hits = 0u32;
        for mi in 0..32*32 {
            let e = u16::from_le_bytes([vram[sb+mi*2], vram[sb+mi*2+1]]);
            let tid = (e & 0x3FF) as usize;
            let bank = ((e >> 12) & 0xF) as usize;
            // 4bpp tile
            let toff = cb + tid * 32;
            if toff + 32 > vram.len() { continue; }
            for py in 0..8 {
                for px in 0..8 {
                    let b = vram[toff + py*4 + px/2];
                    let idx = if px&1 != 0 { b>>4 } else { b&0xF } as usize;
                    if idx == 0 { continue; }
                    let pi = bank*16 + idx;
                    if pal_idxs.contains(&pi) {
                        hits += 1;
                        if hits <= 3 {
                            let tx = mi % 32; let ty = mi / 32;
                            println!("  {} map({},{}) tid={} bank={} px=({},{}) palidx={}", name, tx, ty, tid, bank, px, py, pi);
                        }
                    }
                }
            }
        }
        println!("{} gold texels in map: {}", name, hits);
    }
}
