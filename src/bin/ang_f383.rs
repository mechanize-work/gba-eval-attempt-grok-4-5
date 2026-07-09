fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    for f in 0..=390u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        let c0 = h.0.bus.cycles;
        let ttc0 = h.0.bus.timer_tick_cycles;
        gba_emu::gba_run_frame(&mut h);
        let a = gba_emu::gba_take_audio(&mut h);
        let c1 = h.0.bus.cycles;
        let ttc1 = h.0.bus.timer_tick_cycles;
        if (a.len()/2) > 560 || (f >= 380 && f <= 385) {
            println!(
                "f{} cyc_delta={} timer_ticks={} pairs={} expected_samp~{}",
                f, c1-c0, ttc1-ttc0, a.len()/2, (c1-c0)/512
            );
        }
    }
}
