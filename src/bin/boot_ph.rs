
fn main() {
    let rom = std::fs::read("dev-roms/xniq.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    // step until clear loop
    for _ in 0..100_000 {
        if gba_emu::gba_cpu_pc(&h) == 0x08000150 { break; }
        gba_emu::gba_step_mut(&mut h);
    }
    println!("at clear PC={:08X} wait={:04X}", gba_emu::gba_cpu_pc(&h), gba_emu::gba_waitcnt(&h));
    // measure 3 instructions
    for i in 0..6 {
        let c0 = gba_emu::gba_cycles(&h);
        let pc = gba_emu::gba_cpu_pc(&h);
        let r = gba_emu::gba_step_mut(&mut h);
        let c1 = gba_emu::gba_cycles(&h);
        println!("  {} pc={:08X} ret={} dCyc={}", i, pc, r, c1-c0);
    }
}
