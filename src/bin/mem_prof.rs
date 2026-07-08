fn main() {
    // Just report cycles at DISPCNT clear for anguna with run_frame granularity
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..3u32 {
        let c0 = gba_emu::gba_cycles(&h);
        let d0 = gba_emu::gba_dispcnt(&h);
        gba_emu::gba_run_frame(&mut h);
        println!("f{} dCyc={} DISPCNT {:04X}->{:04X} PC={:08X}",
            f, gba_emu::gba_cycles(&h)-c0, d0, gba_emu::gba_dispcnt(&h), gba_emu::gba_cpu_pc(&h));
    }
}
