fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut prev = 0x000Fu16;
    for f in 0..300u32 {
        // NO keys
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let a = h.0.bus.ppu.bldalpha;
        if a != prev {
            println!("f{} ALPHA {:04X} -> {:04X}", f, prev, a);
            prev = a;
        }
    }
}
