fn save_rgba(path: &str, fb: &[u32]) {
    let mut b = Vec::with_capacity(fb.len()*4);
    for &p in fb.iter().take(240*160) {
        b.extend_from_slice(&p.to_le_bytes());
    }
    std::fs::write(path, b).unwrap();
}
fn peq_ppm(fb: &[u32], ppm: &[u8]) -> f64 {
    assert_eq!(&ppm[0..3], b"P6\n");
    let mut pos = 3usize;
    let mut tokens = 0u32;
    while tokens < 3 && pos < ppm.len() {
        while pos < ppm.len() && ppm[pos].is_ascii_whitespace() { pos += 1; }
        if pos < ppm.len() && ppm[pos] == b'#' {
            while pos < ppm.len() && ppm[pos] != b'\n' { pos += 1; }
            continue;
        }
        while pos < ppm.len() && !ppm[pos].is_ascii_whitespace() { pos += 1; }
        tokens += 1;
    }
    if pos < ppm.len() { pos += 1; }
    let data = &ppm[pos..];
    let n = 240*160;
    let mut eq=0usize;
    for pi in 0..n {
        let (r,g,b)=(data[pi*3],data[pi*3+1],data[pi*3+2]);
        let er=(fb[pi]&0xFF) as u8;
        let eg=((fb[pi]>>8)&0xFF) as u8;
        let eb=((fb[pi]>>16)&0xFF) as u8;
        if r==er&&g==eg&&b==eb {eq+=1;}
    }
    eq as f64/n as f64
}
fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    // Trial A: keys at start of frame (current)
    // Trial B: keys one frame earlier
    // Trial C: keys one frame later
    for (tag, offset) in [("cur", 0i32), ("early", -1), ("late", 1), ("early2", -2), ("late2", 2)] {
        let mut h = gba_emu::create_gba();
        gba_emu::gba_load_rom(&mut h, &rom);
        let base: Vec<(u32,u16)> = vec![
            (150,0x008),(170,0x000),(250,0x001),(270,0x000),
        ];
        let events: Vec<(u32,u16)> = base.iter().map(|(f,k)| ((*f as i32 + offset).max(0) as u32, *k)).collect();
        let mut ei=0usize;
        for f in 0..=160u32 {
            while ei < events.len() && events[ei].0 == f {
                gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
            }
            gba_emu::gba_run_frame(&mut h);
            let _ = gba_emu::gba_take_audio(&mut h);
            if f >= 150 && f <= 160 {
                let ppm = std::fs::read(format!(".framedumps/ang_fres691/frame_{:05}.ppm", f)).unwrap();
                let peq = peq_ppm(gba_emu::gba_framebuffer(&h), &ppm);
                print!("{} f{}={:.4}  ", tag, f, peq);
            }
        }
        println!();
        if tag == "cur" {
            save_rgba(".framedumps/ang_e153.rgba", gba_emu::gba_framebuffer(&h));
            // re-run to f153 specifically - already at 160, need separate
        }
    }
    // Save f153 for cur
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut ei=0usize;
    let events: Vec<(u32,u16)> = vec![(150,0x008),(170,0x000)];
    for f in 0..=153u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    save_rgba(".framedumps/ang_e153.rgba", gba_emu::gba_framebuffer(&h));
    println!("saved e153 DISPCNT={:04X} BLD={:04X}", h.0.bus.ppu.dispcnt, h.0.bus.ppu.bldcnt);
    // Also try holding Start longer / shorter
    for (tag, press, release) in [("p149r169",149u32,169u32),("p151r171",151,171),("p150r160",150,160),("p150r180",150,180),("hold",150,200)] {
        let mut h = gba_emu::create_gba();
        gba_emu::gba_load_rom(&mut h, &rom);
        let events = vec![(press,0x008u16),(release,0x000)];
        let mut ei=0usize;
        for f in 0..=160u32 {
            while ei < events.len() && events[ei].0 == f {
                gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
            }
            gba_emu::gba_run_frame(&mut h);
            let _ = gba_emu::gba_take_audio(&mut h);
        }
        let ppm = std::fs::read(".framedumps/ang_fres691/frame_00153.ppm").unwrap();
        // actually compare f160
        let ppm = std::fs::read(".framedumps/ang_fres691/frame_00160.ppm").unwrap();
        println!("{} f160 peq={:.6}", tag, peq_ppm(gba_emu::gba_framebuffer(&h), &ppm));
    }
}
