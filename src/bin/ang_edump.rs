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
    let _ = std::fs::create_dir_all(".framedumps/ang_edump");
    for f in 0..=735u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        let mos_b = h.0.bus.ppu.mosaic;
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let mos_a = h.0.bus.ppu.mosaic;
        if (688..=700).contains(&f) || f == 735 {
            let fb = gba_emu::gba_framebuffer(&h);
            let mut b = Vec::with_capacity(fb.len()*4);
            for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
            std::fs::write(format!(".framedumps/ang_edump/frame_{:05}.rgba", f), &b).unwrap();
            println!("f{} mos {:04X}->{:04X} wrote", f, mos_b, mos_a);
        }
    }
}
