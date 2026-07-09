//! Trace OAM writes and IWRAM shadow around ghost birth after A@760.
fn dump_spr(oam: &[u8], spr: usize) -> String {
    let o = spr * 8;
    let a0 = oam[o] as u16 | ((oam[o + 1] as u16) << 8);
    let a1 = oam[o + 2] as u16 | ((oam[o + 3] as u16) << 8);
    let a2 = oam[o + 4] as u16 | ((oam[o + 5] as u16) << 8);
    format!("s{spr:02} a0={a0:04X} a1={a1:04X} a2={a2:04X}")
}
fn ghost_slots(oam: &[u8]) -> Vec<usize> {
    (0..128)
        .filter(|&s| {
            let o = s * 8;
            let a0 = oam[o] as u16 | ((oam[o + 1] as u16) << 8);
            a0 == 0x0494
        })
        .collect()
}
fn count_0494(buf: &[u8]) -> usize {
    (0..128)
        .filter(|&s| {
            let o = s * 8;
            let a0 = buf[o] as u16 | ((buf[o + 1] as u16) << 8);
            a0 == 0x0494
        })
        .count()
}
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
        (450, 0x001),
        (470, 0x000),
        (550, 0x001),
        (570, 0x000),
        (650, 0x001),
        (670, 0x000),
        (760, 0x001),
        (780, 0x000),
    ];
    let mut ei = 0usize;
    let bases: [u32; 4] = [0x03001E94, 0x03000000, 0x03007E00, 0x03007F00];
    for f in 0..=780u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        let oam_before = h.0.bus.oam.clone();
        let dma_snap: Vec<_> = (0..4)
            .map(|i| {
                (
                    h.0.bus.dma_sad[i],
                    h.0.bus.dma_dad[i],
                    h.0.bus.dma_ctrl[i],
                    h.0.bus.dma_src[i],
                    h.0.bus.dma_dst[i],
                    h.0.bus.dma_count[i],
                )
            })
            .collect();
        if f >= 760 && f <= 780 {
            h.0.bus.evt_enable = true;
            h.0.bus.evt_log.clear();
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);

        if f >= 760 && f <= 780 {
            let ghosts = ghost_slots(&h.0.bus.oam);
            let mut oam_diff = 0usize;
            for i in 0..0x400 {
                if oam_before[i] != h.0.bus.oam[i] {
                    oam_diff += 1;
                }
            }
            let oam_dmas2: Vec<_> = h
                .0
                .bus
                .evt_log
                .iter()
                .filter(|e| {
                    if let Some(rest) = e.split("dst=").nth(1) {
                        rest.starts_with("07")
                    } else {
                        false
                    }
                })
                .cloned()
                .collect();

            if oam_diff > 0 || !ghosts.is_empty() || matches!(f, 760 | 764 | 765 | 779) {
                println!(
                    "=== f{} oam_diff={} ghosts={} slots={:?}",
                    f,
                    oam_diff,
                    ghosts.len(),
                    ghosts
                );
                for spr in 0..128 {
                    let o = spr * 8;
                    if oam_before[o..o + 8] != h.0.bus.oam[o..o + 8] {
                        println!("  chg {}", dump_spr(&h.0.bus.oam, spr));
                        println!(
                            "    was a0={:04X} a1={:04X} a2={:04X}",
                            oam_before[o] as u16 | ((oam_before[o + 1] as u16) << 8),
                            oam_before[o + 2] as u16 | ((oam_before[o + 3] as u16) << 8),
                            oam_before[o + 4] as u16 | ((oam_before[o + 5] as u16) << 8)
                        );
                    }
                }
                for i in 0..4 {
                    let (sad, dad, ctrl, src, dst, cnt) = (
                        h.0.bus.dma_sad[i],
                        h.0.bus.dma_dad[i],
                        h.0.bus.dma_ctrl[i],
                        h.0.bus.dma_src[i],
                        h.0.bus.dma_dst[i],
                        h.0.bus.dma_count[i],
                    );
                    let (bsad, bdad, bctrl, bsrc, bdst, bcnt) = dma_snap[i];
                    if dad >> 24 == 7
                        || bdad >> 24 == 7
                        || dst >> 24 == 7
                        || bdst >> 24 == 7
                        || sad != bsad
                        || dad != bdad
                        || ctrl != bctrl
                    {
                        println!(
                            "  DMA{i}: sad={sad:08X} dad={dad:08X} ctrl={ctrl:04X} cnt={cnt} src={src:08X} dst={dst:08X}"
                        );
                        println!(
                            "    before sad={bsad:08X} dad={bdad:08X} ctrl={bctrl:04X} cnt={bcnt} src={bsrc:08X} dst={bdst:08X}"
                        );
                    }
                }
                for e in &oam_dmas2 {
                    println!("  EVT {e}");
                }
                if oam_dmas2.is_empty() {
                    for e in h.0.bus.evt_log.iter().filter(|e| e.starts_with("DMA")).take(8) {
                        println!("  EVT {e}");
                    }
                    println!(
                        "  ({} total DMA events)",
                        h.0.bus.evt_log.iter().filter(|e| e.starts_with("DMA")).count()
                    );
                }
                for &base in &bases {
                    let mut sh = [0u8; 0x400];
                    for i in 0..0x400 {
                        sh[i] = h.0.bus.read8(base + i as u32);
                    }
                    let ng = count_0494(&sh);
                    let mut active = 0;
                    for s in 0..128 {
                        let o = s * 8;
                        let a0 = sh[o] as u16 | ((sh[o + 1] as u16) << 8);
                        let dis = (a0 & 0x0300) == 0x0200;
                        if !dis && a0 != 0 {
                            active += 1;
                        }
                    }
                    println!("  IWRAM@{base:08X}: 0494_count={ng} activeish={active}");
                    if ng > 0 {
                        for s in 0..128 {
                            let o = s * 8;
                            let a0 = sh[o] as u16 | ((sh[o + 1] as u16) << 8);
                            if a0 == 0x0494 {
                                println!("    {}", dump_spr(&sh, s));
                            }
                        }
                    }
                }
                let mut hits = 0;
                for addr in (0x03000000u32..0x03008000).step_by(2) {
                    let v = h.0.bus.read16(addr);
                    if v == 0x0494 {
                        let a1 = h.0.bus.read16(addr + 2);
                        let a2 = h.0.bus.read16(addr + 4);
                        if hits < 12 {
                            println!("  IWRAM hit 0494 @{addr:08X} a1={a1:04X} a2={a2:04X}");
                        }
                        hits += 1;
                    }
                }
                println!("  total IWRAM 0494 halfwords: {hits}");
                let mut eh = 0;
                for addr in (0x02000000u32..0x02040000).step_by(2) {
                    let v = h.0.bus.read16(addr);
                    if v == 0x0494 {
                        let a1 = h.0.bus.read16(addr + 2);
                        if (a1 & 0xC000) != 0 || a1 == 0xEA00 || (a1 & 0x01FF) < 240 {
                            if eh < 8 {
                                println!("  EWRAM hit 0494 @{addr:08X} a1={a1:04X}");
                            }
                            eh += 1;
                        }
                    }
                }
                println!("  EWRAM plausible 0494: {eh}");
            }
            h.0.bus.evt_enable = false;
        }
    }
}
