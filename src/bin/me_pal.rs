fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..=100u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let pal0 = u16::from_le_bytes([h.0.bus.palette[0], h.0.bus.palette[1]]);
        if pal0 != 0 || f % 10 == 0 || (45..=60).contains(&f) {
            let fb = gba_emu::gba_framebuffer(&h);
            let mut nonzero = 0u32;
            for &p in fb.iter().take(100) {
                if p & 0xFFFFFF != 0 { nonzero += 1; }
            }
            println!("f{} pal0={:04X} dispcnt={:04X} fb_nonzero_sample={}", f, pal0, h.0.bus.ppu.dispcnt, nonzero);
        }
    }
}
