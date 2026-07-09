fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..10u32 {
        let c0 = gba_emu::gba_cycles(&h);
        let t0 = gba_emu::gba_timer_tick_cycles(&h);
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let c1 = gba_emu::gba_cycles(&h);
        let t1 = gba_emu::gba_timer_tick_cycles(&h);
        println!(
            "f{f} wall={} timer_ticks={} gap={}",
            c1 - c0,
            t1 - t0,
            (c1 - c0) as i64 - (t1 - t0) as i64
        );
    }
}
