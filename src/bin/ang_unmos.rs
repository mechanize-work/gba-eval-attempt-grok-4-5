/// Render f691 with mosaic forced off and compare to oracle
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
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        if f == 691 {
            // clear mosaic bits on all BGs and MOS reg
            for bg in 0..4 {
                h.0.bus.ppu.bgcnt[bg] &= !0x40;
            }
            h.0.bus.ppu.mosaic = 0;
            let vram = h.0.bus.vram.clone();
            let pal = h.0.bus.palette.clone();
            let oam = h.0.bus.oam.clone();
            for line in 0..160u16 {
                h.0.bus.ppu.render_scanline(line, &vram, &pal, &oam);
            }
            let fb = gba_emu::gba_framebuffer(&h);
            let mut eq=0u32;
            let mut gold_match=0u32;
            let mut gold_o=0u32;
            for i in 0..240*160 {
                if fb[i]==o[i] { eq+=1; }
                let or = o[i]&0xFF; let og=(o[i]>>8)&0xFF; let ob=(o[i]>>16)&0xFF;
                if or==198 && og==181 && ob==132 {
                    gold_o+=1;
                    if fb[i]==o[i] { gold_match+=1; }
                }
            }
            println!("no-mosaic peq={:.6} gold_oracle={} gold_matched={}", eq as f64/(240.0*160.0), gold_o, gold_match);
            // check pixel (16,45)
            let i=45*240+16;
            println!("(16,45) emu={:08X} oracle={:08X}", fb[i], o[i]);
            return;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
}
