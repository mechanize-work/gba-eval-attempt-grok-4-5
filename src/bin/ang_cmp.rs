fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    // idle
    {
        let mut h = gba_emu::create_gba();
        gba_emu::gba_load_rom(&mut h, &rom);
        let _ = std::fs::create_dir_all(".framedumps/ang_idle_e2");
        for f in 0..300u32 {
            gba_emu::gba_run_frame(&mut h);
            let _ = gba_emu::gba_take_audio(&mut h);
            if matches!(f, 100|150|200|249|268|269|270|275|280|285|299) {
                let fb = gba_emu::gba_framebuffer(&h);
                let mut b=Vec::with_capacity(fb.len()*4);
                for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
                std::fs::write(format!(".framedumps/ang_idle_e2/frame_{:05}.rgba", f), &b).unwrap();
            }
        }
    }
    // Start@150 hold 20
    {
        let mut h = gba_emu::create_gba();
        gba_emu::gba_load_rom(&mut h, &rom);
        let _ = std::fs::create_dir_all(".framedumps/ang_s150_e");
        for f in 0..220u32 {
            if f == 150 { gba_emu::gba_set_keys(&mut h, 0x008); }
            if f == 170 { gba_emu::gba_set_keys(&mut h, 0x000); }
            gba_emu::gba_run_frame(&mut h);
            let _ = gba_emu::gba_take_audio(&mut h);
            if matches!(f, 149|150|160|170|180|200|219) {
                let fb = gba_emu::gba_framebuffer(&h);
                let mut b=Vec::with_capacity(fb.len()*4);
                for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
                std::fs::write(format!(".framedumps/ang_s150_e/frame_{:05}.rgba", f), &b).unwrap();
                use std::collections::HashSet;
                let mut s=HashSet::new();
                for &p in fb { s.insert(p & 0x00FFFFFF); }
                println!("s150 e f{} uniq={}", f, s.len());
            }
        }
    }
    // A@120 hold 10
    {
        let mut h = gba_emu::create_gba();
        gba_emu::gba_load_rom(&mut h, &rom);
        let _ = std::fs::create_dir_all(".framedumps/ang_a120_e");
        for f in 0..200u32 {
            if f == 120 { gba_emu::gba_set_keys(&mut h, 0x001); }
            if f == 130 { gba_emu::gba_set_keys(&mut h, 0x000); }
            gba_emu::gba_run_frame(&mut h);
            let _ = gba_emu::gba_take_audio(&mut h);
            if matches!(f, 119|120|140|160|180|199) {
                let fb = gba_emu::gba_framebuffer(&h);
                let mut b=Vec::with_capacity(fb.len()*4);
                for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
                std::fs::write(format!(".framedumps/ang_a120_e/frame_{:05}.rgba", f), &b).unwrap();
                use std::collections::HashSet;
                let mut s=HashSet::new();
                for &p in fb { s.insert(p & 0x00FFFFFF); }
                println!("a120 e f{} uniq={}", f, s.len());
            }
        }
    }
}
