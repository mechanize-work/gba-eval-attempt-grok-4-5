fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let _ = std::fs::create_dir_all(".framedumps/ang_long_e");
    let spots = [200u32, 400, 600, 800, 999];
    let mut si = 0;
    for f in 0..1000u32 {
        // Start menu, confirm, walk around
        if f == 150 { gba_emu::gba_set_keys(&mut h, 0x008); }
        if f == 170 { gba_emu::gba_set_keys(&mut h, 0x000); }
        if f == 220 { gba_emu::gba_set_keys(&mut h, 0x001); }
        if f == 240 { gba_emu::gba_set_keys(&mut h, 0x000); }
        if f == 300 { gba_emu::gba_set_keys(&mut h, 0x010); } // R
        if f == 400 { gba_emu::gba_set_keys(&mut h, 0x000); }
        if f == 450 { gba_emu::gba_set_keys(&mut h, 0x040); } // U
        if f == 550 { gba_emu::gba_set_keys(&mut h, 0x000); }
        if f == 600 { gba_emu::gba_set_keys(&mut h, 0x001); }
        if f == 620 { gba_emu::gba_set_keys(&mut h, 0x000); }
        if f == 700 { gba_emu::gba_set_keys(&mut h, 0x020); } // L
        if f == 800 { gba_emu::gba_set_keys(&mut h, 0x000); }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if si < spots.len() && f == spots[si] {
            let fb = gba_emu::gba_framebuffer(&h);
            let mut b = Vec::with_capacity(fb.len()*4);
            for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
            std::fs::write(format!(".framedumps/ang_long_e/frame_{:05}.rgba", f), &b).unwrap();
            si += 1;
        }
    }
    println!("done");
}
