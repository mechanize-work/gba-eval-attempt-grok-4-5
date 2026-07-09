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
    let vram = &h.0.bus.vram;
    let pal = &h.0.bus.palette;
    let sb = 0xE000usize;
    let cb = 0usize;
    // For each screen x at y=45, decode BG3 pixel
    println!("BG3 scanline y=45:");
    for x in 0..60 {
        let mx = x; let my = 45;
        let tx = mx / 8; let ty = my / 8;
        let fx = mx % 8; let fy = my % 8;
        let e = u16::from_le_bytes([vram[sb+(ty*32+tx)*2], vram[sb+(ty*32+tx)*2+1]]);
        let tid = (e & 0x3FF) as usize;
        let bank = ((e >> 12) & 0xF) as usize;
        let fh = e & 0x400 != 0;
        let fv = e & 0x800 != 0;
        let fxx = if fh { 7-fx } else { fx };
        let fyy = if fv { 7-fy } else { fy };
        let b = vram[cb + tid*32 + fyy*4 + fxx/2];
        let idx = if fxx&1 != 0 { b>>4 } else { b&0xF } as usize;
        let pi = bank*16 + idx;
        let c = if idx==0 { 0 } else { u16::from_le_bytes([pal[pi*2], pal[pi*2+1]]) & 0x7FFF };
        let r = (c & 0x1F) as u8; let g = ((c>>5)&0x1F) as u8; let b5 = ((c>>10)&0x1F) as u8;
        let er = (r<<3)|(r>>2); let eg = (g<<3)|(g>>2); let eb = (b5<<3)|(b5>>2);
        if x <= 45 || (er==198 && eg==181) {
            println!("  x={:3} map=({},{}) tid={} idx={} col=({},{},{})", x, tx, ty, tid, idx, er, eg, eb);
        }
    }
    // Also BG2 at D800
    let sb2 = 0xD800usize;
    println!("BG2 scanline y=45:");
    for x in 0..60 {
        let mx = x; let my = 45;
        let tx = mx / 8; let ty = my / 8;
        let fx = mx % 8; let fy = my % 8;
        let e = u16::from_le_bytes([vram[sb2+(ty*32+tx)*2], vram[sb2+(ty*32+tx)*2+1]]);
        let tid = (e & 0x3FF) as usize;
        let bank = ((e >> 12) & 0xF) as usize;
        let b = vram[cb + tid*32 + fy*4 + fx/2];
        let idx = if fx&1 != 0 { b>>4 } else { b&0xF } as usize;
        let pi = bank*16 + idx;
        let c = if idx==0 { 0 } else { u16::from_le_bytes([pal[pi*2], pal[pi*2+1]]) & 0x7FFF };
        let r = (c & 0x1F) as u8; let g = ((c>>5)&0x1F) as u8; let b5 = ((c>>10)&0x1F) as u8;
        let er = (r<<3)|(r>>2); let eg = (g<<3)|(g>>2); let eb = (b5<<3)|(b5>>2);
        if x <= 45 {
            println!("  x={:3} tid={} idx={} col=({},{},{}) entry={:04X}", x, tid, idx, er, eg, eb, e);
        }
    }
}
