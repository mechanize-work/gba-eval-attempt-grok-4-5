fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    // instrument via polling each frame: count how many DMA src advances
    let mut prev_s1 = 0u32;
    let mut prev_s2 = 0u32;
    for f in 0..900u32 {
        let s1b = h.0.bus.dma_src[1];
        let s2b = h.0.bus.dma_src[2];
        gba_emu::gba_run_frame(&mut h);
        let a = gba_emu::gba_take_audio(&mut h);
        let s1 = h.0.bus.dma_src[1];
        let s2 = h.0.bus.dma_src[2];
        let d1 = s1.wrapping_sub(s1b);
        let d2 = s2.wrapping_sub(s2b);
        // detect SAD reprogram (big jump or decrease that's not -something small)
        let reprogram = d1 > 0x1000 || d2 > 0x1000 || (s1 < s1b && d1 > 0x100) || (s2 < s2b && d2 > 0x100);
        if f >= 800 && f <= 830 || reprogram && f > 100 {
            let mut maxl=0i32; let mut maxr=0i32; let mut md=0i32;
            for i in (0..a.len()).step_by(2) {
                let l=a[i] as i32; let r=a[i+1] as i32;
                maxl=maxl.max(l.abs()); maxr=maxr.max(r.abs()); md=md.max((l-r).abs());
            }
            // bytes consumed this frame = d1 if sequential
            println!(
                "f{} d1={:5} d2={:5} src1={:08X} src2={:08X} As={} Bs={} lenA={} lenB={} maxL={} maxR={} md={} H={:04X} dad1={:08X} dad2={:08X}",
                f, d1 as i32, d2 as i32, s1, s2,
                h.0.bus.apu.fifo_a_samp(), h.0.bus.apu.fifo_b_samp(),
                h.0.bus.apu.fifo_a_len(), h.0.bus.apu.fifo_b_len(),
                maxl, maxr, md, h.0.bus.apu.snd_h(),
                h.0.bus.dma_dad[1], h.0.bus.dma_dad[2]
            );
        }
        prev_s1 = s1; prev_s2 = s2;
        let _ = (prev_s1, prev_s2);
    }
}
