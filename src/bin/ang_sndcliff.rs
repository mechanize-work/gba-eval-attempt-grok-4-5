fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    for f in 0..420u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let a = gba_emu::gba_take_audio(&mut h);
        if f >= 340 && f <= 410 {
            let b = &h.0.bus;
            let mut mx=0i32; let mut ss=0f64;
            for &s in &a { mx=mx.max((s as i32).abs()); ss+=(s as f64)*(s as f64); }
            println!(
                "f{} pairs={} max={} rms={:.1} H={:04X} X={:04X} bias={:04X} fifoA={}/{} fifoB={}/{} d1={:08X}/{:04X} d2={:08X}/{:04X} IME={} IE={:04X}",
                f, a.len()/2, mx, (ss/a.len().max(1) as f64).sqrt(),
                b.apu.snd_h(), b.apu.snd_x(), b.apu.snd_bias(),
                b.apu.fifo_a_len(), b.apu.fifo_a_samp(),
                b.apu.fifo_b_len(), b.apu.fifo_b_samp(),
                b.dma_src[1], b.dma_ctrl[1], b.dma_src[2], b.dma_ctrl[2],
                b.ime as u8, b.ie,
            );
        }
    }
}
