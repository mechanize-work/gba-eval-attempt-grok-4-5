fn main() {
    for rom_name in ["anguna","another-world","meteorain","trogdor"] {
        let rom = std::fs::read(format!("dev-roms/{}.gba", rom_name)).unwrap();
        let mut h = gba_emu::create_gba();
        gba_emu::gba_load_rom(&mut h, &rom);
        let dir = format!(".framedumps/v3_e_{}", rom_name);
        let _ = std::fs::create_dir_all(&dir);
        for f in 0..100u32 {
            gba_emu::gba_run_frame(&mut h);
            let _ = gba_emu::gba_take_audio(&mut h);
            if f == 49 || f == 99 {
                let fb = gba_emu::gba_framebuffer(&h);
                let mut b=Vec::with_capacity(fb.len()*4);
                for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
                std::fs::write(format!("{}/frame_{:05}.rgba", dir, f), &b).unwrap();
            }
        }
        println!("done {}", rom_name);
    }
}
