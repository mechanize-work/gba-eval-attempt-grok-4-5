fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    h.0.bus.evt_enable = true;
    for f in 0..30u32 {
        h.0.bus.evt_log.clear();
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let logs = h.0.bus.evt_log.clone();
        if !logs.is_empty() || (10..=20).contains(&f) {
            println!("=== f{} waitcnt={:04X} boot_frames~{} pal0={:04X} ===",
                f, h.0.bus.waitcnt,
                h.0.bus.boot_phase_cycles / 280896,
                u16::from_le_bytes([h.0.bus.palette[0], h.0.bus.palette[1]]));
            for l in logs.iter().take(30) {
                println!("  {}", l);
            }
            if logs.len()>30 { println!("  ...{}", logs.len()); }
        }
    }
}
