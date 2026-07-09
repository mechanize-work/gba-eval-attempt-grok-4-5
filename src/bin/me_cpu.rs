fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..20u32 {
        let c0 = h.0.bus.cycles;
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let halt = h.0.bus.halt;
        let ime = h.0.bus.ime;
        let ie = h.0.bus.ie;
        let if_ = h.0.bus.if_;
        let pc = h.0.cpu.r[15];
        println!(
            "f{} cycles={} halt={} ime={} ie={:04X} if={:04X} pc={:08X} pal0={:04X}",
            f, h.0.bus.cycles-c0, halt as u8, ime as u8, ie, if_, pc,
            u16::from_le_bytes([h.0.bus.palette[0], h.0.bus.palette[1]])
        );
    }
}
