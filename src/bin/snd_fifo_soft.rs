
fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..300u32 {
        gba_emu::gba_run_frame(&mut h);
        let a = gba_emu::gba_take_audio(&mut h);
        if (f >= 240 && f <= 290) || f == 100 || f == 150 {
            let mut mx = 0i32;
            let mut sum = 0i64;
            for &s in &a { mx = mx.max((s as i32).abs()); sum += s as i64; }
            let mean = sum as f64 / a.len().max(1) as f64;
            println!("f{} {} max={} mean={:.1} n={}", f, gba_emu::gba_debug_sound(&h), mx, mean, a.len()/2);
        }
    }
}
