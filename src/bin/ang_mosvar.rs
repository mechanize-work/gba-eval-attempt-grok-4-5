fn peq(fb: &[u32], ref_fb: &[u8]) -> f64 {
    let n = fb.len();
    let mut eq = 0usize;
    for i in 0..n {
        let e = fb[i];
        let r = ref_fb[i*4] as u32 | ((ref_fb[i*4+1] as u32)<<8)
            | ((ref_fb[i*4+2] as u32)<<16) | ((ref_fb[i*4+3] as u32)<<24);
        if e == r { eq += 1; }
    }
    eq as f64 / n as f64
}

/// Render BG text with mosaic origin offset (ox, oy) within each block.
fn render_with_mos_origin(h: &mut gba_emu::EmuHandle, ox: u16, oy: u16, vram: &[u8], pal: &[u8], oam: &[u8]) {
    // Monkey-patch by temporarily adjusting: we can't easily. Instead implement
    // offline: modify mosaic by using a custom approach - change how we call.
    // We'll reimplement minimal: set mosaic and adjust bg offsets to shift sample.
    // If sample is (x/m*m + ox), equivalent to scroll of -ox with mosaic then +ox... messy.
    
    // Direct approach: patch ppu mosaic application via bghofs trick:
    // y' = (line/mv*mv + oy).min; use vofs = oy and then... no.
    
    // Just manually edit the source formula by writing a local re-render in this bin
    // using the bus memory - call render after modifying mosaic register interpretation
    // by adjusting line/x via scroll:
    // Want: sample_x = x/mh*mh + ox
    // Current: sample_x = x/mh*mh + hofs
    // So set hofs = ox during render, but then the non-mosaic BG0 would also scroll.
    // BG0 is empty so OK. BG2 and BG3 both mosaic. Good.
    let saved_h = h.0.bus.ppu.bghofs;
    let saved_v = h.0.bus.ppu.bgvofs;
    for bg in 0..4 {
        h.0.bus.ppu.bghofs[bg] = ox;
        h.0.bus.ppu.bgvofs[bg] = oy;
    }
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, vram, pal, oam);
    }
    h.0.bus.ppu.bghofs = saved_h;
    h.0.bus.ppu.bgvofs = saved_v;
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
    for f in 0..692u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    let ref_fb = std::fs::read(".framedumps/ang_rechk_s/frame_00691.rgba").unwrap();
    let vram = h.0.bus.vram.clone();
    let pal = h.0.bus.palette.clone();
    let oam = h.0.bus.oam.clone();
    
    println!("baseline peq={:.6}", peq(gba_emu::gba_framebuffer(&h), &ref_fb));
    
    // Try mosaic origin offsets
    for oy in 0..15u16 {
        for ox in 0..15u16 {
            render_with_mos_origin(&mut h, ox, oy, &vram, &pal, &oam);
            let p = peq(gba_emu::gba_framebuffer(&h), &ref_fb);
            if p > 0.93 || (ox==0 && oy==0) || p > 0.95 {
                println!("origin (+{},+{}) peq={:.6}", ox, oy, p);
            }
        }
    }
    // Also try max peq search
    let mut best = (0.0f64, 0u16, 0u16);
    for oy in 0..15u16 {
        for ox in 0..15u16 {
            render_with_mos_origin(&mut h, ox, oy, &vram, &pal, &oam);
            let p = peq(gba_emu::gba_framebuffer(&h), &ref_fb);
            if p > best.0 { best = (p, ox, oy); }
        }
    }
    println!("best origin {:?}", best);

    // Try size interpretation: mosaic size = reg (not reg+1)
    // Can't easily without code change - try via rewriting mosaic reg
    // if hardware uses (reg) when reg>0 else 1: for 0xE we'd want size 14
    // set mosaic to 0xDD to get size 14 with +1 formula
    for mos in 0x00..=0x0Fu16 {
        let m = mos | (mos<<4);
        h.0.bus.ppu.mosaic = m;
        for line in 0..160u16 {
            h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
        }
        let p = peq(gba_emu::gba_framebuffer(&h), &ref_fb);
        if p > 0.92 {
            println!("mos size reg {:X} (size {}) peq={:.6}", mos, mos+1, p);
        }
    }
}
