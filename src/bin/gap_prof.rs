//! Profile ROM regions between TMon and PAL0 on meteorain f12.
use std::collections::HashMap;

fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for _ in 0..12 {
        gba_emu::gba_run_frame(&mut h);
    }
    // Instrument via evt + sampling PC each instr is hard without full runner.
    // Instead: enable evt and also count charge regions by monkeypatching via
    // running frame with evt, report.
    h.0.bus.evt_enable = true;
    h.0.bus.evt_log.clear();
    gba_emu::gba_run_frame(&mut h);
    for e in &h.0.bus.evt_log {
        if e.starts_with("DISPCNT") || e.starts_with("PAL0") || e.starts_with("TMon") {
            println!("{e}");
        }
    }
    // Report palette and dispcnt
    println!(
        "end DISPCNT={:04X} PAL0={:04X}",
        h.0.bus.ppu.dispcnt,
        h.0.bus.palette[0] as u16 | ((h.0.bus.palette[1] as u16) << 8)
    );

    // Second pass: use mem_prof style - step with internal run is not available.
    // Count instruction PCs by re-running with a custom loop matching run_frame
    // is too heavy. Instead dump ROM code around likely sites.
    let mut hist: HashMap<u32, u64> = HashMap::new();
    // Re-run from scratch, hook by checking cycles window
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for _ in 0..11 {
        gba_emu::gba_run_frame(&mut h);
    }
    // Manually run f12-like with PC histogram using exported step - incomplete PPU.
    // Use gba_run_frame only and accept we need another approach.
    println!("(use write_trace approach)");
}
