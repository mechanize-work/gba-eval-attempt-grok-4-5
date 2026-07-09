fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32, u16)> = vec![
        (150, 0x008), (170, 0x000), (250, 0x001), (270, 0x000),
        (350, 0x001), (370, 0x000), (450, 0x001), (470, 0x000),
        (550, 0x001), (570, 0x000), (650, 0x001), (670, 0x000),
    ];
    let mut ei = 0usize;
    for f in 0..=740u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if (f >= 685 && f <= 700) || f == 735 || f == 740 {
            let p = &h.0.bus.ppu;
            println!(
                "f{} DISPCNT={:04X} MOS={:04X} BG0={:04X} BG1={:04X} BG2={:04X} BG3={:04X} BLDCNT={:04X} BLDY={:04X}",
                f, p.dispcnt, p.mosaic, p.bgcnt[0], p.bgcnt[1], p.bgcnt[2], p.bgcnt[3],
                p.bldcnt, p.bldy
            );
        }
    }
}
