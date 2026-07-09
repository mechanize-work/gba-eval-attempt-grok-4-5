fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let _ = std::fs::create_dir_all(".framedumps/me_long_e");
    for f in 0..401u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f == 199 || f == 399 {
            let fb = gba_emu::gba_framebuffer(&h);
            let mut b = Vec::with_capacity(fb.len() * 4);
            for &p in fb {
                b.extend_from_slice(&p.to_le_bytes());
            }
            std::fs::write(format!(".framedumps/me_long_e/frame_{:05}.rgba", f), &b).unwrap();
        }
    }
    println!("done");
}
