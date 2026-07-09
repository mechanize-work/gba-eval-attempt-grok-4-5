// Count SWIs and approx work during f806-807 by watching halt/IME
fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..806u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    // Instrument: enable evt log if available
    h.0.bus.evt_enable = true;
    h.0.bus.evt_log.clear();
    for f in 806..=808u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        println!("=== f{} events {} ===", f, h.0.bus.evt_log.len());
        for e in h.0.bus.evt_log.drain(..) {
            if e.contains("IRQ") || e.contains("SWI") || e.contains("IME") || e.contains("WAIT") {
                println!("  {}", e);
            }
        }
        // print last few of all
    }
}
