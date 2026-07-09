fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut total_pairs = 0u64;
    for f in 0..100u32 {
        gba_emu::gba_run_frame(&mut h);
        let n = gba_emu::gba_take_audio(&mut h).len() / 2;
        total_pairs += n as u64;
    }
    let cycles = gba_emu::gba_cycles(&h);
    let expected = cycles / 512;
    println!("cycles={} pairs={} expected_pairs~{} delta={}", cycles, total_pairs, expected, expected as i64 - total_pairs as i64);
    println!("samples/frame={:.4} cycles/frame={:.1}", total_pairs as f64 / 100.0, cycles as f64 / 100.0);
}
