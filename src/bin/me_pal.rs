//! Meteorain palette / frame diagnostic.
fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let max: u32 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(80);
    for f in 0..max {
        gba_emu::gba_run_frame(&mut h);
        if (9..=13).contains(&f) || (74..=78).contains(&f) || (145..=165).contains(&f) {
            print!("{}", gba_emu::gba_debug_ppu(&h));
            println!(" -- f{}", f);
            println!("  {}", gba_emu::gba_debug_state(&h, f));
        }
    }
}
