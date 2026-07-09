fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    // Hook: count by sampling halt transitions is hard; count bios flag sets via iwram
    let mut prev_flags = 0u16;
    let mut flag_sets = 0u32;
    let mut iw_entries = 0u32;
    for f in 0..200u32 {
        if f == 150 { gba_emu::gba_set_keys(&mut h, 0x008); }
        if f == 170 { gba_emu::gba_set_keys(&mut h, 0x000); }
        let c0 = h.0.bus.cycles;
        // run with mid-frame sampling via many small... just full frame
        let flags_before = u16::from_le_bytes([h.0.bus.iwram[0x7FF8], h.0.bus.iwram[0x7FF9]]);
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let flags_after = u16::from_le_bytes([h.0.bus.iwram[0x7FF8], h.0.bus.iwram[0x7FF9]]);
        let dc = h.0.bus.cycles - c0;
        if f >= 145 && f <= 170 {
            println!("f{} cyc={} flags {:04X}->{$:04X} halt={} iwmask={:04X} ALPHA={:04X}",
                f, dc, flags_before, flags_after, h.0.bus.halt as u8, h.0.bus.intr_wait_mask, h.0.bus.ppu.bldalpha);
        }
    }
}
