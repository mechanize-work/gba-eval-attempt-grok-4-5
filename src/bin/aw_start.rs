fn main() {
    let rom = std::fs::read("dev-roms/another-world.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let _ = std::fs::create_dir_all(".framedumps/aw_e");
    for f in 0..300u32 {
        if f == 60 { gba_emu::gba_set_keys(&mut h, 0x008); }
        if f == 80 { gba_emu::gba_set_keys(&mut h, 0); }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f == 50 || f == 100 || f == 150 || f == 200 || f == 299 {
            let fb = gba_emu::gba_framebuffer(&h);
            let mut b = Vec::with_capacity(fb.len()*4);
            for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
            std::fs::write(format!(".framedumps/aw_e/frame_{:05}.rgba", f), &b).unwrap();
            let cols = {
                use std::collections::HashSet;
                let mut s=HashSet::new();
                for &p in fb { s.insert(p); }
                s.len()
            };
            println!("f{} colors={}", f, cols);
        }
    }
}
