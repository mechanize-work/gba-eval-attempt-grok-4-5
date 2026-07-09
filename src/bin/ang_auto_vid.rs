fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let dir = ".framedumps/ang_auto_e";
    let _ = std::fs::create_dir_all(dir);
    for f in 0..300u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if matches!(f, 125|126|245|246|247|248|260|274|280|299) {
            let fb = gba_emu::gba_framebuffer(&h);
            let mut b=Vec::with_capacity(fb.len()*4);
            for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
            std::fs::write(format!("{}/frame_{:05}.rgba", dir, f), &b).unwrap();
        }
    }
    println!("done");
}
