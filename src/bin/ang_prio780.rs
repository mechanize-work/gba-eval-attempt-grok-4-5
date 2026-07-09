fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32, u16)> = vec![
        (150, 0x008), (170, 0x000), (250, 0x001), (270, 0x000),
        (350, 0x001), (370, 0x000), (450, 0x001), (470, 0x000),
        (550, 0x001), (570, 0x000), (650, 0x001), (670, 0x000),
        (760, 0x001), (780, 0x000),
    ];
    let mut ei = 0usize;
    for f in 0..=780u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    let p = &h.0.bus.ppu;
    println!("DISPCNT={:04X}", p.dispcnt);
    for i in 0..4 {
        println!("BG{} cnt={:04X} prio={} mos={} hofs={} vofs={}",
            i, p.bgcnt[i], p.bgcnt[i]&3, (p.bgcnt[i]&0x40)!=0, p.bghofs[i], p.bgvofs[i]);
    }
    println!("BLDCNT={:04X} BLDALPHA={:04X} BLDY={:04X}", p.bldcnt, p.bldalpha, p.bldy);
    println!("WININ={:04X} WINOUT={:04X} WIN0H={:04X} WIN0V={:04X}", p.winin, p.winout, p.winh[0], p.winv[0]);
}
