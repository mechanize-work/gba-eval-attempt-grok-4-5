fn main() {
    let rom = std::fs::read("dev-roms/xniq.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let _ = std::fs::create_dir_all(".framedumps/xniq_e");
    for f in 0..100u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f % 25 == 24 || f == 0 || f == 49 || f == 99 {
            let fb = gba_emu::gba_framebuffer(&h);
            let mut b = Vec::with_capacity(fb.len()*4);
            for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
            std::fs::write(format!(".framedumps/xniq_e/frame_{:05}.rgba", f), &b).unwrap();
            // uniq
            let mut s = std::collections::HashSet::new();
            for &p in fb { s.insert(p & 0xFFFFFF); }
            println!("f{} uniq={} DISPCNT={:04X}", f, s.len(), h.0.bus.ppu.dispcnt);
        }
    }
}
