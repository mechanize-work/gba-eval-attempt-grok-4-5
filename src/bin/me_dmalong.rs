fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    h.0.bus.evt_enable = true;
    for f in 0..120u32 {
        h.0.bus.evt_log.clear();
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let pals: Vec<_> = h.0.bus.evt_log.iter().filter(|s| s.starts_with("PALw")).cloned().collect();
        if !pals.is_empty() {
            println!("=== f{} n={} first={} last={} ===", f, pals.len(), pals[0], pals[pals.len()-1]);
            // any pal0?
            for l in pals.iter().filter(|s| s.contains("o=0 ") || s.contains("->0800")) {
                println!("  {}", l);
            }
        }
    }
}
