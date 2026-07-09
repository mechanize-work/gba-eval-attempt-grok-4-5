fn main() {
    let rom_path = std::env::args().nth(1).unwrap();
    let frames: u32 = std::env::args().nth(2).unwrap().parse().unwrap();
    let out_dir = std::env::args().nth(3).unwrap();
    let _ = std::fs::create_dir_all(&out_dir);
    let rom = std::fs::read(&rom_path).unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..frames {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f == frames - 1 || f == 50 || f == 100 || f == 150 {
            let fb = gba_emu::gba_framebuffer(&h);
            let mut bytes = Vec::with_capacity(fb.len() * 4);
            for &px in fb { bytes.extend_from_slice(&px.to_le_bytes()); }
            std::fs::write(format!("{}/frame_{:05}.rgba", out_dir, f), &bytes).unwrap();
        }
    }
}
