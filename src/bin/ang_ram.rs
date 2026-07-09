fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for _ in 0..50u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    let snap1 = h.0.bus.iwram.clone();
    gba_emu::gba_run_frame(&mut h);
    let _ = gba_emu::gba_take_audio(&mut h);
    let snap2 = h.0.bus.iwram.clone();
    let mut diffs = vec![];
    for i in 0..snap1.len() {
        if snap1[i] != snap2[i] {
            diffs.push(i);
        }
    }
    println!("iwram bytes changed: {}", diffs.len());
    // group into words that look like counters (+1)
    for &i in &diffs {
        if i + 3 < snap1.len() && i % 2 == 0 {
            let a = u16::from_le_bytes([snap1[i], snap1[i+1]]);
            let b = u16::from_le_bytes([snap2[i], snap2[i+1]]);
            if b.wrapping_sub(a) == 1 || b.wrapping_sub(a) == 2 {
                println!("  +1 u16 at {:04X}: {:04X} -> {:04X}", i, a, b);
            }
            if i % 4 == 0 {
                let a = u32::from_le_bytes([snap1[i], snap1[i+1], snap1[i+2], snap1[i+3]]);
                let b = u32::from_le_bytes([snap2[i], snap2[i+1], snap2[i+2], snap2[i+3]]);
                if b.wrapping_sub(a) <= 4 && b > a {
                    println!("  +small u32 at {:04X}: {:08X} -> {:08X} (d={})", i, a, b, b-a);
                }
            }
        }
    }
}
