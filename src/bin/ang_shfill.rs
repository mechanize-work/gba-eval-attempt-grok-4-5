fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
        (760,0x001),(761,0x000),
    ];
    let mut ei=0usize;
    // OAM shadow + a bit of surrounding object pool
    let lo = 0x03001E94u32;
    let hi = 0x03002294u32;
    for f in 0..=780u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        // Count 0494 in shadow before
        let before = {
            let mut n=0;
            for s in 0..128u32 {
                let a0 = h.0.bus.iwram[((lo + s*8) & 0x7FFF) as usize] as u16
                    | ((h.0.bus.iwram[((lo + s*8 + 1) & 0x7FFF) as usize] as u16) << 8);
                if a0 == 0x0494 { n+=1; }
            }
            n
        };
        if f >= 760 && f <= 780 {
            h.0.bus.trace_shadow = true;
            h.0.bus.trace_lo = lo;
            h.0.bus.trace_hi = hi;
            h.0.bus.trace_0494 = true;
            h.0.bus.evt_log.clear();
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 760 && f <= 780 {
            let after = {
                let mut n=0;
                for s in 0..128u32 {
                    let a0 = h.0.bus.iwram[((lo + s*8) & 0x7FFF) as usize] as u16
                        | ((h.0.bus.iwram[((lo + s*8 + 1) & 0x7FFF) as usize] as u16) << 8);
                    if a0 == 0x0494 { n+=1; }
                }
                n
            };
            let wsh: Vec<_> = h.0.bus.evt_log.iter().filter(|e| e.starts_with("WSH")).cloned().collect();
            let w0494: Vec<_> = h.0.bus.evt_log.iter().filter(|e| e.starts_with("W0494")).cloned().collect();
            if before != after || !w0494.is_empty() || (f>=764 && f<=772) {
                println!("=== f{} shadow0494 {}->{} wsh={} w0494={} ===", f, before, after, wsh.len(), w0494.len());
                // summarize WSH by PC
                let mut pcs = std::collections::BTreeMap::new();
                for e in &wsh {
                    let pc = e.split("pc=").nth(1).unwrap().split(' ').next().unwrap().to_string();
                    *pcs.entry(pc).or_insert(0) += 1;
                }
                if !pcs.is_empty() {
                    println!("  WSH PCs (top):");
                    let mut v: Vec<_> = pcs.into_iter().collect();
                    v.sort_by_key(|(_,c)| -*c);
                    for (pc,c) in v.into_iter().take(12) {
                        println!("    {pc} x{c}");
                    }
                }
                // any write of 0494 or EA00 or 04A3 to shadow
                for e in wsh.iter().filter(|e| e.contains("v=0494") || e.contains("v=EA00") || e.contains("v=04A3")).take(30) {
                    println!("  ghosty {e}");
                }
                for e in &w0494 { println!("  {e}"); }
            }
            h.0.bus.trace_shadow = false;
            h.0.bus.trace_0494 = false;
        }
    }
}
