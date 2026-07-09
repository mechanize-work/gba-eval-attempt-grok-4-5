fn bgr_to_rgb(c: u16) -> (u8,u8,u8) {
    let r5=(c&0x1F) as u8; let g5=((c>>5)&0x1F) as u8; let b5=((c>>10)&0x1F) as u8;
    ((r5<<3)|(r5>>2), (g5<<3)|(g5>>2), (b5<<3)|(b5>>2))
}
fn sample_text(vram:&[u8], pal:&[u8], cnt:u16, x:i32, y:i32) -> (u8,u8,u8,bool) {
    let colors256 = (cnt & 0x80) != 0;
    let char_base = ((cnt >> 2) & 3) as i32 * 0x4000;
    let screen_base = ((cnt >> 8) & 0x1F) as i32 * 0x800;
    let size = (cnt >> 14) & 3;
    let (map_w, map_h) = match size {
        0 => (32i32, 32), 1 => (64, 32), 2 => (32, 64), _ => (64, 64),
    };
    let sx = x.rem_euclid(map_w * 8);
    let sy = y.rem_euclid(map_h * 8);
    let tile_x = sx / 8; let tile_y = sy / 8;
    let fine_x = sx % 8; let fine_y = sy % 8;
    let (sxb, syb, ltx, lty) = if map_w == 32 && map_h == 32 {
        (0, 0, tile_x, tile_y)
    } else if map_w == 64 && map_h == 32 {
        (tile_x / 32, 0, tile_x % 32, tile_y)
    } else if map_w == 32 && map_h == 64 {
        (0, tile_y / 32, tile_x, tile_y % 32)
    } else {
        (tile_x / 32, tile_y / 32, tile_x % 32, tile_y % 32)
    };
    let screen_block = syb * (map_w / 32) + sxb;
    let entry_off = (screen_base + screen_block * 0x800 + (lty * 32 + ltx) * 2) as usize;
    let e = vram[entry_off] as u16 | ((vram[entry_off+1] as u16)<<8);
    let tid = (e & 0x3FF) as i32;
    let flip_h = e & 0x400 != 0;
    let flip_v = e & 0x800 != 0;
    let bank = ((e >> 12) & 0xF) as i32;
    let fx = if flip_h { 7 - fine_x } else { fine_x };
    let fy = if flip_v { 7 - fine_y } else { fine_y };
    if colors256 {
        let t = (char_base + tid * 64 + fy * 8 + fx) as usize;
        let idx = *vram.get(t).unwrap_or(&0);
        if idx == 0 { return (0,0,0,false); }
        let c = pal[idx as usize*2] as u16 | ((pal[idx as usize*2+1] as u16)<<8);
        let rgb = bgr_to_rgb(c&0x7FFF);
        (rgb.0,rgb.1,rgb.2,true)
    } else {
        let t = (char_base + tid * 32 + fy * 4 + fx / 2) as usize;
        let b = *vram.get(t).unwrap_or(&0);
        let idx = if fx & 1 != 0 { b >> 4 } else { b & 0xF };
        if idx == 0 { return (0,0,0,false); }
        let pi = (bank * 16 + idx as i32) as usize;
        let c = pal[pi*2] as u16 | ((pal[pi*2+1] as u16)<<8);
        let rgb = bgr_to_rgb(c&0x7FFF);
        (rgb.0,rgb.1,rgb.2,true)
    }
}
// Mosaic variants:
// A: standard - quantize x,y then sample (current)
// B: sample map at current x,y but fine coords from mosaic origin (weird)
// C: sample tile id from origin, fine from current
// D: sample tile id from current, fine from origin
fn sample_var(vram:&[u8], pal:&[u8], cnt:u16, x:i32, y:i32, x0:i32, y0:i32, mode: u8) -> (u8,u8,u8,bool) {
    match mode {
        0 => sample_text(vram, pal, cnt, x0, y0),
        1 => {
            // map+bank at (x,y), fine at (x0,y0) relative - approximate by using origin for all
            sample_text(vram, pal, cnt, x0, y0)
        }
        2 => {
            // tile from origin position's map, fine from (x,y) within same tile? 
            // Use origin map entry but pixel at (x,y)
            // Implement: get entry at origin, then use fine from x,y with that entry's tile
            let colors256 = (cnt & 0x80) != 0;
            let char_base = ((cnt >> 2) & 3) as i32 * 0x4000;
            let screen_base = ((cnt >> 8) & 0x1F) as i32 * 0x800;
            let size = (cnt >> 14) & 3;
            let (map_w, map_h) = match size {
                0 => (32i32, 32), 1 => (64, 32), 2 => (32, 64), _ => (64, 64),
            };
            let sx0 = x0.rem_euclid(map_w * 8);
            let sy0 = y0.rem_euclid(map_h * 8);
            let tile_x = sx0 / 8; let tile_y = sy0 / 8;
            // fine from current, but clamped to same... actually use current scroll position fine relative to origin tile
            let sx = x.rem_euclid(map_w * 8);
            let sy = y.rem_euclid(map_h * 8);
            let fine_x = sx % 8; let fine_y = sy % 8;
            // entry from origin tile
            let (sxb, syb, ltx, lty) = if map_w == 32 && map_h == 32 {
                (0, 0, tile_x, tile_y)
            } else if map_w == 64 && map_h == 32 {
                (tile_x / 32, 0, tile_x % 32, tile_y)
            } else if map_w == 32 && map_h == 64 {
                (0, tile_y / 32, tile_x, tile_y % 32)
            } else {
                (tile_x / 32, tile_y / 32, tile_x % 32, tile_y % 32)
            };
            let screen_block = syb * (map_w / 32) + sxb;
            let entry_off = (screen_base + screen_block * 0x800 + (lty * 32 + ltx) * 2) as usize;
            let e = vram[entry_off] as u16 | ((vram[entry_off+1] as u16)<<8);
            let tid = (e & 0x3FF) as i32;
            let flip_h = e & 0x400 != 0;
            let flip_v = e & 0x800 != 0;
            let bank = ((e >> 12) & 0xF) as i32;
            let fx = if flip_h { 7 - fine_x } else { fine_x };
            let fy = if flip_v { 7 - fine_y } else { fine_y };
            if colors256 {
                let t = (char_base + tid * 64 + fy * 8 + fx) as usize;
                let idx = *vram.get(t).unwrap_or(&0);
                if idx == 0 { return (0,0,0,false); }
                let c = pal[idx as usize*2] as u16 | ((pal[idx as usize*2+1] as u16)<<8);
                let rgb = bgr_to_rgb(c&0x7FFF);
                (rgb.0,rgb.1,rgb.2,true)
            } else {
                let t = (char_base + tid * 32 + fy * 4 + fx / 2) as usize;
                let b = *vram.get(t).unwrap_or(&0);
                let idx = if fx & 1 != 0 { b >> 4 } else { b & 0xF };
                if idx == 0 { return (0,0,0,false); }
                let pi = (bank * 16 + idx as i32) as usize;
                let c = pal[pi*2] as u16 | ((pal[pi*2+1] as u16)<<8);
                let rgb = bgr_to_rgb(c&0x7FFF);
                (rgb.0,rgb.1,rgb.2,true)
            }
        }
        _ => sample_text(vram, pal, cnt, x, y), // no mos
    }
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
    let vram = &h.0.bus.vram;
    let pal = &h.0.bus.palette;
    let cnt2 = h.0.bus.ppu.bgcnt[2];
    let cnt3 = h.0.bus.ppu.bgcnt[3];
    let ppm = std::fs::read(".framedumps/ang_fix691/frame_00691.ppm").unwrap();
    // parse ppm
    let mut pos = 3usize;
    let mut tokens = 0u32;
    while tokens < 3 && pos < ppm.len() {
        while pos < ppm.len() && ppm[pos].is_ascii_whitespace() { pos += 1; }
        if pos < ppm.len() && ppm[pos] == b'#' {
            while pos < ppm.len() && ppm[pos] != b'\n' { pos += 1; }
            continue;
        }
        while pos < ppm.len() && !ppm[pos].is_ascii_whitespace() { pos += 1; }
        tokens += 1;
    }
    if pos < ppm.len() { pos += 1; }
    let data = &ppm[pos..];
    let mh=15i32; let mv=15i32;
    for mode in [0u8, 2, 3] {
        let mut eq=0usize;
        let mut res_hit=0usize; let mut res_tot=0usize;
        for y in 0..160i32 {
            for x in 0..240i32 {
                let x0 = x / mh * mh;
                let y0 = y / mv * mv;
                // compose: BG2 prio1 over BG3 prio2; EVA=0 means BG2 over BD -> BD
                // Simplify: if bg2 opaque use bg2 else bg3 (ignore blend EVA=0 over BD = black when bg2 alone)
                let (r2,g2,b2,o2) = sample_var(vram,pal,cnt2,x,y,x0,y0,mode);
                let (r3,g3,b3,o3) = sample_var(vram,pal,cnt3,x,y,x0,y0,mode);
                // With EVA=0: BG2 over BD -> black; BG2 over BG3 -> BG2; BG2 trans -> BG3
                let (r,g,b) = if o2 {
                    if o3 { (r2,g2,b2) } else { (0,0,0) } // over BD with EVA=0
                } else if o3 {
                    (r3,g3,b3)
                } else {
                    (0,0,0)
                };
                // Actually re-check: with EVA=0 EVB=15, blend(BG2, BD) = BD = black
                // So BG2 is only visible when NOT blending = when bot is not 2nd target
                // bot is BG3 (not 2nd) or BD (is 2nd). So BG2 visible only over BG3!
                let (r,g,b) = if o2 && o3 {
                    (r2,g2,b2)
                } else if o2 && !o3 {
                    (0,0,0) // BG2 blended to BD
                } else if o3 {
                    (r3,g3,b3)
                } else {
                    (0,0,0)
                };
                let i = (y * 240 + x) as usize;
                let or = data[i*3]; let og = data[i*3+1]; let ob = data[i*3+2];
                if r==or && g==og && b==ob { eq+=1; }
                let j = (y0 * 240 + x0) as usize;
                if data[i*3]!=data[j*3] || data[i*3+1]!=data[j*3+1] || data[i*3+2]!=data[j*3+2] {
                    res_tot+=1;
                    if r==or && g==og && b==ob { res_hit+=1; }
                }
            }
        }
        println!("mode{} peq={:.6} res_hit={}/{}", mode, eq as f64/(240.0*160.0), res_hit, res_tot);
    }
}
