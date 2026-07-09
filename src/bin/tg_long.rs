fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let _ = std::fs::create_dir_all(".framedumps/tg_long_e");
    let spots = [100u32, 400, 700, 850, 900, 999];
    let mut si = 0;
    for f in 0..1000u32 {
        if f == 60 { gba_emu::gba_set_keys(&mut h, 0x001); }
        if f == 80 { gba_emu::gba_set_keys(&mut h, 0x000); }
        if f == 200 { gba_emu::gba_set_keys(&mut h, 0x010); }
        if f == 250 { gba_emu::gba_set_keys(&mut h, 0x000); }
        if f == 500 { gba_emu::gba_set_keys(&mut h, 0x001); }
        if f == 520 { gba_emu::gba_set_keys(&mut h, 0x000); }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if si < spots.len() && f == spots[si] {
            let fb = gba_emu::gba_framebuffer(&h);
            let mut b = Vec::with_capacity(fb.len()*4);
            for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
            std::fs::write(format!(".framedumps/tg_long_e/frame_{:05}.rgba", f), &b).unwrap();
            si += 1;
        }
    }
}
