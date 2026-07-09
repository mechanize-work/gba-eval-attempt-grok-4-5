fn main() {
    for name in ["anguna","another-world","meteorain","trogdor","xniq"] {
        let rom = std::fs::read(format!("dev-roms/{}.gba", name)).unwrap();
        let mut h = gba_emu::create_gba();
        gba_emu::gba_load_rom(&mut h, &rom);
        let mut all = Vec::new();
        let mut first_nz = None;
        for f in 0..200u32 {
            gba_emu::gba_run_frame(&mut h);
            let a = gba_emu::gba_take_audio(&mut h);
            if first_nz.is_none() {
                if a.iter().any(|&s| s != 0) { first_nz = Some(f); }
            }
            all.extend_from_slice(&a);
        }
        let mut mx=0i32; let mut ss=0f64;
        for &s in &all { mx=mx.max((s as i32).abs()); ss+=(s as f64)*(s as f64); }
        println!("{} pairs={} max={} rms={:.1} first_nz_frame={:?}",
            name, all.len()/2, mx, (ss/all.len().max(1) as f64).sqrt(), first_nz);
    }
}
