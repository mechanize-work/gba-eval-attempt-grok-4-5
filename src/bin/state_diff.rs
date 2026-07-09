fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut idle = gba_emu::create_gba();
    let mut press = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut idle, &rom);
    gba_emu::gba_load_rom(&mut press, &rom);
    for f in 0..70u32 {
        let k = if f >= 60 && f < 70 { 0x001u32 } else { 0 };
        gba_emu::gba_set_keys(&mut idle, 0);
        gba_emu::gba_set_keys(&mut press, k);
        gba_emu::gba_run_frame(&mut idle);
        gba_emu::gba_run_frame(&mut press);
        if f >= 58 {
            let (iw, ew, vr) = gba_emu::gba_count_ram_diffs(&idle, &press);
            println!(
                "f{} keys={:03x} diffs iw={} ew={} vr={}",
                f, k, iw, ew, vr
            );
            println!("  idle  {}", gba_emu::gba_debug_state(&idle, f));
            println!("  press {}", gba_emu::gba_debug_state(&press, f));
            println!("  idle  {}", gba_emu::gba_mem_fingerprint(&idle));
            println!("  press {}", gba_emu::gba_mem_fingerprint(&press));
            if let Some((off, a, b)) = gba_emu::gba_iwram_first_diff(&idle, &press) {
                println!("  IWRAM first @0x{:08X}: idle={:08X} press={:08X}", 0x0300_0000 + off as u32, a, b);
            }
            if let Some((off, a, b)) = gba_emu::gba_ewram_first_diff(&idle, &press) {
                println!("  EWRAM first @0x{:08X}: idle={:08X} press={:08X}", 0x0200_0000 + off as u32, a, b);
            }
            // list a few more IWRAM diffs
            let ia = &idle.0.bus.iwram;
            let ib = &press.0.bus.iwram;
            let mut n = 0;
            for i in (0..ia.len()).step_by(4) {
                let va = u32::from_le_bytes([ia[i], ia[i + 1], ia[i + 2], ia[i + 3]]);
                let vb = u32::from_le_bytes([ib[i], ib[i + 1], ib[i + 2], ib[i + 3]]);
                if va != vb {
                    println!("  IW 0x{:08X}: {:08X} -> {:08X}", 0x0300_0000 + i as u32, va, vb);
                    n += 1;
                    if n >= 12 {
                        break;
                    }
                }
            }
        }
    }
}
