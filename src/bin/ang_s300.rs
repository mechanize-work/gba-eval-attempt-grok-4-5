fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let _ = std::fs::create_dir_all(".framedumps/ang_s300_e");
    for f in 0..400u32 {
        if f == 300 { gba_emu::gba_set_keys(&mut h, 0x008); }
        if f == 320 { gba_emu::gba_set_keys(&mut h, 0x000); }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if matches!(f, 50 | 100 | 250 | 299 | 300 | 320 | 350 | 399) {
            let fb = gba_emu::gba_framebuffer(&h);
            let mut b = Vec::with_capacity(fb.len()*4);
            for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
            std::fs::write(format!(".framedumps/ang_s300_e/frame_{:05}.rgba", f), &b).unwrap();
            let uniq = {
                use std::collections::HashSet;
                let mut s=HashSet::new();
                for &p in fb { s.insert(p & 0x00FFFFFF); }
                s.len()
            };
            println!("f{} uniq={}", f, uniq);
        }
    }
}
