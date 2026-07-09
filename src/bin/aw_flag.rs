fn main() {
    let rom = std::fs::read("dev-roms/another-world.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    // Track writes to 0x03001964 via stepping mid-frame is hard; sample end of frame
    // and also mid-frame by hacking run
    for f in 0..230u32 {
        // instrument: clear and watch
        let off = 0x1964;
        let before = u16::from_le_bytes([h.0.bus.iwram[off], h.0.bus.iwram[off+1]]);
        // run frame in chunks to see flag transitions
        if f >= 216 && f <= 228 {
            // manual line-ish via cycles
            let frame_start = h.0.bus.cycles;
            // use normal run but sample flag each line by wrapping - easier: after full frame
            gba_emu::gba_run_frame(&mut h);
            let after = u16::from_le_bytes([h.0.bus.iwram[off], h.0.bus.iwram[off+1]]);
            let irq_vec = u32::from_le_bytes([
                h.0.bus.iwram[0x7FFC], h.0.bus.iwram[0x7FFD],
                h.0.bus.iwram[0x7FFE], h.0.bus.iwram[0x7FFF],
            ]);
            println!("f{} flag {:04X}->{:04X} irq_handler={:08X} IE={:04X} IME={} PC={:08X}",
                f, before, after, irq_vec, h.0.bus.ie, h.0.bus.ime, h.0.cpu.r[15]);
        } else {
            gba_emu::gba_run_frame(&mut h);
        }
    }
}
