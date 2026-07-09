fn peq(a: &[u32], b: &[u8]) -> f64 {
    let n = a.len().min(b.len()/4);
    let mut eq = 0usize;
    for i in 0..n {
        let r = b[i*4] as u32 | ((b[i*4+1] as u32)<<8) | ((b[i*4+2] as u32)<<16) | ((b[i*4+3] as u32)<<24);
        if a[i] == r { eq += 1; }
    }
    eq as f64 / n as f64
}
fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32, u16)> = vec![
        (150, 0x008), (170, 0x000), (250, 0x001), (270, 0x000),
        (350, 0x001), (370, 0x000), (450, 0x001), (470, 0x000),
        (550, 0x001), (570, 0x000), (650, 0x001), (670, 0x000),
        (760, 0x001), (780, 0x000),
    ];
    let mut ei = 0usize;
    for f in 0..=780u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    let ref_fb = std::fs::read(".framedumps/ang_post_o/frame_00780.rgba").unwrap();
    println!("baseline peq={:.6}", peq(gba_emu::gba_framebuffer(&h), &ref_fb));

    let vram = h.0.bus.vram.clone();
    let pal = h.0.bus.palette.clone();
    let mut oam = h.0.bus.oam.clone();
    // disable spr 13-32 by setting disable bit
    for spr in 13..=32 {
        let o = spr * 8;
        oam[o+1] = (oam[o+1] & !0x01) | 0x02; // set bit 9 of attr0 (disable for non-affine)
        // attr0 is little-endian at o, o+1. bit9 is bit 1 of high byte.
        let a0 = oam[o] as u16 | ((oam[o+1] as u16)<<8);
        let a0 = (a0 & !0x100) | 0x200; // clear affine, set disable
        oam[o] = a0 as u8;
        oam[o+1] = (a0 >> 8) as u8;
    }
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
    }
    println!("hide 13-32 peq={:.6}", peq(gba_emu::gba_framebuffer(&h), &ref_fb));

    // also try only hide if mode==1
    oam = h.0.bus.oam.clone();
    for spr in 0..128 {
        let o = spr * 8;
        let a0 = oam[o] as u16 | ((oam[o+1] as u16)<<8);
        let mode = (a0 >> 10) & 3;
        if mode == 1 {
            let a0 = (a0 & !0x100) | 0x200;
            oam[o] = a0 as u8;
            oam[o+1] = (a0 >> 8) as u8;
        }
    }
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
    }
    println!("hide all mode1 peq={:.6}", peq(gba_emu::gba_framebuffer(&h), &ref_fb));
}
