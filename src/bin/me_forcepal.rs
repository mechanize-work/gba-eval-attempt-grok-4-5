fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let _ = std::fs::create_dir_all(".framedumps/me_force");
    for f in 0..100u32 {
        gba_emu::gba_run_frame(&mut h);
        if f == 12 {
            // force backdrop blue after f12
            h.0.bus.palette[0] = 0x00;
            h.0.bus.palette[1] = 0x08;
        }
        let _ = gba_emu::gba_take_audio(&mut h);
        if matches!(f, 12|13|20|50|80|99) {
            let fb = gba_emu::gba_framebuffer(&h);
            let mut b=Vec::with_capacity(fb.len()*4);
            for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
            std::fs::write(format!(".framedumps/me_force/frame_{:05}.rgba", f), &b).unwrap();
            use std::collections::HashSet;
            let mut s=HashSet::new();
            for &p in fb { s.insert(p & 0x00FFFFFF); }
            println!("f{} uniq={} pal0={:04X}", f, s.len(),
                u16::from_le_bytes([h.0.bus.palette[0], h.0.bus.palette[1]]));
        }
    }
}
