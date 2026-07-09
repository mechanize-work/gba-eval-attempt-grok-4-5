fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..130u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if (105..=120).contains(&f) {
            let b = &h.0.bus;
            println!(
                "f{} TM0={:04X}/{:04X}c{:04X} TM1={:04X}/{:04X}c{:04X} fifoA={} fifoB={} DM1src={:08X} DM2src={:08X} DM1cnt={:04X} DM2cnt={:04X} H={:04X} BIAS={:04X} samp_accum related cps={}",
                f,
                b.tm_counter[0], b.tm_reload[0], b.tm_ctrl[0],
                b.tm_counter[1], b.tm_reload[1], b.tm_ctrl[1],
                b.apu.fifo_a_len(), b.apu.fifo_b_len(),
                b.dma_src[1], b.dma_src[2],
                b.dma_ctrl[1], b.dma_ctrl[2],
                b.apu.snd_h(), b.apu.snd_bias(),
                b.apu.sample_rate_hz(),
            );
        }
    }
}
