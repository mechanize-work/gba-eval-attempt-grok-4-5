fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..160u32 {
        if f == 150 { gba_emu::gba_set_keys(&mut h, 0x008); }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f < 5 || f >= 148 && f <= 155 || f == 50 || f == 100 || f == 125 || f == 126 {
            let c1 = u32::from_le_bytes(h.0.bus.iwram[0x1538..0x153C].try_into().unwrap());
            let c2 = u32::from_le_bytes(h.0.bus.iwram[0x7E6C..0x7E70].try_into().unwrap());
            // scan EWRAM for +1 counters too - sample a few known
            println!("f{} c1={:08X} c2={:08X} ALPHA={:04X} keys={:04X}",
                f, c1, c2, h.0.bus.ppu.bldalpha, h.0.bus.keys);
        }
    }
}
