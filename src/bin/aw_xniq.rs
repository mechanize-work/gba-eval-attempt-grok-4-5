fn main() {
    for rom_name in ["another-world", "xniq"] {
        let rom = std::fs::read(format!("dev-roms/{}.gba", rom_name)).unwrap();
        let mut h = gba_emu::create_gba();
        gba_emu::gba_load_rom(&mut h, &rom);
        let dir = format!(".framedumps/{}_e200", rom_name);
        let _ = std::fs::create_dir_all(&dir);
        for f in 0..200u32 {
            gba_emu::gba_run_frame(&mut h);
            let _ = gba_emu::gba_take_audio(&mut h);
            if matches!(f, 50|99|149|199) {
                let fb = gba_emu::gba_framebuffer(&h);
                let mut b=Vec::with_capacity(fb.len()*4);
                for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
                std::fs::write(format!("{}/frame_{:05}.rgba", dir, f), &b).unwrap();
                use std::collections::HashSet;
                let mut s=HashSet::new();
                for &p in fb { s.insert(p & 0x00FFFFFF); }
                println!("{} f{} uniq={}", rom_name, f, s.len());
            }
        }
    }
}
