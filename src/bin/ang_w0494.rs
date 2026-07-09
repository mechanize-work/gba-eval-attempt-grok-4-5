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
    for f in 0..=780u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        if f >= 760 && f <= 780 {
            h.0.bus.trace_0494 = true;
            h.0.bus.evt_log.clear();
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 760 && f <= 780 {
            let logs: Vec<_> = h.0.bus.evt_log.iter().filter(|e| e.starts_with("W0494")).cloned().collect();
            if !logs.is_empty() {
                println!("=== f{} {} writes ===", f, logs.len());
                // unique PCs
                let mut pcs = std::collections::BTreeMap::new();
                for e in &logs {
                    let pc = e.split("pc=").nth(1).unwrap().split(' ').next().unwrap();
                    *pcs.entry(pc.to_string()).or_insert(0) += 1;
                }
                println!("  PCs: {:?}", pcs);
                for e in logs.iter().take(6) { println!("  {e}"); }
                if logs.len() > 6 {
                    println!("  ...");
                    for e in logs.iter().rev().take(3).collect::<Vec<_>>().into_iter().rev() {
                        println!("  {e}");
                    }
                }
            }
            h.0.bus.trace_0494 = false;
        }
    }
}
