fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut total = 0u64;
    for f in 0..900u32 {
        gba_emu::gba_run_frame(&mut h);
        let a = gba_emu::gba_take_audio(&mut h);
        let n = a.len()/2;
        total += n as u64;
        if f >= 780 && f <= 830 {
            let mx = a.iter().map(|&s| (s as i32).abs()).max().unwrap_or(0);
            println!("f{} pairs={} total={} max={} {}", f, n, total, mx, gba_emu::gba_debug_sound(&h));
        }
    }
}
