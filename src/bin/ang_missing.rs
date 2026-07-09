//! Find which palette indices match residual-only colors; scan VRAM usage.
fn bgr_to_rgb(c: u16) -> (u8,u8,u8) {
    let r5=(c&0x1F) as u8; let g5=((c>>5)&0x1F) as u8; let b5=((c>>10)&0x1F) as u8;
    ((r5<<3)|(r5>>2), (g5<<3)|(g5>>2), (b5<<3)|(b5>>2))
}
fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    for f in 0..=691u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    let targets = [
        (107u8,74,49), (82,107,115), (90,49,16), (99,140,140), (74,33,0), (198,181,132)
    ];
    println!("Palette indices for residual colors:");
    for ti in 0..256 {
        let c = h.0.bus.palette[ti*2] as u16 | ((h.0.bus.palette[ti*2+1] as u16)<<8);
        let rgb = bgr_to_rgb(c & 0x7FFF);
        for t in &targets {
            if rgb == *t {
                println!("  {:?} -> pal idx {} (bank {} color {}) raw={:04X}",
                    t, ti, ti/16, ti%16, c&0x7FFF);
            }
        }
    }
    // BG setup
    for bg in 0..4 {
        let cnt = h.0.bus.ppu.bgcnt[bg];
        println!("BG{} cnt={:04X} prio={} char={} mos={} 256={} scr={} size={}",
            bg, cnt, cnt&3, (cnt>>2)&3, (cnt>>6)&1, (cnt>>7)&1, (cnt>>8)&0x1F, (cnt>>14)&3);
    }
    // Count non-zero map entries for BG2/BG3
    for bg in [2usize, 3] {
        let cnt = h.0.bus.ppu.bgcnt[bg];
        let screen_base = ((cnt >> 8) & 0x1F) as usize * 0x800;
        let char_base = ((cnt >> 2) & 3) as usize * 0x4000;
        let mut nonzero_map=0;
        let mut tile_ids = std::collections::HashSet::new();
        for i in 0..32*32 {
            let e = h.0.bus.vram[screen_base+i*2] as u16 | ((h.0.bus.vram[screen_base+i*2+1] as u16)<<8);
            let tid = e & 0x3FF;
            if tid != 0 { nonzero_map+=1; tile_ids.insert(tid); }
        }
        println!("BG{} map@{:04X} nonzero_entries={} unique_tiles={} char@{:04X}",
            bg, screen_base, nonzero_map, tile_ids.len(), char_base);
        // For each unique tile, see if any pixel uses residual palette colors
        let colors256 = (cnt & 0x80) != 0;
        let mut tiles_with_target = 0;
        for &tid in &tile_ids {
            let mut hit=false;
            if colors256 {
                let base = char_base + tid as usize * 64;
                for py in 0..64 {
                    let idx = h.0.bus.vram.get(base+py).copied().unwrap_or(0) as usize;
                    if idx==0 { continue; }
                    let c = h.0.bus.palette[idx*2] as u16 | ((h.0.bus.palette[idx*2+1] as u16)<<8);
                    let rgb = bgr_to_rgb(c&0x7FFF);
                    if targets.contains(&rgb) { hit=true; break; }
                }
            } else {
                // 16-color: need pal bank from map - check all banks 0-15
                let base = char_base + tid as usize * 32;
                for bank in 0..16usize {
                    for py in 0..32 {
                        let b = h.0.bus.vram.get(base+py).copied().unwrap_or(0);
                        for nibble in [b&0xF, b>>4] {
                            if nibble==0 { continue; }
                            let idx = bank*16 + nibble as usize;
                            let c = h.0.bus.palette[idx*2] as u16 | ((h.0.bus.palette[idx*2+1] as u16)<<8);
                            let rgb = bgr_to_rgb(c&0x7FFF);
                            if targets.contains(&rgb) { hit=true; break; }
                        }
                        if hit { break; }
                    }
                    if hit { break; }
                }
            }
            if hit { tiles_with_target += 1; }
        }
        println!("  tiles containing target residual colors: {}/{}", tiles_with_target, tile_ids.len());
    }
    // Scan ALL of BG palette for those colors already done
    // Check if color appears in OBJ palette
    println!("OBJ palette hits:");
    for ti in 256..512 {
        let c = h.0.bus.palette[ti*2] as u16 | ((h.0.bus.palette[ti*2+1] as u16)<<8);
        let rgb = bgr_to_rgb(c & 0x7FFF);
        for t in &targets {
            if rgb == *t {
                println!("  {:?} -> OBJ pal idx {}", t, ti);
            }
        }
    }
}
