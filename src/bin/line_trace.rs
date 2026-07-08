fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    // Run frames 0..11 with run_frame, then step through frame 12
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..12u32 {
        gba_emu::gba_run_frame(&mut h);
        println!("end f{} DISPCNT={:04X} PC={:08X}", f, gba_emu::gba_dispcnt(&h), gba_emu::gba_cpu_pc(&h));
    }
    // Now redo: after 12 full frames we're past f12. Restart.
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for _ in 0..12u32 {
        gba_emu::gba_run_frame(&mut h);
    }
    // Completed f0..f11. Step frame index 12.
    let c0 = gba_emu::gba_cycles(&h);
    let mut last = gba_emu::gba_dispcnt(&h);
    println!("--- stepping frame 12 from DISPCNT={:04X} ---", last);
    let mut steps = 0u64;
    let mut reported_line = 0u64;
    while gba_emu::gba_cycles(&h) < c0 + 280896 {
        let c = gba_emu::gba_step_mut(&mut h);
        if c == 0 { break; }
        steps += 1;
        let d = gba_emu::gba_dispcnt(&h);
        let line = (gba_emu::gba_cycles(&h) - c0) / 1232;
        if d != last {
            println!("DISPCNT {:04X}->{:04X} at line {} cyc+{} steps={}", last, d, line, gba_emu::gba_cycles(&h)-c0, steps);
            last = d;
        }
        if line != reported_line && line % 20 == 0 {
            reported_line = line;
            // println!("line {} DISPCNT={:04X}", line, d);
        }
        if steps > 20_000_000 { println!("step limit"); break; }
    }
    println!("end step f12 DISPCNT={:04X} steps={}", last, steps);
}
