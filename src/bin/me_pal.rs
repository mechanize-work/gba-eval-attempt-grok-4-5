fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..80u32 {
        gba_emu::gba_run_frame(&mut h);
        if (54..=60).contains(&f) || (9..=13).contains(&f) {
            // print via debug_ppu
            print!("{}", gba_emu::gba_debug_ppu(&h));
            println!(" -- f{}", f);
            let s = gba_emu::gba_debug_state(&h, f);
            println!("  {}", s);
        }
    }
}
