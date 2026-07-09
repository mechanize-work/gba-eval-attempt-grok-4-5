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
    let lo = 0x03001E94u32;
    let hi = 0x03002294u32;
    for f in 0..=770u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        if f == 765 {
            // dump first few sprite a0 before
            print!("f765 BEFORE a0:");
            for s in 0..20u32 {
                let o = ((lo + s*8) & 0x7FFF) as usize;
                let a0 = h.0.bus.iwram[o] as u16 | ((h.0.bus.iwram[o+1] as u16)<<8);
                print!(" {:04X}", a0);
            }
            println!();
            h.0.bus.trace_shadow = true;
            h.0.bus.trace_lo = lo;
            h.0.bus.trace_hi = hi;
            h.0.bus.trace_0494 = true;
            h.0.bus.evt_log.clear();
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f == 765 {
            print!("f765 AFTER  a0:");
            for s in 0..20u32 {
                let o = ((lo + s*8) & 0x7FFF) as usize;
                let a0 = h.0.bus.iwram[o] as u16 | ((h.0.bus.iwram[o+1] as u16)<<8);
                print!(" {:04X}", a0);
            }
            println!();
            let wsh: Vec<_> = h.0.bus.evt_log.iter().filter(|e| e.starts_with("WSH")).cloned().collect();
            let w8: Vec<_> = h.0.bus.evt_log.iter().filter(|e| e.starts_with("WSH8")).cloned().collect();
            let w0494: Vec<_> = h.0.bus.evt_log.iter().filter(|e| e.starts_with("W0494")).cloned().collect();
            println!("WSH={} WSH8={} W0494={}", wsh.len(), w8.len(), w0494.len());
            // unique addrs for 0494 values
            for e in wsh.iter().filter(|e| e.contains("v=0494")) {
                println!("  {e}");
            }
            // sample of all WSH
            let mut pcs = std::collections::BTreeMap::new();
            for e in &wsh {
                let pc = e.split("pc=").nth(1).unwrap().split(' ').next().unwrap().to_string();
                *pcs.entry(pc).or_insert(0) += 1;
            }
            let mut v: Vec<_> = pcs.into_iter().collect();
            v.sort_by_key(|(_,c)| std::cmp::Reverse(*c));
            println!("top PCs:");
            for (pc,c) in v.into_iter().take(15) {
                println!("  {pc} x{c}");
            }
            // first 20 and any with 0494/EA00/04A3
            println!("first 15 WSH:");
            for e in wsh.iter().take(15) { println!("  {e}"); }
            println!("ghost-related WSH:");
            for e in wsh.iter().filter(|e| e.contains("v=0494")||e.contains("v=EA00")||e.contains("v=04A3")).take(40) {
                println!("  {e}");
            }
            for e in &w0494 { println!("  {e}"); }
            for e in w8.iter().take(10) { println!("  {e}"); }
            h.0.bus.trace_shadow = false;
        }
    }
}
