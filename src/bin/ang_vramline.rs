//! Compare VRAM at scanline 45 vs end of f691; count visible-line VRAM writes.
fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    for f in 0..=690u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    // f691: run line by line using internal runner is hard; use evt and full frame
    // Instead: enable vram trace and run frame, also snapshot after each... 
    // Use run_until style via public API - not available.
    // Snapshot VRAM before frame, after frame, and count writes.
    let vram_before = h.0.bus.vram.clone();
    h.0.bus.trace_vram = true;
    h.0.bus.evt_log.clear();
    gba_emu::gba_run_frame(&mut h);
    let _ = gba_emu::gba_take_audio(&mut h);
    let vram_after = h.0.bus.vram.clone();
    let mut diffs=0usize;
    let mut first = Vec::new();
    for i in 0..vram_before.len() {
        if vram_before[i]!=vram_after[i] {
            diffs+=1;
            if first.len()<20 { first.push(i); }
        }
    }
    let writes: Vec<_> = h.0.bus.evt_log.iter().filter(|e| e.starts_with("VRAM")).cloned().collect();
    println!("f691 VRAM bytes changed: {}", diffs);
    println!("visible-line VRAM writes: {}", writes.len());
    // group by vcount
    let mut by_vc = std::collections::BTreeMap::new();
    for e in &writes {
        let vc: u32 = e.split("vc=").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap();
        *by_vc.entry(vc).or_insert(0) += 1;
    }
    println!("writes by vcount (first 30):");
    for (vc,n) in by_vc.iter().take(30) {
        println!("  vc{}: {}", vc, n);
    }
    // map regions for BG2/BG3
    let bg2_map = 0xD800usize;
    let bg3_map = 0xE000usize;
    let mut m2=0; let mut m3=0; let mut ch=0;
    for i in 0..0x800 {
        if vram_before[bg2_map+i]!=vram_after[bg2_map+i] { m2+=1; }
        if vram_before[bg3_map+i]!=vram_after[bg3_map+i] { m3+=1; }
    }
    for i in 0..0x4000 {
        if vram_before[i]!=vram_after[i] { ch+=1; }
    }
    println!("BG2 map diffs: {} BG3 map diffs: {} char0 diffs: {}", m2, m3, ch);
    // sample some write addresses
    for e in writes.iter().take(15) { println!("  {e}"); }
    // Also check palette writes? 
}
