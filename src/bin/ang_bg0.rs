fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    for f in 0..720u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        h.0.bus.evt_enable = f >= 680 && f <= 720;
        h.0.bus.evt_log.clear();
        let bg0_before = {
            let mut n=0u32;
            for i in 0xC000..0xC800 { if h.0.bus.vram[i]!=0 {n+=1;} }
            n
        };
        let char_before = {
            let mut n=0u32;
            for i in 0x8000..0xA000 { if h.0.bus.vram[i]!=0 {n+=1;} }
            n
        };
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 680 && f <= 720 {
            let bg0_nz = (0xC000..0xC800).filter(|&i| h.0.bus.vram[i]!=0).count();
            let char_nz = (0x8000..0xA000).filter(|&i| h.0.bus.vram[i]!=0).count();
            let dmas: Vec<_> = h.0.bus.evt_log.iter().filter(|s| s.starts_with("DMA")).cloned().collect();
            let bg0cnt = h.0.bus.ppu.bgcnt[0];
            let disc = h.0.bus.ppu.dispcnt;
            if bg0_nz as u32 != bg0_before || char_nz as u32 != char_before || !dmas.is_empty() || f<=692 {
                println!("f{} DISPCNT={:04X} BG0CNT={:04X} map_nz={}->{} char_nz={}->{} dmas={}",
                    f, disc, bg0cnt, bg0_before, bg0_nz, char_before, char_nz, dmas.len());
                for d in &dmas {
                    // highlight VRAM dests
                    if d.contains("dst=0600") || d.contains("dst=0601") {
                        println!("  {}", d);
                    } else {
                        println!("  {}", d);
                    }
                }
            }
        }
    }
    // Final BG0 map dump
    println!("BG0 map first 32 entries:");
    for i in 0..32 {
        let o=0xC000+i*2;
        let e=h.0.bus.vram[o] as u16|((h.0.bus.vram[o+1] as u16)<<8);
        print!("{:04X} ", e);
    }
    println!();
}
