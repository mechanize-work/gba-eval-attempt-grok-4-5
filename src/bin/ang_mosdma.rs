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
        let dmas_before: Vec<_> = (0..4).map(|i| {
            let d = &h.0.bus.dma[i];
            (d.sad, d.dad, d.cnt_l, d.cnt_h)
        }).collect();
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 685 && f <= 740 {
            let dmas: Vec<_> = (0..4).map(|i| {
                let d = &h.0.bus.dma[i];
                format!("DMA{}={:08X}->{:08X} n={} ctl={:04X}", i, d.sad, d.dad, d.cnt_l, d.cnt_h)
            }).collect();
            let p = &h.0.bus.ppu;
            // scroll
            println!(
                "f{} MOS={:04X} DISPCNT={:04X} hofs={}/{}/{}/{} vofs={}/{}/{}/{} {}",
                f, p.mosaic, p.dispcnt,
                p.bghofs[0], p.bghofs[1], p.bghofs[2], p.bghofs[3],
                p.bgvofs[0], p.bgvofs[1], p.bgvofs[2], p.bgvofs[3],
                dmas.join(" | ")
            );
        }
    }
}
