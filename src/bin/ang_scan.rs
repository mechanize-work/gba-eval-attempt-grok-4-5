fn exp(c: u16) -> (u8,u8,u8) {
    let r = (c & 31) as u8;
    let g = ((c >> 5) & 31) as u8;
    let b = ((c >> 10) & 31) as u8;
    ((r << 3) | (r >> 2), (g << 3) | (g >> 2), (b << 3) | (b >> 2))
}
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
    // Render BG3 only, no mosaic
    h.0.bus.ppu.dispcnt = 0x0800;
    h.0.bus.ppu.bldcnt = 0;
    h.0.bus.ppu.bgcnt[3] &= !0x40;
    h.0.bus.ppu.mosaic = 0;
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
    }
    let fb = gba_emu::gba_framebuffer(&h);
    println!("BG3 nomos y=45 x=0..120:");
    for x in 0..120 {
        let p = fb[45 * 240 + x] & 0xFFFFFF;
        if x % 15 == 0 { print!("|"); }
        print!("{:06X} ", p);
        if x % 15 == 14 { println!(); }
    }
    println!("\nBG3 nomos y=45 x=75..95:");
    for x in 75..95 {
        let p = fb[45 * 240 + x] & 0xFFFFFF;
        println!("  x={}: {:06X}", x, p);
    }
    // With mosaic 00EE
    h.0.bus.ppu.bgcnt[3] |= 0x40;
    h.0.bus.ppu.mosaic = 0x00EE;
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
    }
    let fb = gba_emu::gba_framebuffer(&h);
    println!("BG3 mosEE y=45 x=75..95:");
    for x in 75..95 {
        let p = fb[45 * 240 + x] & 0xFFFFFF;
        println!("  x={}: {:06X}", x, p);
    }
}
