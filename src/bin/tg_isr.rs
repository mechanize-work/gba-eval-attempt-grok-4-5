fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..=807u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 800 {
            // IRQ vector at 0x03FFFFFC
            let v = u32::from_le_bytes([
                h.0.bus.iwram[0x7FFC],
                h.0.bus.iwram[0x7FFD],
                h.0.bus.iwram[0x7FFE],
                h.0.bus.iwram[0x7FFF],
            ]);
            let flags = u16::from_le_bytes([h.0.bus.iwram[0x7FF8], h.0.bus.iwram[0x7FF9]]);
            println!(
                "f{} irqvec={:08X} biosflags={:04X} IE={:04X} IF={:04X} IME={} d1src={:08X} d1cnt={:04X} PC={:08X}",
                f, v, flags, h.0.bus.ie, h.0.bus.if_, h.0.bus.ime as u8,
                h.0.bus.dma_src[1], h.0.bus.dma_ctrl[1], h.0.cpu.r[15]
            );
        }
    }
}
