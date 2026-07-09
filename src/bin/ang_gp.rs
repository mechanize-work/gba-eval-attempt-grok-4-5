fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let dir = ".framedumps/ang_gp_e";
    let _ = std::fs::create_dir_all(dir);
    for f in 0..400u32 {
        if f == 150 { gba_emu::gba_set_keys(&mut h, 0x008); }
        if f == 170 { gba_emu::gba_set_keys(&mut h, 0x000); }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        // dump every 10 frames after 140
        if f >= 140 && f % 10 == 9 || matches!(f, 149|150|151|160|170|180|190|199|249|299|349|399) {
            let fb = gba_emu::gba_framebuffer(&h);
            let mut b=Vec::with_capacity(fb.len()*4);
            for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
            std::fs::write(format!("{}/frame_{:05}.rgba", dir, f), &b).unwrap();
        }
    }
    println!("done");
}
