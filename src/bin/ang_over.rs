fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32, u16)> = vec![
        (150, 0x008),
        (170, 0x000),
        (250, 0x001),
        (270, 0x000),
        (350, 0x001),
        (370, 0x000),
    ];
    let mut ei = 0usize;
    for f in 0..=385u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        if f == 182 || f == 383 || f == 382 {
            let b = &h.0.bus;
            println!("=== pre f{} cyc={} ===", f, b.cycles);
            for ch in 0..4 {
                println!(
                    "  DMA{} sad={:08X} dad={:08X} cnt={:04X} ctrl={:04X} src={:08X} dst={:08X} count={}",
                    ch,
                    b.dma_sad[ch],
                    b.dma_dad[ch],
                    b.dma_cnt[ch],
                    b.dma_ctrl[ch],
                    b.dma_src[ch],
                    b.dma_dst[ch],
                    b.dma_count[ch]
                );
            }
            for t in 0..4 {
                println!(
                    "  TM{} reload={:04X} ctrl={:04X} cnt={:04X} sub={}",
                    t, b.tm_reload[t], b.tm_ctrl[t], b.tm_counter[t], b.tm_sub[t]
                );
            }
            println!(
                "  IME={} IE={:04X} IF={:04X} halt={} iwmask={:04X}",
                b.ime as u8, b.ie, b.if_, b.halt as u8, b.intr_wait_mask
            );
            println!(
                "  PC={:08X} CPSR={:08X} halted={}",
                h.0.cpu.r[15],
                h.0.cpu.cpsr,
                h.0.cpu.halted as u8
            );
            println!(
                "  DISPCNT={:04X} DISPSTAT={:04X} WAITCNT={:04X}",
                b.ppu.dispcnt, b.ppu.dispstat_w, b.waitcnt
            );
        }
        let c0 = h.0.bus.cycles;
        let d0 = h.0.bus.dma_cycles;
        gba_emu::gba_run_frame(&mut h);
        let c1 = h.0.bus.cycles;
        let d1 = h.0.bus.dma_cycles;
        let a = gba_emu::gba_take_audio(&mut h);
        let delta = c1 - c0;
        if f == 182 || f == 383 || f == 382 || f == 384 || delta > 281000 {
            let b = &h.0.bus;
            println!(
                "=== post f{} delta={} dma_cyc_delta={} pairs={} ===",
                f,
                delta,
                d1.wrapping_sub(d0),
                a.len() / 2
            );
            for ch in 0..4 {
                println!(
                    "  DMA{} sad={:08X} dad={:08X} cnt={:04X} ctrl={:04X} src={:08X} count={}",
                    ch,
                    b.dma_sad[ch],
                    b.dma_dad[ch],
                    b.dma_cnt[ch],
                    b.dma_ctrl[ch],
                    b.dma_src[ch],
                    b.dma_count[ch]
                );
            }
            println!(
                "  PC={:08X} CPSR={:08X} halted={} IME={} IE={:04X} IF={:04X} iwmask={:04X}",
                h.0.cpu.r[15],
                h.0.cpu.cpsr,
                h.0.cpu.halted as u8,
                b.ime as u8,
                b.ie,
                b.if_,
                b.intr_wait_mask
            );
        }
    }
}
