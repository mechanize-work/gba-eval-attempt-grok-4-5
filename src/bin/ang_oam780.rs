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
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    let oam = &h.0.bus.oam;
    let p = &h.0.bus.ppu;
    println!("DISPCNT={:04X} MOS={:04X} BLDCNT={:04X}/{:04X}", p.dispcnt, p.mosaic, p.bldcnt, p.bldalpha);
    for spr in 0..128 {
        let o = spr * 8;
        let a0 = oam[o] as u16 | ((oam[o+1] as u16)<<8);
        let a1 = oam[o+2] as u16 | ((oam[o+3] as u16)<<8);
        let a2 = oam[o+4] as u16 | ((oam[o+5] as u16)<<8);
        let y = a0 & 0xFF;
        let x = a1 & 0x1FF;
        let shape = (a0 >> 14) & 3;
        let size = (a1 >> 14) & 3;
        let affine = a0 & 0x100 != 0;
        let bit9 = a0 & 0x200 != 0;
        if !affine && bit9 { continue; } // disabled
        if a0 == 0 && a1 == 0 && a2 == 0 { continue; }
        // focus on sprites near y=148
        let y0 = if y >= 160 { y as i32 - 256 } else { y as i32 };
        let x0 = if x >= 240 { x as i32 - 512 } else { x as i32 };
        if y0 + 64 < 140 || y0 > 160 { continue; }
        println!(
            "spr{:3} y={} x={} a0={:04X} a1={:04X} a2={:04X} shape={} size={} aff={} mode={} tile={} prio={} pal={}",
            spr, y0, x0, a0, a1, a2, shape, size, affine as u8,
            (a0>>10)&3, a2&0x3FF, (a2>>10)&3, (a2>>12)&0xF
        );
    }
}
