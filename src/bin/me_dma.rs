fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    h.0.bus.evt_enable = true;
    for f in 0..25u32 {
        h.0.bus.evt_log.clear();
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let dmas: Vec<_> = h.0.bus.evt_log.iter().filter(|s| s.starts_with("DMA")).cloned().collect();
        let pals: Vec<_> = h.0.bus.evt_log.iter().filter(|s| s.starts_with("PALw") || s.starts_with("PAL0")).cloned().collect();
        if !dmas.is_empty() || !pals.is_empty() || (11..=16).contains(&f) {
            println!("=== f{} ===", f);
            for l in dmas.iter().take(15) { println!("  {}", l); }
            if dmas.len()>15 { println!("  ...{} dmas", dmas.len()); }
            for l in pals.iter().take(20) { println!("  {}", l); }
            if pals.len()>20 { println!("  ...{} pals", pals.len()); }
        }
    }
}
