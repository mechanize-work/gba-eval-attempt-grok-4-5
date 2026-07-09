fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for _ in 0..100u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    let s1 = h.0.bus.ewram.clone();
    gba_emu::gba_run_frame(&mut h);
    let _ = gba_emu::gba_take_audio(&mut h);
    let s2 = h.0.bus.ewram.clone();
    println!("ewram size {}", s1.len());
    let mut found = 0;
    for i in (0..s1.len().saturating_sub(4)).step_by(2) {
        let a = u16::from_le_bytes([s1[i], s1[i+1]]);
        let b = u16::from_le_bytes([s2[i], s2[i+1]]);
        if b.wrapping_sub(a) == 1 {
            println!("EWRAM+1 u16 at {:08X}: {:04X}->{$:04X}", 0x02000000+i as u32, a, b);
            found += 1;
            if found > 40 { break; }
        }
    }
    println!("found {}", found);
}
