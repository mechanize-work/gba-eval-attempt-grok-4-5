
fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..280u32 {
        gba_emu::gba_run_frame(&mut h);
        if f == 50 || f == 100 || f == 200 || f == 250 || f == 260 || f == 270 {
            println!("f{} {}", f, gba_emu::gba_debug_sound(&h));
            // also dump raw mix-ish from audio
            let a = gba_emu::gba_take_audio(&mut h);
            let mut sum=0i64; let mut n=0i64;
            for &s in &a { sum += s as i64; n+=1; }
            println!("  audio pairs={} mean={:.2}", a.len()/2, sum as f64 / n.max(1) as f64);
        } else {
            let _ = gba_emu::gba_take_audio(&mut h);
        }
    }
}
