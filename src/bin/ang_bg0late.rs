fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    let mut prev_map=0usize;
    let mut prev_vram=0u64;
    for f in 0..900u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 680 && f <= 900 && (f % 5 == 0 || f < 720) {
            let map_nz=(0xC000..0xC800).filter(|&i| h.0.bus.vram[i]!=0).count();
            let mut hsh=14695981039346656037u64;
            for &b in &h.0.bus.vram { hsh^=b as u64; hsh=hsh.wrapping_mul(1099511628211); }
            let p=&h.0.bus.ppu;
            if map_nz!=prev_map || hsh!=prev_vram || f<=710 || f%30==0 {
                let fb=gba_emu::gba_framebuffer(&h);
                let mut u=std::collections::HashSet::new();
                for &px in fb { u.insert(px&0xFFFFFF); }
                println!("f{} DISPCNT={:04X} MOS={:04X} BG0CNT={:04X} map0_nz={} vram_ch={} uniq={}",
                    f, p.dispcnt, p.mosaic, p.bgcnt[0], map_nz, hsh!=prev_vram, u.len());
                prev_map=map_nz; prev_vram=hsh;
            }
        }
    }
}
