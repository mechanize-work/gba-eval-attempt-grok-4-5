fn dump(rom: &str, out: &str, frames: u32) {
    let data = std::fs::read(rom).unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &data);
    let mut all = Vec::new();
    for _ in 0..frames {
        gba_emu::gba_run_frame(&mut h);
        all.extend_from_slice(&gba_emu::gba_take_audio(&mut h));
    }
    let mut bytes = Vec::with_capacity(all.len() * 2);
    for &s in &all {
        bytes.extend_from_slice(&s.to_le_bytes());
    }
    std::fs::write(out, &bytes).unwrap();
    println!("{rom} pairs {}", all.len() / 2);
}
fn main() {
    dump("dev-roms/meteorain.gba", ".framedumps/me300_emu.i16", 300);
    dump("dev-roms/another-world.gba", ".framedumps/aw300_emu.i16", 300);
    dump("dev-roms/xniq.gba", ".framedumps/xniq300_emu.i16", 300);
}
