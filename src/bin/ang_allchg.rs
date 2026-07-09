fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
        (760,0x001),(780,0x000),
    ];
    let mut ei=0;
    let mut prev_oam = vec![];
    let mut prev_vram = vec![];
    let mut prev_pal = vec![];
    let mut prev_fb = vec![];
    for f in 0..=840u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 815 && f <= 840 {
            let oam = h.0.bus.oam.clone();
            let vram = h.0.bus.vram.clone();
            let pal = h.0.bus.palette.clone();
            let fb = gba_emu::gba_framebuffer(&h).to_vec();
            if !prev_oam.is_empty() {
                let oam_d = oam.iter().zip(prev_oam.iter()).filter(|(a,b)|a!=b).count();
                let vram_d = vram.iter().zip(prev_vram.iter()).filter(|(a,b)|a!=b).count();
                let pal_d = pal.iter().zip(prev_pal.iter()).filter(|(a,b)|a!=b).count();
                let fb_d = fb.iter().zip(prev_fb.iter()).filter(|(a,b)|a!=b).count();
                // which OAM sprites changed
                let mut spr_chg = vec![];
                for i in 0..128 {
                    if oam[i*8..i*8+8] != prev_oam[i*8..i*8+8] {
                        spr_chg.push(i);
                    }
                }
                if oam_d|vram_d|pal_d|fb_d != 0 {
                    println!("f{}: oam_bytes={} vram={} pal={} fb_px={} spr_chg={:?}",
                        f, oam_d, vram_d, pal_d, fb_d, spr_chg);
                } else {
                    println!("f{}: no state change", f);
                }
            }
            prev_oam = oam; prev_vram = vram; prev_pal = pal; prev_fb = fb;
        }
    }
}
