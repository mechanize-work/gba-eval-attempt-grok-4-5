fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0;
    // Snapshot VRAM at start of each frame by comparing after
    let mut prev = vec![0u8; 96*1024];
    for f in 0..=695u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        let before = h.0.bus.vram.clone();
        let pal_b = h.0.bus.palette.clone();
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 685 {
            let mut vd=0; let mut regions=[0u32;6];
            for i in 0..h.0.bus.vram.len() {
                if h.0.bus.vram[i]!=before[i] {
                    vd+=1;
                    let r = i / 0x4000; // 16KB regions
                    if r < 6 { regions[r]+=1; }
                }
            }
            let mut pd=0;
            for i in 0..pal_b.len() { if h.0.bus.palette[i]!=pal_b[i] { pd+=1; } }
            // also check if VRAM changed DURING frame then restored - compare to prev end
            let mut vs_prev=0;
            for i in 0..prev.len().min(h.0.bus.vram.len()) {
                if h.0.bus.vram[i]!=prev[i] { vs_prev+=1; }
            }
            println!("f{} VRAM_writes_during~={} (by16K {:?}) pal_writes~={} end_vs_prev_end={}",
                f, vd, regions, pd, vs_prev);
        }
        prev = h.0.bus.vram.clone();
    }
}
