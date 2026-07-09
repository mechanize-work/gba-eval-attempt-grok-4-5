/// Trace MOSAIC register writes mid-frame around the fade.
fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32, u16)> = vec![
        (150, 0x008),
        (170, 0x000),
        (250, 0x001),
        (270, 0x000),
        (350, 0x001),
        (370, 0x000),
        (450, 0x001),
        (470, 0x000),
        (550, 0x001),
        (570, 0x000),
        (650, 0x001),
        (670, 0x000),
    ];
    let mut ei = 0;
    // Run to f685
    for f in 0..685u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }

    // For frames 685-735, step cycle-ish by running scanlines manually if possible,
    // or just sample MOS each frame and also watch IO writes.
    // Simpler: monkey-patch by running frames and recording MOS before/after,
    // and scan bus for when mosaic changes by single-stepping via run_frame internals.

    // Use a crude approach: after each frame print MOS; also instrument by
    // reading mosaic every N cycles via repeated short runs - not available.
    // Instead: dump PC when MOS changes by polling in a custom loop.

    // We'll step using the public API only: run_frame is atomic.
    // Check if there's a cycle step...
    // Fallback: record MOS at start of each frame by saving at end of previous.

    for f in 685..=735u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        let mos_before = h.0.bus.ppu.mosaic;
        let vcount_b = h.0.bus.ppu.vcount;
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let mos_after = h.0.bus.ppu.mosaic;
        if mos_before != mos_after || f <= 695 || f >= 728 {
            println!(
                "f{f}: MOS {mos_before:04X}->{mos_after:04X} vcount_before={vcount_b} DISPCNT={:04X} BLDCNT={:04X}",
                h.0.bus.ppu.dispcnt, h.0.bus.ppu.bldcnt
            );
        }
    }

    // Try to find MOS write by scanning IWRAM/ROM for stores to 0x400004C - too hard.
    // Instead: hook by binary patching bus write - add temporary logging in bus.rs.
    println!("(for mid-frame MOS, enable bus write log)");
}
