fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let _ = std::fs::create_dir_all(".framedumps/tg_enew");
    for f in 0..=820u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 800 || f == 50 || f == 100 || f == 400 {
            let fb = gba_emu::gba_framebuffer(&h);
            let mut bytes=Vec::with_capacity(fb.len()*4);
            for &p in fb { bytes.extend_from_slice(&p.to_le_bytes()); }
            std::fs::write(format!(".framedumps/tg_enew/frame_{:05}.rgba", f), &bytes).unwrap();
        }
    }
}
