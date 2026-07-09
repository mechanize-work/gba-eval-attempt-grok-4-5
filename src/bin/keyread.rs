fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..5u32 {
        gba_emu::gba_set_keys(&mut h, if f==3 {1} else {0});
        gba_emu::gba_run_frame(&mut h);
        let k = h.0.bus.read16(0x04000130);
        println!("f{} set={} KEYINPUT={:04X} keys_reg={:04X}", f, if f==3 {1} else {0}, k, h.0.bus.keys);
    }
}
