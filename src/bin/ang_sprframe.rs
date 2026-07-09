/// Is f822 residual matching our sprite from a nearby frame?
fn parse_ppm(ppm: &[u8]) -> Vec<(u8,u8,u8)> {
    assert_eq!(&ppm[0..3], b"P6\n");
    let mut pos = 3usize; let mut tokens = 0u32;
    while tokens < 3 && pos < ppm.len() {
        while pos < ppm.len() && ppm[pos].is_ascii_whitespace() { pos += 1; }
        if pos < ppm.len() && ppm[pos] == b'#' { while pos < ppm.len() && ppm[pos] != b'\n' { pos += 1; } continue; }
        while pos < ppm.len() && !ppm[pos].is_ascii_whitespace() { pos += 1; }
        tokens += 1;
    }
    if pos < ppm.len() { pos += 1; }
    let data = &ppm[pos..];
    (0..240*160).map(|i| (data[i*3], data[i*3+1], data[i*3+2])).collect()
}
fn rgb(p:u32)->(u8,u8,u8){((p&0xFF) as u8,((p>>8)&0xFF) as u8,((p>>16)&0xFF) as u8)}
fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
        (760,0x001),(780,0x000),
    ];
    let mut ei=0;
    let mut fbs = std::collections::HashMap::new();
    let mut oams = std::collections::HashMap::new();
    for f in 0..=840u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 815 && f <= 840 {
            fbs.insert(f, gba_emu::gba_framebuffer(&h).to_vec());
            oams.insert(f, h.0.bus.oam.clone());
            // print spr9 tid/pos
            let oam=&h.0.bus.oam;
            let a0=u16::from_le_bytes([oam[9*8],oam[9*8+1]]);
            let a1=u16::from_le_bytes([oam[9*8+2],oam[9*8+3]]);
            let a2=u16::from_le_bytes([oam[9*8+4],oam[9*8+5]]);
            let a0b=u16::from_le_bytes([oam[10*8],oam[10*8+1]]);
            let a2b=u16::from_le_bytes([oam[10*8+4],oam[10*8+5]]);
            println!("f{} spr9 y={} x={} tid={} a2={:04X} spr10 tid={} | peq later",
                f, a0&0xFF, a1&0x1FF, a2&0x3FF, a2, a2b&0x3FF);
        }
    }
    // peq of each emu frame vs ora 822
    let ora822 = parse_ppm(&std::fs::read(".framedumps/ang_postA/frame_00822.ppm").unwrap());
    for f in 815..=840 {
        let fb = &fbs[&f];
        let mut eq=0;
        for i in 0..240*160 { if rgb(fb[i])==ora822[i] {eq+=1;} }
        // also bbox-only
        let mut beq=0; let mut bn=0;
        for y in 20..42 {
            for x in 123..143 {
                bn+=1;
                if rgb(fb[y*240+x])==ora822[y*240+x] { beq+=1; }
            }
        }
        println!("emu f{} vs ora822: full={:.6} bbox={:.4} ({}/{})",
            f, eq as f64/(240.0*160.0), beq as f64/bn as f64, beq, bn);
    }
    // Compare OAM spr9 across frames
    println!("\nOAM spr9 changes:");
    let mut prev=None;
    for f in 815..=840 {
        let o=&oams[&f][9*8..9*8+6];
        if prev != Some(o.to_vec()) {
            println!("f{}: {:02X?}", f, o);
            prev = Some(o.to_vec());
        }
    }
    // VRAM tile 0 hash at each frame
    // re-run to capture vram - skip, use final
}
