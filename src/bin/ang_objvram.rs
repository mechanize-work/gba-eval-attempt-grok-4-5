fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    // tile 163 at 0x10000 + 163*32 for 16-color
    let base = 0x10000 + 163 * 32;
    let mut prev_nz = 0usize;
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
        if f >= 730 && f <= 780 {
            // count non-zero in tile 163 region (64 tiles for 64x64 = 64*32 = 2048 bytes)
            let region = &h.0.bus.vram[base..base+2048];
            let nz = region.iter().filter(|&&b| b != 0).count();
            if nz != prev_nz || f == 730 || f == 760 || f == 780 {
                println!("f{} tile163.. region nz={}/2048 first16={:02x?}", f, nz, &region[..16]);
                prev_nz = nz;
            }
        }
    }
    // Also: is the sprite using 256-color?
    // a0 bit 13 = 0x2000: 0494 & 0x2000 = 0 → 16 color
}
