fn ghost_count(oam: &[u8]) -> usize {
    let mut ng = 0;
    for spr in 0..128 {
        let o = spr*8;
        let a0 = oam[o] as u16 | ((oam[o+1] as u16)<<8);
        if a0 == 0x0494 { ng += 1; }
    }
    ng
}
fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32, u16)> = vec![
        (150, 0x008), (170, 0x000), (250, 0x001), (270, 0x000),
        (350, 0x001), (370, 0x000), (450, 0x001), (470, 0x000),
        (550, 0x001), (570, 0x000), (650, 0x001), (670, 0x000),
        (760, 0x001), (780, 0x000),
    ];
    let mut ei = 0usize;
    let mut prev = 0usize;
    for f in 0..=780u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let ng = ghost_count(&h.0.bus.oam);
        if ng != prev {
            println!("f{} ghost_count {} -> {}", f, prev, ng);
            // which sprites
            for spr in 0..128 {
                let o = spr*8;
                let a0 = h.0.bus.oam[o] as u16 | ((h.0.bus.oam[o+1] as u16)<<8);
                if a0 == 0x0494 {
                    print!(" {}", spr);
                }
            }
            println!();
            prev = ng;
        }
    }
}
