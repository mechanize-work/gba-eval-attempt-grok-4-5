fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    // Start@150
    {
        let mut h = gba_emu::create_gba();
        gba_emu::gba_load_rom(&mut h, &rom);
        let _ = std::fs::create_dir_all(".framedumps/ang_s150_e");
        for f in 0..220u32 {
            if f == 150 { gba_emu::gba_set_keys(&mut h, 0x008); }
            if f == 170 { gba_emu::gba_set_keys(&mut h, 0x000); }
            gba_emu::gba_run_frame(&mut h);
            let _ = gba_emu::gba_take_audio(&mut h);
            if matches!(f, 149|150|160|170|180|190|200|219) {
                let fb = gba_emu::gba_framebuffer(&h);
                let mut b=Vec::with_capacity(fb.len()*4);
                for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
                std::fs::write(format!(".framedumps/ang_s150_e/frame_{:05}.rgba", f), &b).unwrap();
            }
        }
    }
    // A@120
    {
        let mut h = gba_emu::create_gba();
        gba_emu::gba_load_rom(&mut h, &rom);
        let _ = std::fs::create_dir_all(".framedumps/ang_a120_e");
        for f in 0..200u32 {
            if f == 120 { gba_emu::gba_set_keys(&mut h, 0x001); }
            if f == 130 { gba_emu::gba_set_keys(&mut h, 0x000); }
            gba_emu::gba_run_frame(&mut h);
            let _ = gba_emu::gba_take_audio(&mut h);
            if matches!(f, 119|120|140|150|160|180|199) {
                let fb = gba_emu::gba_framebuffer(&h);
                let mut b=Vec::with_capacity(fb.len()*4);
                for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
                std::fs::write(format!(".framedumps/ang_a120_e/frame_{:05}.rgba", f), &b).unwrap();
            }
        }
    }
}
