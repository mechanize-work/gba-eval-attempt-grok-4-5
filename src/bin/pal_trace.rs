fn main() {
    let rom = std::fs::read(std::env::args().nth(1).unwrap_or_else(|| "dev-roms/meteorain.gba".into())).unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..90u32 {
        gba_emu::gba_run_frame(&mut h);
        if f <= 14 || (54..=80).contains(&f) {
            let pal = gba_emu::gba_debug_pal(&h);
            let first = pal.lines().take(3).collect::<Vec<_>>().join(" | ");
            println!("f{} DISPCNT={:04X} {}", f, gba_emu::gba_dispcnt(&h), first);
        }
    }
}
