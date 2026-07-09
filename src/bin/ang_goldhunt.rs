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
    let gold = (198u8,181,132);
    // find palette indices for gold
    let mut gold_idx = Vec::new();
    for i in 0..256 {
        let c = h.0.bus.palette[i*2] as u16 | ((h.0.bus.palette[i*2+1] as u16)<<8);
        if bgr_to_rgb(c&0x7FFF) == gold { gold_idx.push(i); }
    }
    println!("gold palette indices: {:?}", gold_idx);

    let ppu = &h.0.bus.ppu;
    println!("DISPCNT={:04X} MOS={:04X} BLD={:04X}/{:04X}", ppu.dispcnt, ppu.mosaic, ppu.bldcnt, ppu.bldalpha);
    for bg in 0..4 {
        println!("BG{} cnt={:04X} h={} v={}", bg, ppu.bgcnt[bg], ppu.bghofs[bg], ppu.bgvofs[bg]);
    }

    // For each BG as text 4bpp, find map entries whose tiles contain gold
    for bg in 0..4 {
        let cnt = ppu.bgcnt[bg];
        let sb = ((cnt>>8)&0x1F) as usize * 0x800;
        let cb = ((cnt>>2)&3) as usize * 0x4000;
        let c256 = (cnt & 0x80) != 0;
        let mut hits = Vec::new();
        for ty in 0..32u32 {
            for tx in 0..32u32 {
                let e = h.0.bus.vram[sb+((ty*32+tx)*2) as usize] as u16
                    | ((h.0.bus.vram[sb+((ty*32+tx)*2+1) as usize] as u16)<<8);
                let tid = (e & 0x3FF) as usize;
                let bank = ((e>>12)&0xF) as usize;
                let mut has = false;
                if c256 {
                    let base = cb + tid*64;
                    for pi in 0..64 {
                        let idx = h.0.bus.vram.get(base+pi).copied().unwrap_or(0) as usize;
                        if gold_idx.contains(&idx) { has=true; break; }
                    }
                } else {
                    let base = cb + tid*32;
                    for bi in 0..32 {
                        let b = h.0.bus.vram.get(base+bi).copied().unwrap_or(0);
                        for nib in [b&0xF, b>>4] {
                            if nib==0 { continue; }
                            let idx = bank*16 + nib as usize;
                            if gold_idx.contains(&idx) { has=true; break; }
                        }
                        if has { break; }
                    }
                }
                if has { hits.push((tx,ty,e,tid)); }
            }
        }
        println!("BG{} gold map entries: {} sample {:?}", bg, hits.len(), &hits[..hits.len().min(12)]);
    }

    // Screen coords for residual gold (16,45): with hofs/vofs, what map tile?
    for bg in [2usize,3] {
        let cnt = ppu.bgcnt[bg];
        let hofs = ppu.bghofs[bg] as u32;
        let vofs = ppu.bgvofs[bg] as u32;
        for &(x,y) in &[(15u32,45u32),(16,45),(23,45),(29,45),(15,50),(20,50)] {
            let sx = (x + hofs) % 256;
            let sy = (y + vofs) % 256;
            let tx = sx/8; let ty = sy/8;
            let sb = ((cnt>>8)&0x1F) as usize * 0x800;
            let e = h.0.bus.vram[sb+((ty*32+tx)*2) as usize] as u16
                | ((h.0.bus.vram[sb+((ty*32+tx)*2+1) as usize] as u16)<<8);
            println!("BG{} ({},{}) -> map ({},{}) entry {:04X} tile {}", bg, x,y, tx,ty, e, e&0x3FF);
        }
    }

    // Blend decode
    let bld = ppu.bldcnt;
    println!("blend mode={} 1st={:06b} 2nd={:06b} eva={} evb={}",
        (bld>>6)&3, bld&0x3F, (bld>>8)&0x3F, ppu.bldalpha&0x1F, (ppu.bldalpha>>8)&0x1F);
}
