fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let _ = std::fs::create_dir_all(".framedumps/ang_play_e");
    let events = [
        (150u32, 0x008u32), (170, 0), (220, 0x001), (230, 0),
        (300, 0x001), (310, 0), (350, 0x001), (360, 0),
    ];
    let spots = [149u32, 180, 220, 250, 300, 340, 380, 420];
    let mut ei = 0;
    let mut keys = 0u32;
    for f in 0..450u32 {
        while ei < events.len() && events[ei].0 == f {
            keys = events[ei].1;
            gba_emu::gba_set_keys(&mut h, keys);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if spots.contains(&f) {
            let fb = gba_emu::gba_framebuffer(&h);
            let mut b = Vec::with_capacity(fb.len()*4);
            for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
            std::fs::write(format!(".framedumps/ang_play_e/frame_{:05}.rgba", f), &b).unwrap();
            use std::collections::HashSet;
            let mut s = HashSet::new();
            for &p in fb { s.insert(p & 0x00FFFFFF); }
            println!("emu f{} uniq={} keys={:03x}", f, s.len(), keys);
        }
    }
}
