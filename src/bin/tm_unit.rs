// Can't easily unit test without public API. Use anguna and track.
// Instead: after f1, record counter, advance exactly one more frame worth via
// repeated run - already done.

// Hypothesis: DMA FIFO charges cycles that advance bus.cycles but the
// tick_timers_and_apu catch-up might miss when cycles jump during DMA
// inside on_timer path... Actually check_fifo_dma inside tick can advance cycles
// via read32/write32 which charge() adds to cycles AND boot_phase but
// tick_timers_and_apu already received `d` based on pre-DMA now-caught.
// The outer loop in run_until catches residual.

// Alternative hypothesis: timer is CASCADE or the game rewrites TM0CNT_L
// each VBlank with a value 1 less? Unlikely.

// Print IE and whether timer IRQ fires
fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..5u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        println!("f{f} {}", gba_emu::gba_debug_state(&h, f));
    }
}
