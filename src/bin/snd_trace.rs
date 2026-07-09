fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..30u32 {
        gba_emu::gba_run_frame(&mut h);
        let n = gba_emu::gba_audio_pairs(&h);
        let s = gba_emu::gba_take_audio(&mut h);
        let peak = s.iter().map(|x| x.abs()).max().unwrap_or(0);
        let sum: i64 = s.iter().map(|&x| (x as i64).abs()).sum();
        println!("f{} pairs={} peak={} mean_abs={} rate={}", f, n, peak, if n>0 {sum/(n as i64*2)} else {0}, gba_emu::gba_audio_rate(&h));
    }
}
