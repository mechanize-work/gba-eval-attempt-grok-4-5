fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let _ = std::fs::create_dir_all(".framedumps/ang_idle_e");
    for f in 0..250u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if matches!(f, 100 | 150 | 200 | 249) {
            let fb = gba_emu::gba_framebuffer(&h);
            let mut bytes = Vec::with_capacity(fb.len()*4);
            for &p in fb { bytes.extend_from_slice(&p.to_le_bytes()); }
            std::fs::write(format!(".framedumps/ang_idle_e/frame_{:05}.rgba", f), &bytes).unwrap();
        }
    }
}
