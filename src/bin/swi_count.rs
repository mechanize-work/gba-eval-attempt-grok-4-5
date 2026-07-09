fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..13u32 {
        gba_emu::gba_run_frame(&mut h);
        println!("f{} DISPCNT={:04X} PC={:08X} WAIT={:04X}",
            f, gba_emu::gba_dispcnt(&h), gba_emu::gba_cpu_pc(&h), gba_emu::gba_waitcnt(&h));
    }
}
