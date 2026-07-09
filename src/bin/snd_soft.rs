fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..300u32 {
        gba_emu::gba_run_frame(&mut h);
        let a = gba_emu::gba_take_audio(&mut h);
        if f >= 210 && f <= 280 && f % 5 == 0 {
            let mut ss=0f64; let mut mx=0i32;
            for &s in &a { let v=s as i32; mx=mx.max(v.abs()); ss+=(v as f64)*(v as f64); }
            println!("f{} {} pairs={} max={} rms={:.1}", f, gba_emu::gba_debug_sound(&h), a.len()/2, mx, (ss/a.len().max(1) as f64).sqrt());
        }
    }
}
