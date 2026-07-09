fn main() {
    let rom = std::fs::read("dev-roms/another-world.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..221u32 {
        gba_emu::gba_run_frame(&mut h);
    }
    println!(
        "pre f221: DISPSTAT={:04X} IE={:04X} IME={} IF={:04X} flag={:04X}",
        h.0.bus.ppu.dispstat_w, h.0.bus.ie, h.0.bus.ime, h.0.bus.if_,
        u16::from_le_bytes([h.0.bus.iwram[0x1964], h.0.bus.iwram[0x1965]])
    );
    // Use real run_frame but hook - just run and check mid via events
    // Instrument by checking after each frame around this
    for f in 221..230u32 {
        let flag_b = u16::from_le_bytes([h.0.bus.iwram[0x1964], h.0.bus.iwram[0x1965]]);
        let p_b = u16::from_le_bytes([h.0.bus.palette[2], h.0.bus.palette[3]]);
        gba_emu::gba_run_frame(&mut h);
        let flag_a = u16::from_le_bytes([h.0.bus.iwram[0x1964], h.0.bus.iwram[0x1965]]);
        let p_a = u16::from_le_bytes([h.0.bus.palette[2], h.0.bus.palette[3]]);
        let mut pdiff=0;
        // already have after
        println!(
            "f{} DISPSTAT={:04X} IE={:04X} IME={} flag {:04X}->{:04X} pal1 {:04X}->{:04X} PC={:08X}",
            f, h.0.bus.ppu.dispstat_w, h.0.bus.ie, h.0.bus.ime,
            flag_b, flag_a, p_b, p_a, h.0.cpu.r[15]
        );
    }
}
