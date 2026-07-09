fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    for f in 0..=700u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        if f >= 688 && f <= 695 {
            h.0.bus.evt_enable = true;
            h.0.bus.evt_log.clear();
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 688 && f <= 695 {
            let vram_w: Vec<_> = h.0.bus.evt_log.iter().filter(|s| s.contains("VRAM") || s.contains("DMA") || s.contains("PAL")).cloned().collect();
            println!("f{} events={} sample: {:?}", f, vram_w.len(), vram_w.iter().take(8).collect::<Vec<_>>());
            h.0.bus.evt_enable = false;
        }
    }
}
