fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut keys = 0u32;
    let mut last_h = 0u16;
    for f in 0..400u32 {
        if f == 60 { keys = 0x008; }
        if f == 64 { keys = 0; }
        gba_emu::gba_set_keys(&mut h, keys);
        gba_emu::gba_run_frame(&mut h);
        let a = &h.0.bus.apu;
        // raw IO
        let hreg = u16::from_le_bytes([h.0.bus.io[0x82], h.0.bus.io[0x83]]);
        let lreg = u16::from_le_bytes([h.0.bus.io[0x80], h.0.bus.io[0x81]]);
        if hreg != last_h || f % 50 == 0 {
            println!("f{} IO L={:04X} H={:04X} apu_H={} fifoA={} samp_last={}",
                f, lreg, hreg, gba_emu::gba_debug_sound(&h), a.fifo_a_len(),
                h.0.audio_pairs);
            last_h = hreg;
        }
    }
}
