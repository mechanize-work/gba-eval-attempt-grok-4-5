fn main() {
    let rom = std::fs::read("dev-roms/another-world.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..240u32 {
        gba_emu::gba_run_frame(&mut h);
        if f >= 215 && f <= 230 {
            let ie = h.0.bus.ie;
            let ime = h.0.bus.ime;
            let if_ = h.0.bus.if_;
            let flag = u16::from_le_bytes([h.0.bus.iwram[0x7FF8], h.0.bus.iwram[0x7FF9]]);
            // find what 0x2E60 is waiting on - r2 from context hard; dump nearby IWRAM
            println!(
                "f{} IE={:04X} IME={} IF={:04X} BIOS_flg={:04X} halt={} PC={:08X} CPSR={:08X}",
                f, ie, ime, if_, flag, h.0.cpu.halted as u8, h.0.cpu.r[15], h.0.cpu.cpsr
            );
        }
    }
}
