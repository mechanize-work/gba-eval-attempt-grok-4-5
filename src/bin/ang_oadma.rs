fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32, u16)> = vec![
        (150, 0x008), (170, 0x000), (250, 0x001), (270, 0x000),
        (350, 0x001), (370, 0x000), (450, 0x001), (470, 0x000),
        (550, 0x001), (570, 0x000), (650, 0x001), (670, 0x000),
        (760, 0x001), (780, 0x000),
    ];
    let mut ei = 0usize;
    for f in 0..=780u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        // snapshot OAM before
        let oam_before = h.0.bus.oam.clone();
        let dma_before: Vec<_> = (0..4).map(|i| {
            (h.0.bus.dma_sad[i], h.0.bus.dma_dad[i], h.0.bus.dma_ctrl[i], h.0.bus.dma_count[i])
        }).collect();
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 770 && f <= 780 {
            let mut ndiff=0;
            for i in 0..oam_before.len() {
                if oam_before[i] != h.0.bus.oam[i] { ndiff+=1; }
            }
            if ndiff > 0 {
                println!("f{} OAM changed {} bytes", f, ndiff);
                // show first changed sprite
                for spr in 0..128 {
                    let o=spr*8;
                    if oam_before[o..o+8] != h.0.bus.oam[o..o+8] {
                        println!("  spr{} {:02x?} -> {:02x?}", spr, &oam_before[o..o+8], &h.0.bus.oam[o..o+8]);
                    }
                }
            }
            // DMA registers pointing at OAM?
            for i in 0..4 {
                let dad = h.0.bus.dma_dad[i];
                let sad = h.0.bus.dma_sad[i];
                let ctrl = h.0.bus.dma_ctrl[i];
                if (dad & 0x0F000000) == 0x07000000 || (dma_before[i].1 & 0x0F000000) == 0x07000000 {
                    println!("  DMA{} sad={:08X} dad={:08X} ctrl={:04X} (before dad={:08X})",
                        i, sad, dad, ctrl, dma_before[i].1);
                }
            }
        }
    }
}
