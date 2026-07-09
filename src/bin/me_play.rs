fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let _ = std::fs::create_dir_all(".framedumps/me_play_e");
    // Try Start at various points after title
    for f in 0..500u32 {
        if f == 200 { gba_emu::gba_set_keys(&mut h, 0x008); }
        if f == 220 { gba_emu::gba_set_keys(&mut h, 0); }
        if f == 300 { gba_emu::gba_set_keys(&mut h, 0x001); }
        if f == 320 { gba_emu::gba_set_keys(&mut h, 0); }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if matches!(f, 199|250|350|400|499) {
            let fb = gba_emu::gba_framebuffer(&h);
            let mut b=Vec::with_capacity(fb.len()*4);
            for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
            std::fs::write(format!(".framedumps/me_play_e/frame_{:05}.rgba",f),&b).unwrap();
            use std::collections::HashSet;
            let mut s=HashSet::new();
            for &p in fb { s.insert(p); }
            println!("f{} colors={}", f, s.len());
        }
    }
}
