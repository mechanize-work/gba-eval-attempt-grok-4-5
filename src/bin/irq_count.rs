fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut vb = 0u32;
    for f in 0..280u32 {
        let if0 = h.0.bus.if_;
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        // approximate: if IE has vblank and we ran frame, count
        vb += 1;
        if f == 279 {
            println!("frames={} IE={:04X} IME={} TM0reload={:04X} TM0ctrl={:04X}", f+1, h.0.bus.ie, h.0.bus.ime, h.0.bus.tm_reload[0], h.0.bus.tm_ctrl[0]);
        }
    }
    let _ = vb;
}
