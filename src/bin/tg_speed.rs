fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..=810u32 {
        let c0 = h.0.bus.cycles;
        let ime0 = h.0.bus.ime;
        gba_emu::gba_run_frame(&mut h);
        let c1 = h.0.bus.cycles;
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 800 {
            let active = !h.0.bus.halt; // end state
            println!(
                "f{} cycles={} waitcnt={:04X} ime_end={} halt_end={} ie={:04X}",
                f, c1-c0, h.0.bus.waitcnt, h.0.bus.ime as u8, h.0.bus.halt as u8, h.0.bus.ie
            );
        }
        let _ = ime0;
    }
}
