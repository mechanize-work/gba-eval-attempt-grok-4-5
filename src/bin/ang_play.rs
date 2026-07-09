fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..100u32 {
        let keys = if (60..70).contains(&f) { 0x008 } else { 0 };
        gba_emu::gba_set_keys(&mut h, keys);
        gba_emu::gba_run_frame(&mut h);
        if f >= 55 && f <= 75 || f == 1 || f % 20 == 0 {
            println!("f{} keys={:03x} DISPCNT={:04X} PC={:08X}", f, keys, gba_emu::gba_dispcnt(&h), gba_emu::gba_cpu_pc(&h));
        }
    }
}
