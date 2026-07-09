fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..30u32 {
        let if0 = h.0.bus.if_;
        // count IRQ entries by watching PC in IRQ mode is hard; use bios flag transitions mid-frame via cycle steps
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let flags = u16::from_le_bytes([h.0.bus.iwram[0x7FF8], h.0.bus.iwram[0x7FF9]]);
        println!("f{} IF={:04X} flags={:04X} IE={:04X} IME={} halt={} PC={:08X} mode={:02X}",
            f, h.0.bus.if_, flags, h.0.bus.ie, h.0.bus.ime as u8, h.0.bus.halt as u8,
            h.0.cpu.r[15], h.0.cpu.cpsr & 0x1F);
    }
}
