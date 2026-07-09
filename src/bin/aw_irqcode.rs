fn main() {
    let rom = std::fs::read("dev-roms/another-world.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..219u32 {
        gba_emu::gba_run_frame(&mut h);
    }
    let iw = &h.0.bus.iwram;
    // From IRQ: LDR ip, [pc, #108] at 0x90 → table at 0x90+8+0x6c = 0x104
    // dump from 0x100
    println!("handler table:");
    for i in 0..16 {
        let a = 0x104 + i*4;
        let w = u32::from_le_bytes([iw[a],iw[a+1],iw[a+2],iw[a+3]]);
        println!("  bit{}: {:08X}", i, w);
    }
    // dump more of IWRAM code
    println!("IWRAM 100-200:");
    for a in (0x100..0x200).step_by(4) {
        let w = u32::from_le_bytes([iw[a],iw[a+1],iw[a+2],iw[a+3]]);
        println!("{:08X}: {:08X}", 0x03000000+a as u32, w);
    }
}
