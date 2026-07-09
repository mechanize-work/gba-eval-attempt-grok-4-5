fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    for f in 0..=690u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    // Enable IO event logging for f691
    h.0.bus.evt_enable = true;
    h.0.bus.evt_log.clear();
    h.0.bus.trace_io_bld = true;
    gba_emu::gba_run_frame(&mut h);
    let _ = gba_emu::gba_take_audio(&mut h);
    println!("total events {}", h.0.bus.evt_log.len());
    for e in &h.0.bus.evt_log {
        if e.contains("MOS") || e.contains("BGCNT") || e.contains("DISP") || e.contains("BLD") || e.contains("HOFS") || e.contains("VOFS") {
            println!("{e}");
        }
    }
    // Also print any event with vc<160
    let mut n=0;
    for e in &h.0.bus.evt_log {
        if e.contains("vc=") {
            let vc: u32 = e.split("vc=").nth(1).and_then(|s| s.split(|c: char| !c.is_ascii_digit()).next()).unwrap_or("999").parse().unwrap_or(999);
            if vc < 160 { println!("VIS {e}"); n+=1; if n>50 { break; } }
        }
    }
    println!("visible-line IO events (shown up to 50): {n}");
}
