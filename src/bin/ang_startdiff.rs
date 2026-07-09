fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    // Run both to f149, snapshot, then one with start one without for f150-152
    let mut h0 = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h0, &rom);
    let mut h1 = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h1, &rom);
    for _ in 0..150u32 {
        gba_emu::gba_run_frame(&mut h0);
        let _ = gba_emu::gba_take_audio(&mut h0);
        gba_emu::gba_run_frame(&mut h1);
        let _ = gba_emu::gba_take_audio(&mut h1);
    }
    // h1 presses start
    gba_emu::gba_set_keys(&mut h1, 0x008);
    for step in 0..3u32 {
        gba_emu::gba_run_frame(&mut h0);
        let _ = gba_emu::gba_take_audio(&mut h0);
        gba_emu::gba_run_frame(&mut h1);
        let _ = gba_emu::gba_take_audio(&mut h1);
        // diff IWRAM
        let a = &h0.0.bus.iwram;
        let b = &h1.0.bus.iwram;
        let mut diffs = vec![];
        for i in (0..a.len()).step_by(2) {
            if a[i] != b[i] || a[i+1] != b[i+1] {
                let va = u16::from_le_bytes([a[i], a[i+1]]);
                let vb = u16::from_le_bytes([b[i], b[i+1]]);
                diffs.push((i, va, vb));
            }
        }
        println!("after f{}: {} iwram halfword diffs (showing first 40)", 150+step, diffs.len());
        for (i,va,vb) in diffs.iter().take(40) {
            println!("  [{:04X}] nostart={:04X} start={:04X}", i, va, vb);
        }
        println!("  ALPHA ns={:04X} s={:04X}", h0.0.bus.ppu.bldalpha, h1.0.bus.ppu.bldalpha);
    }
}
