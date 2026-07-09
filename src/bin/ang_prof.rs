fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    // step through f0 counting PC regions
    let c0 = gba_emu::gba_cycles(&h);
    let mut hist = std::collections::BTreeMap::new();
    let mut steps = 0u64;
    let mut last_disp = gba_emu::gba_dispcnt(&h);
    while gba_emu::gba_cycles(&h) < c0 + 280896 * 2 {
        let pc = gba_emu::gba_cpu_pc(&h);
        let region = match pc >> 24 {
            0 => "BIOS",
            2 => "EWRAM",
            3 => "IWRAM",
            8 | 9 => "ROM",
            _ => "OTHER",
        };
        *hist.entry(region).or_insert(0u64) += 1;
        let c = gba_emu::gba_step_mut(&mut h);
        if c == 0 { break; }
        steps += 1;
        let d = gba_emu::gba_dispcnt(&h);
        if d != last_disp {
            let line = (gba_emu::gba_cycles(&h) - c0) / 1232;
            println!("DISPCNT {:04X}->{:04X} at line {} (frame-ish {}) PC={:08X}",
                last_disp, d, line, line/228, pc);
            last_disp = d;
        }
        if steps > 50_000_000 { break; }
    }
    println!("steps={steps} hist={hist:?}");
}
