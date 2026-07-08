use std::collections::HashMap;
fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for phase in 0..3u32 {
        let (start, end) = match phase {
            0 => (0u32, 11),
            1 => (13, 75),
            _ => (76, 85),
        };
        while { let f = /* can't get frame */ false; f } {}
    }
    // manual frames
    let mut regions = HashMap::new();
    let mut phase = 0u32;
    for f in 0..85u32 {
        if f == 0 { phase = 0; regions.clear(); }
        if f == 13 { 
            println!("phase0 (decompress) top regions:");
            let mut v: Vec<_>=regions.iter().map(|(k,v)|(*v,*k)).collect();
            v.sort(); v.reverse();
            for (c,r) in v.iter().take(8) { println!("  {:08X} {}", r, c); }
            regions.clear(); phase=1;
        }
        if f == 76 {
            println!("phase1 (title) top regions:");
            let mut v: Vec<_>=regions.iter().map(|(k,v)|(*v,*k)).collect();
            v.sort(); v.reverse();
            for (c,r) in v.iter().take(8) { println!("  {:08X} {}", r, c); }
            regions.clear(); phase=2;
        }
        // sample by stepping roughly one frame worth - use run_frame and can't sample mid
        // Instead use gba_step many times
        let target = gba_emu::gba_cycles(&h) + 280896;
        let mut steps=0u64;
        while gba_emu::gba_cycles(&h) < target && steps < 5_000_000 {
            let pc = gba_emu::gba_cpu_pc(&h);
            let reg = pc & 0xFFFF_F000;
            *regions.entry(reg).or_insert(0u64) += 1;
            gba_emu::gba_step_mut(&mut h);
            steps += 1;
        }
        // sync with proper frame occasionally
        if f % 5 == 4 {
            // realign via run_frame from fresh? skip
        }
        let _ = phase;
    }
    println!("phase2 top:");
    let mut v: Vec<_>=regions.iter().map(|(k,v)|(*v,*k)).collect();
    v.sort(); v.reverse();
    for (c,r) in v.iter().take(8) { println!("  {:08X} {}", r, c); }
}
