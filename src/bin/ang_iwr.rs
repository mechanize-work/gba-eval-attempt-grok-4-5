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
    for f in 0..=765u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 760 && f <= 765 {
            // IWRAM at 0x1E94 (offset into 32K IWRAM)
            let off = 0x1E94;
            let b = &h.0.bus.iwram[off..off+64];
            println!("f{} IWRAM[1E94..]: {:02x?}", f, b);
            // Also dump as sprite attrs
            for i in 0..4 {
                let o = i*8;
                let a0 = b[o] as u16 | ((b[o+1] as u16)<<8);
                let a1 = b[o+2] as u16 | ((b[o+3] as u16)<<8);
                let a2 = b[o+4] as u16 | ((b[o+5] as u16)<<8);
                println!("  slot{} a0={:04X} a1={:04X} a2={:04X}", i, a0, a1, a2);
            }
        }
    }
}
