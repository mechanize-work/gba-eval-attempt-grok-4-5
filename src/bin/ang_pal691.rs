fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32, u16)> = vec![
        (150, 0x008), (170, 0x000), (250, 0x001), (270, 0x000),
        (350, 0x001), (370, 0x000), (450, 0x001), (470, 0x000),
        (550, 0x001), (570, 0x000), (650, 0x001), (670, 0x000),
    ];
    let mut ei = 0usize;
    for f in 0..=691u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    let pal = &h.0.bus.palette;
    fn exp(c: u16) -> (u8,u8,u8) {
        let r = (c & 31) as u8;
        let g = ((c >> 5) & 31) as u8;
        let b = ((c >> 10) & 31) as u8;
        ((r<<3)|(r>>2), (g<<3)|(g>>2), (b<<3)|(b>>2))
    }
    let targets = [
        (198u8,181,132), (107,74,49), (90,49,16), (74,33,0),
        (82,107,115), (99,140,140), (16,33,33), (107,82,57),
    ];
    println!("palette entries matching targets:");
    for i in 0..256 {
        let c = pal[i*2] as u16 | ((pal[i*2+1] as u16) << 8);
        let e = exp(c);
        for t in &targets {
            if e == *t {
                println!("  pal[{}] raw={:04X} rgb={:?}", i, c, e);
            }
        }
    }
    // print all unique expanded colors in BG pal
    let mut set = std::collections::BTreeSet::new();
    for i in 0..256 {
        let c = pal[i*2] as u16 | ((pal[i*2+1] as u16) << 8);
        set.insert(exp(c));
    }
    println!("total unique pal colors: {}", set.len());
    for t in &targets {
        println!("  {:?} in pal? {}", t, set.contains(t));
    }

    // BG2/BG3 scroll and map bases
    let p = &h.0.bus.ppu;
    println!("BG2 cnt={:04X} hofs={} vofs={}", p.bgcnt[2], p.bghofs[2], p.bgvofs[2]);
    println!("BG3 cnt={:04X} hofs={} vofs={}", p.bgcnt[3], p.bghofs[3], p.bgvofs[3]);
    // Screen base BG3: (1C42>>8)&1F = 0x1C = 28 → 0xE000
    // Char base: (1C42>>2)&3 = 0 → 0
    // 256col? bit7 = 0 → 16col
    // mosaic bit6 = 1
    // prio = 2

    // Dump BG3 map entries that would be sampled at screen positions with diffs
    let vram = &h.0.bus.vram;
    let screen_base = 28 * 0x800;
    let char_base = 0u32;
    println!("BG3 screen_base={:X}", screen_base);
    // For screen (16,45) with mos: sample (15,45) for H15 or (16,45) for H16
    for (sx, sy) in [(15i32,45i32),(16,45),(0,45),(80,45),(82,45)] {
        let hofs = p.bghofs[3] as i32;
        let vofs = p.bgvofs[3] as i32;
        let mx = (sx + hofs) as u32;
        let my = (sy + vofs) as u32;
        let tx = (mx / 8) % 32;
        let ty = (my / 8) % 32;
        let fx = mx % 8;
        let fy = my % 8;
        let off = screen_base as usize + ((ty * 32 + tx) * 2) as usize;
        let entry = vram[off] as u16 | ((vram[off+1] as u16)<<8);
        let tile = (entry & 0x3FF) as u32;
        let palb = (entry >> 12) & 0xF;
        let flip_h = entry & 0x400 != 0;
        let flip_v = entry & 0x800 != 0;
        let fx = if flip_h { 7 - fx } else { fx };
        let fy = if flip_v { 7 - fy } else { fy };
        let toff = (char_base + tile * 32 + fy * 4 + fx / 2) as usize;
        let b = vram[toff];
        let idx = if fx & 1 != 0 { b >> 4 } else { b & 0xF };
        let pi = (palb as usize) * 16 + idx as usize;
        let c = pal[pi*2] as u16 | ((pal[pi*2+1] as u16)<<8);
        println!(
            "  screen({},{}) map=({},{}) entry={:04X} tile={} pal={} idx={} col={:?} raw={:04X}",
            sx, sy, tx, ty, entry, tile, palb, idx, exp(c), c
        );
    }

    // Same for BG2
    let screen_base2 = ((p.bgcnt[2] >> 8) & 0x1F) as usize * 0x800;
    let char_base2 = ((p.bgcnt[2] >> 2) & 3) as u32 * 0x4000;
    println!("BG2 screen_base={:X} char={:X} colors256={}", screen_base2, char_base2, (p.bgcnt[2]&0x80)!=0);
    for (sx, sy) in [(15i32,45),(16,45),(80,45),(120,60)] {
        let hofs = p.bghofs[2] as i32;
        let vofs = p.bgvofs[2] as i32;
        let mx = (sx + hofs) as u32;
        let my = (sy + vofs) as u32;
        let tx = (mx / 8) % 32;
        let ty = (my / 8) % 32;
        let fx = mx % 8;
        let fy = my % 8;
        let off = screen_base2 + ((ty * 32 + tx) * 2) as usize;
        let entry = vram[off] as u16 | ((vram[off+1] as u16)<<8);
        let tile = (entry & 0x3FF) as u32;
        let palb = (entry >> 12) & 0xF;
        let toff = (char_base2 + tile * 32 + fy * 4 + fx / 2) as usize;
        let b = vram.get(toff).copied().unwrap_or(0);
        let idx = if fx & 1 != 0 { b >> 4 } else { b & 0xF };
        let pi = (palb as usize) * 16 + idx as usize;
        let c = pal[pi*2] as u16 | ((pal[pi*2+1] as u16)<<8);
        println!(
            "  BG2 ({},{}) entry={:04X} tile={} idx={} col={:?}",
            sx, sy, entry, tile, idx, exp(c)
        );
    }
}
