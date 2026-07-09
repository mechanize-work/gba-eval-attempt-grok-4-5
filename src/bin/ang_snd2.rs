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
        let c0 = h.0.bus.cycles;
        gba_emu::gba_run_frame(&mut h);
        let a = gba_emu::gba_take_audio(&mut h);
        let d = h.0.bus.cycles - c0;
        if f >= 680 && f <= 700 {
            let b = &h.0.bus;
            let mut mx=0i32;
            for &s in &a { mx=mx.max((s as i32).abs()); }
            println!(
                "f{} dCyc={} pairs={} max={} H={:04X} fa={}/{} MOS={:04X} DMA3={:04X} IME={} IE={:04X}",
                f, d, a.len()/2, mx, b.apu.snd_h(),
                b.apu.fifo_a_len(), b.apu.fifo_a_samp(),
                b.ppu.mosaic, b.dma_ctrl[3], b.ime as u8, b.ie
            );
        }
    }
}
