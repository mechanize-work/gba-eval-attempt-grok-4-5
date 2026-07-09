fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let _ = std::fs::create_dir_all(".framedumps/ang_long_e");
    let mut events = Vec::new();
    let txt = std::fs::read_to_string(".framedumps/ang_long_events.txt").unwrap();
    for line in txt.lines() {
        let mut sp = line.split_whitespace();
        let f: u32 = sp.next().unwrap().parse().unwrap();
        let k = u32::from_str_radix(sp.next().unwrap().trim_start_matches("0x"), 16).unwrap();
        events.push((f, k));
    }
    let spots = [400u32, 500, 550, 600, 650, 700, 750];
    let mut ei = 0;
    let mut keys = 0u32;
    for f in 0..800u32 {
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
            std::fs::write(format!(".framedumps/ang_long_e/frame_{:05}.rgba", f), &b).unwrap();
            use std::collections::HashSet;
            let mut s = HashSet::new();
            for &p in fb { s.insert(p & 0x00FFFFFF); }
            println!("emu f{} uniq={}", f, s.len());
        }
    }
}
