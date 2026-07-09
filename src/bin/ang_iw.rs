fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    // enable event log if exists
    h.0.bus.evt_enable = true;
    for f in 0..180u32 {
        if f == 150 { gba_emu::gba_set_keys(&mut h, 0x008); }
        if f == 170 { gba_emu::gba_set_keys(&mut h, 0x000); }
        h.0.bus.evt_log.clear();
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 148 && f <= 165 {
            let swi = h.0.bus.evt_log.iter().filter(|e| e.contains("SWI") || e.contains("Intr") || e.contains("IW") || e.contains("halt")).count();
            let n = h.0.bus.evt_log.len();
            println!("f{} events={} sample={:?}", f, n, h.0.bus.evt_log.iter().take(5).collect::<Vec<_>>());
        }
    }
}
