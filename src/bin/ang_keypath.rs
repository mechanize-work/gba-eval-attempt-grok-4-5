fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    for (label, start_f) in [("none", None), ("s150", Some(150u32))] {
        let mut h = gba_emu::create_gba();
        gba_emu::gba_load_rom(&mut h, &rom);
        let mut prev = 0x000Fu16;
        println!("== {} ==", label);
        for f in 0..300u32 {
            if start_f == Some(f) { gba_emu::gba_set_keys(&mut h, 0x008); }
            if start_f.map(|s| f == s+20).unwrap_or(false) { gba_emu::gba_set_keys(&mut h, 0); }
            gba_emu::gba_run_frame(&mut h);
            let _ = gba_emu::gba_take_audio(&mut h);
            let a = h.0.bus.ppu.bldalpha;
            if a != prev && (f < 10 || f > 140) {
                println!("  f{} ALPHA {:04X}->{:04X} keys_reg={:04X}", f, prev, a, h.0.bus.keys);
                prev = a;
            } else if a != prev {
                prev = a;
            }
        }
    }
}
