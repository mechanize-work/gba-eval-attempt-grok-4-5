fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..=810u32 {
        let c0 = h.0.bus.cycles;
        let halt0 = h.0.cpu.halted;
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 800 {
            // Approximate active cycles: if ended halted, most of frame was halt
            println!("f{} total={} ime={} halt={} waitcnt={:04X}",
                f, h.0.bus.cycles-c0, h.0.bus.ime as u8, h.0.bus.halt as u8, h.0.bus.waitcnt);
        }
    }
}
