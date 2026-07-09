fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    h.0.bus.evt_enable = true;
    for f in 0..200u32 {
        h.0.bus.evt_log.clear();
        gba_emu::gba_run_frame(&mut h);
        if f >= 160 && f <= 175 {
            let pal0 = h.0.bus.palette[0] as u16 | ((h.0.bus.palette[1] as u16) << 8);
            // sample a few palette entries used by logo
            let mut pals = Vec::new();
            for i in 0..16 {
                let v = h.0.bus.palette[i*2] as u16 | ((h.0.bus.palette[i*2+1] as u16)<<8);
                pals.push(format!("{:04X}", v));
            }
            let pal_writes: Vec<_> = h.0.bus.evt_log.iter().filter(|e| e.starts_with("PAL") || e.contains("dst=050")).cloned().collect();
            let dma: Vec<_> = h.0.bus.evt_log.iter().filter(|e| e.contains("DMA") || e.contains("dst=")).take(20).cloned().collect();
            println!("=== f{} pal0={:04X} pals=[{}] pal_evts={} ===", f, pal0, pals.join(","), pal_writes.len());
            for e in pal_writes.iter().take(30) { println!("  {e}"); }
            // count PAL0 changes
            let n_pal0 = h.0.bus.evt_log.iter().filter(|e| e.starts_with("PAL0")).count();
            let n_all_pal = h.0.bus.evt_log.iter().filter(|e| e.contains("PAL") || e.contains("050")).count();
            println!("  n_pal0={} n_palish={} total_evt={}", n_pal0, n_all_pal, h.0.bus.evt_log.len());
            // print first few non-filtered events
            for e in h.0.bus.evt_log.iter().take(15) { println!("  EVT {e}"); }
            let _ = dma;
        }
    }
}
