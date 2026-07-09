fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let starts = [60u32, 80, 100, 120, 140, 150, 160, 180, 200];
    for &start in &starts {
        let mut h = gba_emu::create_gba();
        gba_emu::gba_load_rom(&mut h, &rom);
        let mut prev_alpha = 0x000Fu16;
        let mut change = None;
        for f in 0..(start + 200) {
            if f == start { gba_emu::gba_set_keys(&mut h, 0x008); }
            if f == start + 20 { gba_emu::gba_set_keys(&mut h, 0x000); }
            gba_emu::gba_run_frame(&mut h);
            let _ = gba_emu::gba_take_audio(&mut h);
            let a = h.0.bus.ppu.bldalpha;
            // fade starts when ALPHA moves away from 000F toward blending
            if f >= start && change.is_none() && a != 0x000F && a != prev_alpha {
                // first meaningful alpha change after start
                if a != 0x000F {
                    change = Some((f, a));
                }
            }
            // more reliable: alpha becomes 010E or similar
            if f >= start && change.is_none() {
                let eva = a & 0x1F;
                let evb = (a >> 8) & 0x1F;
                if eva < 15 || evb > 0 {
                    if a != 0x000F {
                        change = Some((f, a));
                    }
                }
            }
            prev_alpha = a;
        }
        match change {
            Some((f, a)) => println!("Start@{}: fade_at={} delay={} ALPHA={:04X}", start, f, f - start, a),
            None => println!("Start@{}: no fade in window", start),
        }
    }
}
