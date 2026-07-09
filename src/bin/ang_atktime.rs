/// When does oracle leave standing pose? When does emu OAM change?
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
fn peq_ora(a: &[(u8,u8,u8)], b: &[(u8,u8,u8)]) -> f64 {
    let mut eq=0; for i in 0..a.len() { if a[i]==b[i] { eq+=1; } }
    eq as f64 / a.len() as f64
}
fn peq_fb(fb: &[u32], ora: &[(u8,u8,u8)]) -> f64 {
    let mut eq=0; for i in 0..240*160 {
        let e=((fb[i]&0xFF) as u8, ((fb[i]>>8)&0xFF) as u8, ((fb[i]>>16)&0xFF) as u8);
        if e==ora[i] { eq+=1; }
    }
    eq as f64 / (240.0*160.0)
}
fn main() {
    // Oracle self-diff from f760
    let base = parse_ppm(&std::fs::read(".framedumps/ang_fix920/frame_00760.ppm").unwrap());
    println!("=== oracle vs f760 standing ===");
    for f in 760..=800u32 {
        let p = format!(".framedumps/ang_fix920/frame_{:05}.ppm", f);
        if !std::path::Path::new(&p).exists() { break; }
        let ora = parse_ppm(&std::fs::read(&p).unwrap());
        let peq = peq_ora(&ora, &base);
        if (peq - 1.0).abs() > 1e-12 {
            println!("f{} ora-vs-stand={:.6}  << first change", f, peq);
            // continue a few more
        } else {
            println!("f{} ora-vs-stand=1.0", f);
        }
    }
    // Also chain: when consecutive oracle frames differ
    println!("\n=== oracle consecutive diffs ===");
    let mut prev = base.clone();
    for f in 761..=800u32 {
        let p = format!(".framedumps/ang_fix920/frame_{:05}.ppm", f);
        if !std::path::Path::new(&p).exists() { break; }
        let ora = parse_ppm(&std::fs::read(&p).unwrap());
        let peq = peq_ora(&ora, &prev);
        if (peq - 1.0).abs() > 1e-12 {
            println!("f{} vs f{} peq={:.6}", f, f-1, peq);
        }
        prev = ora;
    }

    // Emu: OAM spr9 changes + peq
    println!("\n=== emu OAM + peq ===");
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
        (760,0x001),(780,0x000),
    ];
    let mut ei=0;
    let mut prev_a2 = 0u16;
    let mut prev_a0 = 0u16;
    let mut prev_a1 = 0u16;
    for f in 0..=800u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f < 755 { continue; }
        let oam = &h.0.bus.oam;
        let a0 = oam[72] as u16 | ((oam[73] as u16)<<8);
        let a1 = oam[74] as u16 | ((oam[75] as u16)<<8);
        let a2 = oam[76] as u16 | ((oam[77] as u16)<<8);
        let ppath = format!(".framedumps/ang_fix920/frame_{:05}.ppm", f);
        let peq = if std::path::Path::new(&ppath).exists() {
            peq_fb(gba_emu::gba_framebuffer(&h), &parse_ppm(&std::fs::read(&ppath).unwrap()))
        } else { -1.0 };
        let ch = a0!=prev_a0 || a1!=prev_a1 || a2!=prev_a2;
        if ch || (peq - 1.0).abs() > 1e-9 || f <= 765 {
            println!("f{} peq={:.6} spr9={:04X}/{:04X}/{:04X}{} keys_A={}",
                f, peq, a0, a1, a2,
                if ch {" CHANGED"} else {""},
                if f >= 760 && f < 780 {1} else {0});
        }
        prev_a0=a0; prev_a1=a1; prev_a2=a2;
    }
}
