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
    for f in 0..=780u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 760 {
            let oam = &h.0.bus.oam;
            let o = 13*8;
            let a0 = oam[o] as u16 | ((oam[o+1] as u16)<<8);
            let a1 = oam[o+2] as u16 | ((oam[o+3] as u16)<<8);
            let a2 = oam[o+4] as u16 | ((oam[o+5] as u16)<<8);
            if a0 == 0x0494 {
                println!("f{} spr13 ghost present a1={:04X} a2={:04X}", f, a1, a2);
            } else {
                println!("f{} spr13 a0={:04X} a1={:04X} a2={:04X}", f, a0, a1, a2);
            }
        }
    }
}
