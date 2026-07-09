fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    // Manually step frames 0..686 with normal run_frame, then single-step scanlines
    for f in 0..687u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    // Now custom frames 687-700 with per-line MOS logging
    use gba_emu::*;
    // Access internals via run - we'll hook by reimplementing a thin loop
    for f in 687u32..701 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        // Use normal run but snapshot mosaic by patching - instead step with debug
        // Actually intercept: run frame and record MOS writes
        let mos_before = h.0.bus.ppu.mosaic;
        let mut mos_at_line = [0u16; 160];
        // Custom frame runner
        {
            let frame_start = h.0.bus.cycles;
            const CPS: u64 = 1232;
            h.0.bus.ppu.latch_affine_at_vblank_end();
            h.0.bus.ppu.set_vblank(false);
            for line in 0..228u16 {
                let line_base = frame_start + (line as u64) * CPS;
                h.0.bus.ppu.vcount = line;
                h.0.bus.ppu.set_hblank(false);
                if line == 160 {
                    h.0.bus.ppu.set_vblank(true);
                    h.0.bus.flush_pal_pending();
                    if h.0.bus.ppu.dispstat_w & 0x08 != 0 {
                        h.0.bus.request_irq(1 << 0);
                    }
                    h.0.bus.dma_on_vblank();
                }
                let hdraw = 1006u64;
                // run to draw
                let target = line_base + hdraw;
                while h.0.bus.cycles < target {
                    if h.0.bus.halt && !h.0.bus.irq_pending() {
                        // advance to next event or target
                        let step = (target - h.0.bus.cycles).min(64) as u32;
                        if step == 0 { break; }
                        h.0.bus.tick_timers(step);
                        h.0.bus.apu.tick(step);
                        h.0.bus.cycles += step as u64;
                        continue;
                    }
                    if h.0.bus.irq_pending() && h.0.bus.ime {
                        h.0.cpu.check_irq(&mut h.0.bus);
                    }
                    let c = h.0.cpu.step(&mut h.0.bus);
                    h.0.bus.tick_timers(c);
                    h.0.bus.apu.tick(c);
                }
                if line < 160 {
                    mos_at_line[line as usize] = h.0.bus.ppu.mosaic;
                    h.0.bus.ppu.render_scanline(line, &h.0.bus.vram.clone(), &h.0.bus.palette.clone(), &h.0.bus.oam.clone());
                }
                h.0.bus.ppu.set_hblank(true);
                if h.0.bus.ppu.dispstat_w & 0x10 != 0 {
                    h.0.bus.request_irq(1 << 1);
                }
                h.0.bus.dma_on_hblank();
                let target2 = line_base + CPS;
                while h.0.bus.cycles < target2 {
                    if h.0.bus.halt && !h.0.bus.irq_pending() {
                        let step = (target2 - h.0.bus.cycles).min(64) as u32;
                        if step == 0 { break; }
                        h.0.bus.tick_timers(step);
                        h.0.bus.apu.tick(step);
                        h.0.bus.cycles += step as u64;
                        continue;
                    }
                    if h.0.bus.irq_pending() && h.0.bus.ime {
                        h.0.cpu.check_irq(&mut h.0.bus);
                    }
                    let c = h.0.cpu.step(&mut h.0.bus);
                    h.0.bus.tick_timers(c);
                    h.0.bus.apu.tick(c);
                }
            }
            let _ = h.0.bus.apu.take_samples();
        }
        let mos_after = h.0.bus.ppu.mosaic;
        let changes: Vec<_> = mos_at_line.windows(2).enumerate()
            .filter(|(_, w)| w[0]!=w[1])
            .map(|(i,w)| format!("L{}:{:04X}->L{}:{:04X}", i, w[0], i+1, w[1]))
            .collect();
        println!("f{} mos_before={:04X} L0={:04X} L80={:04X} L159={:04X} after={:04X} mid_changes={:?}",
            f, mos_before, mos_at_line[0], mos_at_line[80], mos_at_line[159], mos_after, changes);
    }
}
