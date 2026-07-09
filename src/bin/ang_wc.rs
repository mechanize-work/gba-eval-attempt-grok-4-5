fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut prev = h.0.bus.waitcnt;
    for f in 0..150u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let w = h.0.bus.waitcnt;
        if w != prev || f < 5 || f % 30 == 0 {
            println!("f{} waitcnt={:04X} pen={} boot_f={}", f, w, h.0.bus.waitcnt_pen_frames, h.0.bus.boot_phase_cycles/280896);
            prev = w;
        }
    }
}
