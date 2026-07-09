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
        (760, 0x001),
        (761, 0x000),
    ];
    let mut ei = 0usize;
    for f in 0..=770u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        if f >= 760 && f <= 770 {
            h.0.bus.trace_shadow = true;
            h.0.bus.evt_log.clear();
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 760 && f <= 770 {
            let logs: Vec<String> = h
                .0
                .bus
                .evt_log
                .iter()
                .filter(|e| e.starts_with("MEMCPY"))
                .cloned()
                .collect();
            for e in logs {
                println!("f{} {e}", f);
                let src = u32::from_str_radix(
                    e.split("src=").nth(1).unwrap().split(' ').next().unwrap(),
                    16,
                )
                .unwrap();
                print!("  src a0:");
                for s in 0..20u32 {
                    let a = src + s * 8;
                    let a0 = h.0.bus.read16(a);
                    print!(" {:04X}", a0);
                }
                println!();
                let mut n = 0;
                for off in (0..0x400).step_by(8) {
                    if h.0.bus.read16(src + off) == 0x0494 {
                        n += 1;
                    }
                }
                println!("  src 0494 count={}", n);
            }
            h.0.bus.trace_shadow = false;
        }
    }
}
