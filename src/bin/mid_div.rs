fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..815u32 {
        // run with per-line audio check - use normal frame then inspect
        gba_emu::gba_run_frame(&mut h);
        let a = gba_emu::gba_take_audio(&mut h);
        if f == 811 || f == 812 {
            // find first divergence in stereo pairs
            let mut first = None;
            let mut count = 0;
            let mut maxd = 0i32;
            for i in (0..a.len()).step_by(2) {
                let l = a[i] as i32;
                let r = a[i + 1] as i32;
                let d = (l - r).abs();
                if d > 50 {
                    count += 1;
                    if first.is_none() { first = Some((i/2, l, r)); }
                    maxd = maxd.max(d);
                }
            }
            println!("f{} first_div={:?} count={} maxd={} n={}", f, first, count, maxd, a.len()/2);
            // print first 30 pairs around first div
            if let Some((idx,_,_)) = first {
                let start = idx.saturating_sub(5);
                for j in start..(start+40).min(a.len()/2) {
                    println!("  s{} L={} R={}", j, a[j*2], a[j*2+1]);
                }
            }
        }
    }
}
