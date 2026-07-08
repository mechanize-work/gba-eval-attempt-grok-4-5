fn main() {
    let rom = std::fs::read("dev-roms/xniq.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    // run until PC in clear loop with many steps
    for _ in 0..100_000 {
        if gba_emu::gba_cpu_pc(&h) == 0x08000150 && gba_emu::gba_cycles(&h) > 200_000 {
            break;
        }
        gba_emu::gba_step_mut(&mut h);
    }
    println!("at PC={:08X} WAITCNT={:04X} cyc={}", gba_emu::gba_cpu_pc(&h), gba_emu::gba_waitcnt(&h), gba_emu::gba_cycles(&h));
    // measure 10 iterations of the 3-insn loop
    let mut total = 0u64;
    for it in 0..10 {
        let mut itc = 0u64;
        for _ in 0..3 {
            let c0 = gba_emu::gba_cycles(&h);
            let pc = gba_emu::gba_cpu_pc(&h);
            let c = gba_emu::gba_step_mut(&mut h);
            let c1 = gba_emu::gba_cycles(&h);
            if it < 2 {
                println!("  pc={:08X} ret={} dCyc={}", pc, c, c1-c0);
            }
            itc += c1 - c0;
            total += c1 - c0;
        }
        if it < 2 { println!("  iter{} total {}", it, itc); }
    }
    println!("avg over 10 iters: {}", total as f64 / 10.0);
}
