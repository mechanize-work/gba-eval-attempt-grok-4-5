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
    let vram = h.0.bus.vram.clone();
    let pal = h.0.bus.palette.clone();
    let oam = h.0.bus.oam.clone();
    // Preserve regs, disable mosaic bits, re-render
    for bg in 0..4 {
        h.0.bus.ppu.bgcnt[bg] &= !0x40;
    }
    h.0.bus.ppu.mosaic = 0;
    // keep dispcnt and blend as-is
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
    }
    let fb = gba_emu::gba_framebuffer(&h);
    let mut b = Vec::with_capacity(fb.len() * 4);
    for &p in fb {
        b.extend_from_slice(&p.to_le_bytes());
    }
    std::fs::write(".framedumps/ang_raw691.rgba", &b).unwrap();
    // also BG2 only nomos no blend, BG3 only nomos no blend
    for (tag, disc, bld) in [("bg2", 0x0400u16, 0u16), ("bg3", 0x0800, 0), ("all", 0x0D00, 0x2044)] {
        h.0.bus.ppu.dispcnt = disc;
        h.0.bus.ppu.bldcnt = bld;
        for bg in 0..4 { h.0.bus.ppu.bgcnt[bg] &= !0x40; }
        for line in 0..160u16 {
            h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
        }
        let fb = gba_emu::gba_framebuffer(&h);
        let mut b = Vec::with_capacity(fb.len() * 4);
        for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
        std::fs::write(format!(".framedumps/ang_raw691_{}.rgba", tag), &b).unwrap();
        println!("wrote {}", tag);
    }
}
