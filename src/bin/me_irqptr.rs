fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..15u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let b = &h.0.bus.iwram;
        let handler = u32::from_le_bytes([b[0x7FFC],b[0x7FFD],b[0x7FFE],b[0x7FFF]]);
        let flags = u16::from_le_bytes([b[0x7FF8],b[0x7FF9]]);
        println!("f{} irq_handler={:08X} bios_flags={:04X} ime={} if={:04X} ie={:04X} iw={:04X}",
            f, handler, flags, h.0.bus.ime as u8, h.0.bus.if_, h.0.bus.ie, h.0.bus.intr_wait_mask);
    }
}
