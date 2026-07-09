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
    for bg in 0..4 {
        let cnt=h.0.bus.ppu.bgcnt[bg];
        let sb=((cnt>>8)&0x1F) as usize*0x800;
        let cb=((cnt>>2)&3) as usize*0x4000;
        let mut nz=0; let mut tiles=std::collections::HashSet::new();
        let mut banks=std::collections::HashSet::new();
        for i in 0..32*32 {
            let e=h.0.bus.vram[sb+i*2] as u16|((h.0.bus.vram[sb+i*2+1] as u16)<<8);
            let tid=e&0x3FF;
            if tid!=0 || e!=0 { nz+=1; tiles.insert(tid); banks.insert(e>>12); }
        }
        // count non-zero pixels in first few tiles
        let mut pix_nz=0;
        for &tid in tiles.iter().take(50) {
            let base=cb+tid as usize*32;
            for b in 0..32 {
                let v=h.0.bus.vram.get(base+b).copied().unwrap_or(0);
                if v!=0 { pix_nz+=1; }
            }
        }
        println!("BG{} cnt={:04X} map@{:04X} char@{:04X} nonzero_map={} tiles={} banks={:?} tilebytes_nz~{}",
            bg, cnt, sb, cb, nz, tiles.len(), banks, pix_nz);
    }
    // Dump a few BG0 map entries
    let cnt=h.0.bus.ppu.bgcnt[0];
    let sb=((cnt>>8)&0x1F) as usize*0x800;
    print!("BG0 first 32 map entries:");
    for i in 0..32 {
        let e=h.0.bus.vram[sb+i*2] as u16|((h.0.bus.vram[sb+i*2+1] as u16)<<8);
        print!(" {:04X}", e);
    }
    println!();
}
