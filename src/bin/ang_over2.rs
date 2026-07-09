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
    let mut extra = 0i64;
    let mut total_pairs = 0u64;
    for f in 0..700u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        let c0 = h.0.bus.cycles;
        gba_emu::gba_run_frame(&mut h);
        let d = (h.0.bus.cycles - c0) as i64;
        let a = gba_emu::gba_take_audio(&mut h);
        let p = a.len() / 2;
        total_pairs += p as u64;
        let ex = d - 280896;
        if ex != 0 {
            extra += ex;
            println!(
                "f{} delta={} extra={} cum_extra={} pairs={} PC={:08X} DMA3ctrl={:04X} sad={:08X} dad={:08X}",
                f, d, ex, extra, p,
                h.0.cpu.r[15],
                h.0.bus.dma_ctrl[3],
                h.0.bus.dma_sad[3],
                h.0.bus.dma_dad[3]
            );
        }
    }
    println!("total_pairs={} cum_extra_cyc={} ~extra_samp={}", total_pairs, extra, extra / 512);
}
