fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    // run to f12 start
    for _ in 0..12u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    // Now single-step-ish by running partial - use many small cycle runs
    // Actually just run f12 with evt and also track if main loop PCs after palette
    h.0.bus.evt_enable = true;
    h.0.bus.evt_log.clear();
    gba_emu::gba_run_frame(&mut h);
    let _ = gba_emu::gba_take_audio(&mut h);
    println!("f12 done, log entries {}", h.0.bus.evt_log.len());
    for l in h.0.bus.evt_log.iter().filter(|s| s.starts_with("PALw") || s.starts_with("DISPCNT") || s.starts_with("DMA")) {
        println!("  {}", l);
    }
    // dump IWRAM region that might be game state - look for 0x0800 words
    let iw = &h.0.bus.iwram;
    let mut c0800=0;
    for i in (0..iw.len()-1).step_by(2) {
        let v=u16::from_le_bytes([iw[i],iw[i+1]]);
        if v==0x0800 { c0800+=1; }
    }
    println!("IWRAM halfwords==0x0800: {}", c0800);
    let ew = &h.0.bus.ewram;
    let mut c0800e=0;
    let mut samples=Vec::new();
    for i in (0..ew.len()-1).step_by(2) {
        let v=u16::from_le_bytes([ew[i],ew[i+1]]);
        if v==0x0800 {
            c0800e+=1;
            if samples.len()<5 { samples.push(i); }
        }
    }
    println!("EWRAM halfwords==0x0800: {} samples_off={:?}", c0800e, samples);
}
