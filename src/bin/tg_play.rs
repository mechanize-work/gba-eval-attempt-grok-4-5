fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let _ = std::fs::create_dir_all(".framedumps/tg_play_e");
    for f in 0..150u32 {
        if f == 60 { gba_emu::gba_set_keys(&mut h, 0x001); }
        if f == 80 { gba_emu::gba_set_keys(&mut h, 0x000); }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if matches!(f, 50|70|90|120|149) {
            let fb = gba_emu::gba_framebuffer(&h);
            let mut b=Vec::with_capacity(fb.len()*4);
            for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
            std::fs::write(format!(".framedumps/tg_play_e/frame_{:05}.rgba", f), &b).unwrap();
        }
    }
}
