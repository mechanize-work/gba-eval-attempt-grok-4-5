fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    h.0.bus.evt_enable = true;
    for f in 0..90u32 {
        h.0.bus.evt_log.clear();
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let pal0 = u16::from_le_bytes([h.0.bus.palette[0], h.0.bus.palette[1]]);
        let logs: Vec<_> = h.0.bus.evt_log.iter().filter(|s| s.starts_with("PAL0")).cloned().collect();
        if !logs.is_empty() || matches!(f, 10|11|12|13|14|15|20|50|70|79|80) {
            println!("=== f{} pal0_end={:04X} dispcnt={:04X} clear_pend={} ===",
                f, pal0, h.0.bus.ppu.dispcnt, h.0.bus.pal_clear_pending as u8);
            for l in logs.iter().take(20) {
                println!("  {}", l);
            }
            if logs.len() > 20 { println!("  ... +{} more", logs.len()-20); }
        }
    }
}
