fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut samples = Vec::new();
    for _ in 0..250 {
        gba_emu::gba_run_frame(&mut h);
        samples.extend_from_slice(&gba_emu::gba_take_audio(&mut h));
    }
    let ref_s = std::fs::read(".framedumps/ang_idle250_ref.i16").unwrap();
    let n = samples.len().min(ref_s.len()/2);
    // pearson on interleaved i16 as f64
    let mut xs=Vec::with_capacity(n);
    let mut ys=Vec::with_capacity(n);
    for i in 0..n {
        xs.push(samples[i] as f64);
        let y = i16::from_le_bytes([ref_s[i*2], ref_s[i*2+1]]) as f64;
        ys.push(y);
    }
    let mx = xs.iter().sum::<f64>()/n as f64;
    let my = ys.iter().sum::<f64>()/n as f64;
    let mut num=0.0; let mut dx=0.0; let mut dy=0.0;
    for i in 0..n {
        let a=xs[i]-mx; let b=ys[i]-my;
        num+=a*b; dx+=a*a; dy+=b*b;
    }
    let corr = num/(dx.sqrt()*dy.sqrt());
    println!("anguna idle250 pairs={} ref_pairs={} corr={:.6}", samples.len()/2, ref_s.len()/4, corr);
}
