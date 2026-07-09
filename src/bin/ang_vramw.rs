fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    for f in 0..692u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        let vram_before = {
            let mut hsh: u64 = 14695981039346656037;
            for &b in h.0.bus.vram.iter() {
                hsh ^= b as u64;
                hsh = hsh.wrapping_mul(1099511628211);
            }
            hsh
        };
        // count non-zero VRAM
        let nz_before = h.0.bus.vram.iter().filter(|&&b| b!=0).count();
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 675 && f <= 691 {
            let nz = h.0.bus.vram.iter().filter(|&&b| b!=0).count();
            let mut hsh: u64 = 14695981039346656037;
            for &b in h.0.bus.vram.iter() {
                hsh ^= b as u64;
                hsh = hsh.wrapping_mul(1099511628211);
            }
            let p = &h.0.bus.ppu;
            // sample a few map entries for BG2/BG3
            let sb2 = ((p.bgcnt[2] >> 8) & 0x1F) as usize * 0x800;
            let sb3 = ((p.bgcnt[3] >> 8) & 0x1F) as usize * 0x800;
            let sb0 = ((p.bgcnt[0] >> 8) & 0x1F) as usize * 0x800;
            let maps = |base: usize| {
                let mut s = String::new();
                for i in [0usize, 1, 2, 16, 32, 33] {
                    let o = base + i*2;
                    let e = h.0.bus.vram[o] as u16 | ((h.0.bus.vram[o+1] as u16)<<8);
                    s.push_str(&format!("{:04X} ", e));
                }
                s
            };
            println!(
                "f{} DISPCNT={:04X} MOS={:04X} BG2={:04X} BG3={:04X} BG0={:04X} vram_nz={}→{} hash={:016x} changed={} DMA3src={:08X} dst={:08X} cnt={:04X}",
                f, p.dispcnt, p.mosaic, p.bgcnt[2], p.bgcnt[3], p.bgcnt[0],
                nz_before, nz, hsh, hsh!=vram_before,
                h.0.bus.dma_src[3], h.0.bus.dma_dst[3], h.0.bus.dma_ctrl[3]
            );
            if hsh != vram_before || f >= 687 {
                println!("  map0:{} map2:{} map3:{}", maps(sb0), maps(sb2), maps(sb3));
            }
        }
    }
}
