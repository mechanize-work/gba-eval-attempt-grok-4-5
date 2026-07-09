fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut prev = 0usize;
    for f in 0..350u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 200 && f % 5 == 0 || f >= 240 {
            let fb = gba_emu::gba_framebuffer(&h);
            use std::collections::HashSet;
            let mut s = HashSet::new();
            for &p in fb { s.insert(p & 0x00FFFFFF); }
            let u = s.len();
            if u != prev {
                println!("f{} uniq {} -> {}", f, prev, u);
                prev = u;
            }
        }
    }
}
