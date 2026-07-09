//! Detect when IWRAM OAM shadow first gets 0x0494 after A@760.
fn count_0494_iwram(h: &mut gba_emu::EmuHandle, base: u32) -> usize {
    let mut n = 0;
    for s in 0..128u32 {
        let a0 = h.0.bus.read16(base + s * 8);
        if a0 == 0x0494 { n += 1; }
    }
    n
}
fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
        (760,0x001),(780,0x000),
    ];
    let mut ei=0usize;
    let base = 0x03001E94u32;
    for f in 0..=780u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        if f < 760 || f > 775 {
            gba_emu::gba_run_frame(&mut h);
            let _ = gba_emu::gba_take_audio(&mut h);
            continue;
        }
        // step scanline-ish: run until each vcount change, check shadow
        let mut prev = count_0494_iwram(&mut h, base);
        let mut last_vc = h.0.bus.ppu.vcount;
        let start_cyc = h.0.bus.cycles;
        let target = start_cyc.wrapping_add(280896);
        let mut reported = false;
        while (h.0.bus.cycles.wrapping_sub(start_cyc) as i32) < 280896 {
            // step a few instructions
            for _ in 0..32 {
                if h.0.bus.irq_pending() && h.0.cpu.cpsr & (1<<7) == 0 {
                    h.0.cpu.check_irq(&mut h.0.bus);
                }
                let c = h.0.cpu.step(&mut h.0.bus);
                h.0.bus.tick_timers(c);
                h.0.bus.apu.tick(c);
                // crude ppu advance via run_frame internals? use gba step that includes ppu
            }
            // Actually use proper frame runner parts - better: use public step and manual ppu
            break;
        }
        // Simpler approach: snapshot before frame, run frame, if ghosts appeared
        // do binary search with save states - we don't have save states.
        // Instead instrument write16 to IWRAM - can't easily.
        // Use fine-grained: clone isn't available. Step with gba_run via cycles.

        // Fall back: after each frame report; for birth frame do instruction-level with full GBA
        // Use internal run that checks every N cycles via wrapping run_to

        // Just run full frame and report counts at start/end; for f772 birth, do cycle-sampling
        let before = count_0494_iwram(&mut h, base);
        // Sample every ~1232 cycles (1 scanline) by using run_scanline if available
        // Check Gba API
        let _ = before;
        gba_emu::gba_run_frame(&mut h);
        let after = count_0494_iwram(&mut h, base);
        let oam_g = {
            let mut n=0;
            for s in 0..128 {
                let o=s*8;
                let a0=h.0.bus.oam[o] as u16|((h.0.bus.oam[o+1] as u16)<<8);
                if a0==0x0494 {n+=1;}
            }
            n
        };
        if before != after || after > 0 || f >= 770 {
            println!("f{} iwram0494 {} -> {} oam0494={}", f, before, after, oam_g);
        }
        let _ = gba_emu::gba_take_audio(&mut h);
        let _ = prev; let _ = last_vc; let _ = target; let _ = reported;
    }
}
