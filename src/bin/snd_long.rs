fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..1000u32 {
        gba_emu::gba_run_frame(&mut h);
        let a = gba_emu::gba_take_audio(&mut h);
        if f >= 700 && f <= 900 && f % 10 == 0 {
            let mut mx=0i32; let mut ss=0f64;
            for &s in &a { mx=mx.max((s as i32).abs()); ss+=(s as f64)*(s as f64); }
            println!("f{} {} max={} rms={:.1} n={}", f, gba_emu::gba_debug_sound(&h), mx, (ss/a.len().max(1) as f64).sqrt(), a.len()/2);
        }
    }
}
