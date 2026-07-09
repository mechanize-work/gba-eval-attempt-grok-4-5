fn main() {
    let rom = std::fs::read("dev-roms/another-world.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..219u32 {
        gba_emu::gba_run_frame(&mut h);
    }
    let iw = &h.0.bus.iwram;
    let start = 0x1E8C;
    for a in (start..start+0x80).step_by(4) {
        let w = u32::from_le_bytes([iw[a],iw[a+1],iw[a+2],iw[a+3]]);
        println!("{:08X}: {:08X}", 0x03000000+a as u32, w);
    }
}
