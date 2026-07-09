fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..5u32 {
        gba_emu::gba_run_frame(&mut h);
        println!("f{} WAITCNT={:04X} DISPCNT={:04X} PC={:08X}",
            f, gba_emu::gba_waitcnt(&h), gba_emu::gba_dispcnt(&h), gba_emu::gba_cpu_pc(&h));
    }
}
