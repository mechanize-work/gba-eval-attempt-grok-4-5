fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut prev = gba_emu::gba_cycles(&h);
    let mut total_samp = 0u64;
    for f in 0..50u32 {
        gba_emu::gba_run_frame(&mut h);
        let c = gba_emu::gba_cycles(&h);
        let dc = c - prev;
        prev = c;
        let n = gba_emu::gba_take_audio(&mut h).len() / 2;
        total_samp += n as u64;
        if f < 5 || f % 10 == 0 {
            println!("f{} dcycles={} samples={} total_samp={}", f, dc, n, total_samp);
        }
    }
    println!("avg samples/frame={:.4}", total_samp as f64 / 50.0);
    println!("expected 548.625, cycles/frame should be 280896");
}
