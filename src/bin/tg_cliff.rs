fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..830u32 {
        gba_emu::gba_run_frame(&mut h);
        let a = gba_emu::gba_take_audio(&mut h);
        if f >= 800 && f <= 825 {
            let b = &h.0.bus;
            let mut mx = 0i32;
            for &s in &a { mx = mx.max((s as i32).abs()); }
            println!(
                "f{} pairs={} max={} IME={} IE={:04X} IF={:04X} H={:04X} X={:04X} d1={:04X} d2={:04X} fa={}/{} fb={}/{} PC={:08X}",
                f, a.len()/2, mx, b.ime as u8, b.ie, b.if_,
                b.apu.snd_h(), b.apu.snd_x(),
                b.dma_ctrl[1], b.dma_ctrl[2],
                b.apu.fifo_a_len(), b.apu.fifo_a_samp(),
                b.apu.fifo_b_len(), b.apu.fifo_b_samp(),
                h.0.cpu.r[15],
            );
        }
    }
}
