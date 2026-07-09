fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..900u32 {
        gba_emu::gba_run_frame(&mut h);
        let a = gba_emu::gba_take_audio(&mut h);
        if f >= 790 && f <= 860 {
            let b = &h.0.bus;
            let mut mx = 0i32;
            let mut ss = 0f64;
            for &s in &a {
                let v = s as i32;
                mx = mx.max(v.abs());
                ss += (v as f64) * (v as f64);
            }
            let rms = (ss / a.len().max(1) as f64).sqrt();
            println!(
                "f{} pairs={} max={} rms={:.1} IME={} IE={:04X} IF={:04X} fifoA={} fifoB={} d1src={:08X} d2src={:08X} d1c={:04X} d2c={:04X} sad1={:08X} sad2={:08X} H={:04X}",
                f, a.len()/2, mx, rms,
                b.ime as u8, b.ie, b.if_,
                b.apu.fifo_a_len(), b.apu.fifo_b_len(),
                b.dma_src[1], b.dma_src[2],
                b.dma_ctrl[1], b.dma_ctrl[2],
                b.dma_sad[1], b.dma_sad[2],
                b.apu.snd_h(),
            );
        }
    }
}
