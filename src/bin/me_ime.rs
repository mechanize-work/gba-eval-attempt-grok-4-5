fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    h.0.bus.evt_enable = true;
    for f in 0..20u32 {
        h.0.bus.evt_log.clear();
        let ime0 = h.0.bus.ime;
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        // log IME writes if we track them - check state
        let m = h.0.bus.intr_wait_mask;
        println!(
            "f{} ime {}->{} ie={:04X} if={:04X} halt={} iw_mask={:04X} pc={:08X} cpsr_I={}",
            f, ime0 as u8, h.0.bus.ime as u8, h.0.bus.ie, h.0.bus.if_,
            h.0.bus.halt as u8, m, h.0.cpu.r[15],
            (h.0.cpu.cpsr >> 7) & 1
        );
    }
}
