/// Sweep phase_advance_nudge amounts; print post-cliff corr proxy (rms timeline).
/// We can't load oracle in-process easily; emit audio for offline corr.
fn main() {
    let amt: usize = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(17);
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    // Patch: we need to change nudge amount - use env via modifying after detecting
    // Instead: monkey by re-running with different binary builds.
    // Simpler: call phase_advance with custom amount by intercepting - can't.
    // Just dump audio; caller rebuilds with different N.
    let mut all = Vec::new();
    for _ in 0..1000u32 {
        gba_emu::gba_run_frame(&mut h);
        all.extend_from_slice(&gba_emu::gba_take_audio(&mut h));
    }
    let path = format!(".framedumps/tg_nudge_{}.i16", amt);
    let mut bytes = Vec::with_capacity(all.len()*2);
    for &s in &all { bytes.extend_from_slice(&s.to_le_bytes()); }
    std::fs::write(&path, &bytes).unwrap();
    println!("wrote {} pairs {}", path, all.len()/2);
}
