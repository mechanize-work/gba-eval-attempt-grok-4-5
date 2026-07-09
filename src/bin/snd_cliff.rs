
fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..130u32 {
        gba_emu::gba_run_frame(&mut h);
        if f >= 100 && f <= 120 {
            println!("f{} {}", f, gba_emu::gba_debug_sound(&h));
            // also take audio energy
            let a = gba_emu::gba_take_audio(&mut h);
            let mut ss=0f64; let mut mx=0i32;
            for &s in &a { let v=s as i32; mx=mx.max(v.abs()); ss+=(v as f64)*(v as f64); }
            println!("  pairs={} max={} rms={:.1}", a.len()/2, mx, (ss/a.len().max(1) as f64).sqrt());
        } else {
            let _ = gba_emu::gba_take_audio(&mut h);
        }
    }
}
