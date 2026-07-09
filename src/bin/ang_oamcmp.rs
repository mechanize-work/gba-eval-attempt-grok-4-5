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
    let mut oam760 = Vec::new();
    for f in 0..=780u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f == 760 {
            oam760 = h.0.bus.oam.clone();
            println!("f760 OAM dump active sprites:");
            dump_oam(&h.0.bus.oam);
        }
        if f == 780 {
            println!("f780 OAM dump active sprites:");
            dump_oam(&h.0.bus.oam);
            let mut diffs = 0;
            for i in 0..oam760.len() {
                if oam760[i] != h.0.bus.oam[i] { diffs += 1; }
            }
            println!("OAM bytes changed 760->780: {}", diffs);
            // which sprites changed
            for spr in 0..128 {
                let o = spr * 8;
                let a = &oam760[o..o+8];
                let b = &h.0.bus.oam[o..o+8];
                if a != b {
                    println!("  spr{} changed {:02x?} -> {:02x?}", spr, a, b);
                }
            }
        }
    }
}
fn dump_oam(oam: &[u8]) {
    for spr in 0..128 {
        let o = spr * 8;
        let a0 = oam[o] as u16 | ((oam[o+1] as u16)<<8);
        let a1 = oam[o+2] as u16 | ((oam[o+3] as u16)<<8);
        let a2 = oam[o+4] as u16 | ((oam[o+5] as u16)<<8);
        let affine = a0 & 0x100 != 0;
        let bit9 = a0 & 0x200 != 0;
        if !affine && bit9 { continue; }
        if a0 == 0 && a1 == 0 && a2 == 0 { continue; }
        let y = a0 & 0xFF;
        let x = a1 & 0x1FF;
        let y0 = if y >= 160 { y as i32 - 256 } else { y as i32 };
        let x0 = if x >= 240 { x as i32 - 512 } else { x as i32 };
        println!(
            "  spr{:3} y={:4} x={:4} a0={:04X} a1={:04X} a2={:04X} mode={} tile={}",
            spr, y0, x0, a0, a1, a2, (a0>>10)&3, a2&0x3FF
        );
    }
}
