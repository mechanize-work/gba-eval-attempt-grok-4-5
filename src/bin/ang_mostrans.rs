/// Test mosaic variants: opacity-at-fullres vs color-at-mosaic, etc.
fn parse_ppm(ppm: &[u8]) -> Vec<(u8,u8,u8)> {
    assert_eq!(&ppm[0..3], b"P6\n");
    let mut pos = 3usize; let mut tokens = 0u32;
    while tokens < 3 && pos < ppm.len() {
        while pos < ppm.len() && ppm[pos].is_ascii_whitespace() { pos += 1; }
        if pos < ppm.len() && ppm[pos] == b'#' { while pos < ppm.len() && ppm[pos] != b'\n' { pos += 1; } continue; }
        while pos < ppm.len() && !ppm[pos].is_ascii_whitespace() { pos += 1; }
        tokens += 1;
    }
    if pos < ppm.len() { pos += 1; }
    let data = &ppm[pos..];
    (0..240*160).map(|i| (data[i*3], data[i*3+1], data[i*3+2])).collect()
}
fn rgb(p:u32)->(u8,u8,u8){((p&0xFF) as u8,((p>>8)&0xFF) as u8,((p>>16)&0xFF) as u8)}
fn peq(fb:&[u32], ora:&[(u8,u8,u8)])->f64 {
    let mut eq=0; for i in 0..240*160 { if rgb(fb[i])==ora[i] {eq+=1;} } eq as f64/(240.0*160.0)
}
fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0;
    for f in 0..=691u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    let ora = parse_ppm(&std::fs::read(".framedumps/ang_postA/frame_00691.ppm").unwrap());
    println!("baseline {:.6}", peq(gba_emu::gba_framebuffer(&h), &ora));

    // Snapshot state
    let vram = h.0.bus.vram.clone();
    let pal = h.0.bus.palette.clone();
    let oam = h.0.bus.oam.clone();
    let ppu = &h.0.bus.ppu;
    
    // Manual render with mosaic mode variants
    // mode 0: standard (quantize x,y for everything)
    // mode 1: quantize y only (H fullres)
    // mode 2: quantize x,y for tile lookup color, but if color_idx at FULL x is 0, transparent
    //         else use color from mosaiced x
    // mode 3: if mosaiced is transparent, try fullres (fallback)
    
    for (mode_name, mode) in [("std",0),("Vonly",1),("opa_full_col_mos",2),("fallback_full",3),("col_full_opa_mos",4)] {
        // We'll modify mosaic application by temporarily changing how we call things
        // Easier: for modes 1, set MOS H=0; for others custom
        
        // Use standard render for Vonly
        if mode == 1 {
            h.0.bus.ppu.mosaic = 0x00E0;
            for line in 0..160u16 {
                h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
            }
            println!("{mode_name}: {:.6}", peq(gba_emu::gba_framebuffer(&h), &ora));
            h.0.bus.ppu.mosaic = 0x00EE;
            continue;
        }
        if mode == 0 {
            h.0.bus.ppu.mosaic = 0x00EE;
            for line in 0..160u16 {
                h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
            }
            println!("{mode_name}: {:.6}", peq(gba_emu::gba_framebuffer(&h), &ora));
            continue;
        }
        
        // Custom software render for modes 2-4
        let mos_h = 15u32;
        let mos_v = 15u32;
        let bd = {
            let lo=pal[0] as u16; let hi=pal[1] as u16; lo|(hi<<8)
        };
        let dispcnt = h.0.bus.ppu.dispcnt;
        let bldcnt = h.0.bus.ppu.bldcnt;
        let bldalpha = h.0.bus.ppu.bldalpha;
        
        let mut fb = vec![0u32; 240*160];
        for line in 0..160u32 {
            // Get per-layer pixels with custom mosaic
            let mut layer_pix = [[None; 240]; 4]; // Option<(u16 color)>
            for bg in 0..4usize {
                if dispcnt & (1<<(8+bg)) == 0 { continue; }
                let cnt = h.0.bus.ppu.bgcnt[bg];
                let mosaic_on = (cnt & 0x40) != 0;
                let colors256 = (cnt & 0x80) != 0;
                let char_base = ((cnt >> 2) & 3) as u32 * 0x4000;
                let screen_base = ((cnt >> 8) & 0x1F) as u32 * 0x800;
                let size = (cnt >> 14) & 3;
                let (map_w, map_h) = match size {
                    0 => (32u32, 32u32), 1 => (64, 32), 2 => (32, 64), _ => (64, 64),
                };
                let hofs = h.0.bus.ppu.bghofs[bg] as u32;
                let vofs = h.0.bus.ppu.bgvofs[bg] as u32;
                
                let sample = |x: u32, y: u32| -> (u8, u16) {
                    // returns (color_idx, color_bgr555) color_idx 0 = transparent
                    let scroll_y = y.wrapping_add(vofs);
                    let scroll_x = x.wrapping_add(hofs);
                    let map_x = scroll_x % (map_w * 8);
                    let map_y = scroll_y % (map_h * 8);
                    let tile_x = map_x / 8;
                    let tile_y = map_y / 8;
                    let fine_x = map_x % 8;
                    let fine_y = map_y % 8;
                    let (sx, sy, local_tx, local_ty) = if map_w == 32 && map_h == 32 {
                        (0u32, 0u32, tile_x, tile_y)
                    } else if map_w == 64 && map_h == 32 {
                        (tile_x / 32, 0, tile_x % 32, tile_y)
                    } else if map_w == 32 && map_h == 64 {
                        (0, tile_y / 32, tile_x, tile_y % 32)
                    } else {
                        (tile_x / 32, tile_y / 32, tile_x % 32, tile_y % 32)
                    };
                    let screen_block = sy * (map_w / 32) + sx;
                    let entry_off = (screen_base + screen_block * 0x800 + (local_ty * 32 + local_tx) * 2) as usize;
                    let entry = vram[entry_off] as u16 | ((vram[entry_off+1] as u16) << 8);
                    let tile_id = (entry & 0x3FF) as u32;
                    let flip_h = entry & 0x400 != 0;
                    let flip_v = entry & 0x800 != 0;
                    let pal_bank = ((entry >> 12) & 0xF) as u32;
                    let fx = if flip_h { 7 - fine_x } else { fine_x };
                    let fy = if flip_v { 7 - fine_y } else { fine_y };
                    let color_idx = if colors256 {
                        let toff = (char_base + tile_id * 64 + fy * 8 + fx) as usize;
                        vram.get(toff).copied().unwrap_or(0)
                    } else {
                        let toff = (char_base + tile_id * 32 + fy * 4 + (fx / 2)) as usize;
                        let b = vram.get(toff).copied().unwrap_or(0);
                        if fx & 1 != 0 { b >> 4 } else { b & 0xF }
                    };
                    if color_idx == 0 { return (0, 0); }
                    let col = if colors256 {
                        let o = (color_idx as usize)*2;
                        vram_pal(&pal, o)
                    } else {
                        let o = (pal_bank as usize * 16 + color_idx as usize)*2;
                        vram_pal(&pal, o)
                    };
                    (color_idx, col)
                };
                
                for x in 0..240u32 {
                    let (mx, my) = if mosaic_on {
                        (x / mos_h * mos_h, line / mos_v * mos_v)
                    } else {
                        (x, line)
                    };
                    let pix = match mode {
                        2 => {
                            // opacity at fullres, color at mosaic
                            let (idx_full, _) = sample(x, line);
                            if idx_full == 0 { None }
                            else {
                                let (idx_m, col_m) = sample(mx, my);
                                if idx_m == 0 { None } else { Some(col_m) }
                            }
                        }
                        3 => {
                            // standard mosaic, but if transparent try fullres
                            let (idx_m, col_m) = sample(mx, my);
                            if idx_m != 0 { Some(col_m) }
                            else {
                                let (idx_f, col_f) = sample(x, line);
                                if idx_f != 0 { Some(col_f) } else { None }
                            }
                        }
                        4 => {
                            // color at fullres, opacity at mosaic
                            let (idx_m, _) = sample(mx, my);
                            if idx_m == 0 { None }
                            else {
                                let (idx_f, col_f) = sample(x, line);
                                if idx_f == 0 { None } else { Some(col_f) }
                            }
                        }
                        _ => {
                            let (idx, col) = sample(mx, my);
                            if idx == 0 { None } else { Some(col) }
                        }
                    };
                    layer_pix[bg][x as usize] = pix;
                }
            }
            
            // Simple compose: BG2 prio1, BG3 prio2, blend BG2+BD EVA0 EVB15
            // BG0 may be empty
            for x in 0..240 {
                // Find top and bot
                // priority: lower number = higher prio. bgcnt prio in bits 0-1
                let mut candidates: Vec<(u8, u16, u8)> = vec![]; // prio, color, layer
                for bg in 0..4 {
                    if let Some(c) = layer_pix[bg][x] {
                        let prio = (h.0.bus.ppu.bgcnt[bg] & 3) as u8;
                        candidates.push((prio, c, bg as u8));
                    }
                }
                candidates.sort_by_key(|t| t.0);
                let final_c = if candidates.is_empty() {
                    bd
                } else {
                    let top = candidates[0];
                    let bot = if candidates.len() > 1 {
                        candidates[1]
                    } else {
                        (5, bd, 5) // BD
                    };
                    // blend?
                    let effect = (bldcnt >> 6) & 3;
                    let top_1st = bldcnt & (1 << top.2) != 0;
                    let bot_2nd = if bot.2 == 5 {
                        bldcnt & (1 << 13) != 0
                    } else {
                        bldcnt & (1 << (bot.2 + 8)) != 0
                    };
                    if effect == 1 && top_1st && bot_2nd {
                        let eva = (bldalpha & 0x1F).min(16) as u32;
                        let evb = ((bldalpha >> 8) & 0x1F).min(16) as u32;
                        alpha(top.1, bot.1, eva, evb)
                    } else {
                        top.1
                    }
                };
                fb[(line as usize)*240+x] = bgr_to_abgr(final_c);
            }
        }
        let mut eq=0; for i in 0..240*160 { if rgb(fb[i])==ora[i] {eq+=1;} }
        println!("{mode_name}: {:.6}", eq as f64/(240.0*160.0));
    }
}
fn vram_pal(pal: &[u8], off: usize) -> u16 {
    pal[off] as u16 | ((pal[off+1] as u16)<<8)
}
fn alpha(a: u16, b: u16, eva: u32, evb: u32) -> u16 {
    let ra=(a&0x1F) as u32; let ga=((a>>5)&0x1F) as u32; let ba=((a>>10)&0x1F) as u32;
    let rb=(b&0x1F) as u32; let gb=((b>>5)&0x1F) as u32; let bb=((b>>10)&0x1F) as u32;
    let r=(ra*eva+rb*evb)/16; let g=(ga*eva+gb*evb)/16; let bl=(ba*eva+bb*evb)/16;
    ((r.min(31)) | (g.min(31)<<5) | (bl.min(31)<<10)) as u16
}
fn bgr_to_abgr(c: u16) -> u32 {
    let r5=(c&0x1F) as u32; let g5=((c>>5)&0x1F) as u32; let b5=((c>>10)&0x1F) as u32;
    let r=r5<<3|r5>>2; let g=g5<<3|g5>>2; let b=b5<<3|b5>>2;
    0xFF000000 | (b<<16) | (g<<8) | r
}
