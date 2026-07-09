/// Sample IME/IF/vc many times during f805-810 by running partial frames via cycle targets.
fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    // Run full frames to 804
    for _ in 0..805u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    // Now instrument: after each full frame print; also use debug if available
    // Peek every instruction is hard; use bus.cycles and run_frame with internal state.
    // Instead dump IME transitions by polling after small cycle advances via public API only.
    // We only have run_frame. Print end-of-frame and use gba_debug_state.
    for f in 805..=812u32 {
        // Before frame
        let b = &h.0.bus;
        println!(
            "pre f{} vc={} IME={} IE={:04X} IF={:04X} halt={} iwmask={:04X} cpsrI={} mode={:02X} cyc={}",
            f, b.ppu.vcount, b.ime as u8, b.ie, b.if_,
            b.halt as u8, b.intr_wait_mask,
            (h.0.cpu.cpsr >> 7) & 1, h.0.cpu.cpsr & 0x1F, b.cycles
        );
        gba_emu::gba_run_frame(&mut h);
        let b = &h.0.bus;
        println!(
            "post f{} vc={} IME={} IE={:04X} IF={:04X} halt={} iwmask={:04X} d1={:08X} d2={:08X}",
            f, b.ppu.vcount, b.ime as u8, b.ie, b.if_,
            b.halt as u8, b.intr_wait_mask,
            b.dma_src[1], b.dma_src[2]
        );
        let _ = gba_emu::gba_take_audio(&mut h);
    }
}
