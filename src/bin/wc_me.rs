fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..60u32 {
        gba_emu::gba_run_frame(&mut h);
        if f <= 15 || f == 30 || f == 55 {
            println!("f{} WAITCNT={:04X} PC={:08X} DISPCNT={:04X}",
                f, gba_emu::gba_waitcnt(&h), gba_emu::gba_cpu_pc(&h), gba_emu::gba_dispcnt(&h));
        }
    }
}
