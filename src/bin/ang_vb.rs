fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..200u32 {
        if f == 150 { gba_emu::gba_set_keys(&mut h, 0x008); }
        if f == 170 { gba_emu::gba_set_keys(&mut h, 0x000); }
        let c0 = h.0.bus.cycles;
        // approximate: run frame and look at debug
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 145 && f <= 165 {
            println!("f{} cyc_delta={} {}", f, h.0.bus.cycles-c0, gba_emu::gba_debug_state(&h));
        }
    }
}
