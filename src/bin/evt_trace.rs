//! Trace DISPCNT / PAL0 / DMA events around meteorain key frames.
fn main() {
    let rom = std::fs::read(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "dev-roms/meteorain.gba".into()),
    )
    .unwrap();
    let max_f: u32 = std::env::args()
        .nth(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(80);
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    h.0.bus.evt_enable = true;
    for f in 0..max_f {
        h.0.bus.evt_log.clear();
        gba_emu::gba_run_frame(&mut h);
        let interesting = (10..=15).contains(&f) || (74..=78).contains(&f) || (145..=149).contains(&f) || (160..=170).contains(&f) || f < 2;
        if interesting || !h.0.bus.evt_log.is_empty() && (f < 20 || (70..=80).contains(&f)) {
            let pal0 = h.0.bus.palette[0] as u16 | ((h.0.bus.palette[1] as u16) << 8);
            println!(
                "=== f{} DISPCNT={:04X} PAL0={:04X} events={} ===",
                f,
                gba_emu::gba_dispcnt(&h),
                pal0,
                h.0.bus.evt_log.len()
            );
            for e in &h.0.bus.evt_log {
                if e.starts_with("DISPCNT")
                    || e.starts_with("PAL0")
                    || e.starts_with("PAL_DEFER")
                    || e.starts_with("PAL_CHK")
                    || e.starts_with("TMon")
                    || e.starts_with("IRQ")
                    || e.contains("dst=050")
                {
                    println!("  {e}");
                }
            }
        }
    }
}
