fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..200u32 {
        if f == 150 { gba_emu::gba_set_keys(&mut h, 0x008); }
        if f == 170 { gba_emu::gba_set_keys(&mut h, 0x000); }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 145 && f <= 165 || f == 100 || f == 200 {
            let b = &h.0.bus;
            println!(
                "f{} IE={:04X} IME={} IF={:04X} DISPCNT={:04X} TM0={:04X}/{:04X}c{:04X} TM1={:04X}/{:04X}c{:04X} TM2={:04X}/{:04X}c{:04X} TM3={:04X}/{:04X}c{:04X} BLDCNT={:04X} BLDY={:04X} ALPHA={:04X} iwmask={:04X}",
                f, b.ie, b.ime as u8, b.if_, b.ppu.dispcnt,
                b.tm_counter[0], b.tm_reload[0], b.tm_ctrl[0],
                b.tm_counter[1], b.tm_reload[1], b.tm_ctrl[1],
                b.tm_counter[2], b.tm_reload[2], b.tm_ctrl[2],
                b.tm_counter[3], b.tm_reload[3], b.tm_ctrl[3],
                b.ppu.bldcnt, b.ppu.bldy, b.ppu.bldalpha, b.intr_wait_mask
            );
        }
    }
}
