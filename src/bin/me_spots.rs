fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let _ = std::fs::create_dir_all(".framedumps/me_e2");
    let spots = [12u32, 20, 50, 76, 99, 120, 146, 147, 163, 200];
    let mut si = 0;
    for f in 0..=200u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if si < spots.len() && f == spots[si] {
            let fb = gba_emu::gba_framebuffer(&h);
            let mut b = Vec::with_capacity(fb.len()*4);
            for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
            std::fs::write(format!(".framedumps/me_e2/frame_{:05}.rgba", f), &b).unwrap();
            si += 1;
        }
    }
}
