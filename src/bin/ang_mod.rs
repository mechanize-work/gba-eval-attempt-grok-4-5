fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..160u32 {
        if f == 150 { gba_emu::gba_set_keys(&mut h, 0x008); }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f == 124 || f == 125 || f == 126 || f == 149 || f == 150 || f == 151 {
            // Find values equal to f%121 or 121-f%121 in IWRAM
            let iw = &h.0.bus.iwram;
            let mut hits = vec![];
            for i in (0..iw.len()-4).step_by(2) {
                let v = u16::from_le_bytes([iw[i], iw[i+1]]);
                let m = (f as u16) % 121;
                if v == m || v == 121 - m || v == 121 || v == (f as u16) {
                    hits.push((i, v));
                }
            }
            println!("f{} mod121={} hits={}", f, f%121, hits.len());
            for (i,v) in hits.iter().take(30) {
                println!("  [{:04X}]={:04X}", i, v);
            }
            let c2 = u32::from_le_bytes(h.0.bus.iwram[0x7E6C..0x7E70].try_into().unwrap());
            println!("  c2={:08X} ALPHA={:04X}", c2, h.0.bus.ppu.bldalpha);
        }
    }
}
