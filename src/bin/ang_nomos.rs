fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    for f in 0..=691u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        // Before frame, if in mosaic period, clear mosaic size for experiment
        if f >= 687 {
            h.0.bus.ppu.mosaic = 0;
            // also clear mosaic enable on BGs
            for i in 0..4 { h.0.bus.ppu.bgcnt[i] &= !0x40; }
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        // re-clear after frame (game may rewrite)
        if f >= 687 {
            h.0.bus.ppu.mosaic = 0;
            for i in 0..4 { h.0.bus.ppu.bgcnt[i] &= !0x40; }
        }
        if f == 691 {
            let fb = gba_emu::gba_framebuffer(&h);
            let mut b=Vec::with_capacity(fb.len()*4);
            for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
            std::fs::write(".framedumps/ang_nomos_691.rgba", &b).unwrap();
            println!("wrote nomos 691");
        }
    }
}
