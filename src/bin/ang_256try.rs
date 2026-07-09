fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    let oracle = std::fs::read(".framedumps/ang_fine_s/frame_00691.rgba").unwrap();
    let o: Vec<u32> = oracle.chunks(4).map(|c| u32::from_le_bytes([c[0],c[1],c[2],c[3]])).collect();
    for f in 0..=691u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        if f == 691 {
            // force 256-color on BG2 and BG3
            h.0.bus.ppu.bgcnt[2] |= 0x80;
            h.0.bus.ppu.bgcnt[3] |= 0x80;
            let vram = h.0.bus.vram.clone();
            let pal = h.0.bus.palette.clone();
            let oam = h.0.bus.oam.clone();
            for line in 0..160u16 {
                h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
            }
            let fb = gba_emu::gba_framebuffer(&h);
            let mut eq=0u32;
            for i in 0..240*160 { if fb[i]==o[i] { eq+=1; } }
            println!("256col peq={:.6} (16,45)={:08X} o={:08X}", eq as f64/(240.0*160.0), fb[45*240+16], o[45*240+16]);
            return;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
}
