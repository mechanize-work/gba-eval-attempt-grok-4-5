/// Why does f690 match but f691 not, with identical VRAM?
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
fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0;
    let mut fb690 = Vec::new();
    let mut oam690 = Vec::new();
    let mut regs690 = String::new();
    for f in 0..=691u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f == 690 {
            fb690 = gba_emu::gba_framebuffer(&h).to_vec();
            oam690 = h.0.bus.oam.clone();
            let p = &h.0.bus.ppu;
            regs690 = format!("MOS={:04X} DC={:04X} BC={:04X} BA={:04X} bgcnt={:04X},{:04X},{:04X},{:04X} hofs={},{},{},{} vofs={},{},{},{}",
                p.mosaic, p.dispcnt, p.bldcnt, p.bldalpha,
                p.bgcnt[0],p.bgcnt[1],p.bgcnt[2],p.bgcnt[3],
                p.bghofs[0],p.bghofs[1],p.bghofs[2],p.bghofs[3],
                p.bgvofs[0],p.bgvofs[1],p.bgvofs[2],p.bgvofs[3]);
        }
    }
    let fb691 = gba_emu::gba_framebuffer(&h).to_vec();
    let p = &h.0.bus.ppu;
    let regs691 = format!("MOS={:04X} DC={:04X} BC={:04X} BA={:04X} bgcnt={:04X},{:04X},{:04X},{:04X} hofs={},{},{},{} vofs={},{},{},{}",
        p.mosaic, p.dispcnt, p.bldcnt, p.bldalpha,
        p.bgcnt[0],p.bgcnt[1],p.bgcnt[2],p.bgcnt[3],
        p.bghofs[0],p.bghofs[1],p.bghofs[2],p.bghofs[3],
        p.bgvofs[0],p.bgvofs[1],p.bgvofs[2],p.bgvofs[3]);
    println!("f690 regs: {}", regs690);
    println!("f691 regs: {}", regs691);
    let mut fbdiff=0; for i in 0..fb690.len() { if fb690[i]!=fb691[i] { fbdiff+=1; } }
    let mut oamdiff=0; for i in 0..oam690.len() { if oam690[i]!=h.0.bus.oam[i] { oamdiff+=1; } }
    println!("emu fb690 vs fb691 diffs: {}", fbdiff);
    println!("oam diffs: {}", oamdiff);

    let ora690 = parse_ppm(&std::fs::read(".framedumps/ang_postA/frame_00690.ppm").unwrap());
    let ora691 = parse_ppm(&std::fs::read(".framedumps/ang_postA/frame_00691.ppm").unwrap());
    let mut odiff=0; for i in 0..ora690.len() { if ora690[i]!=ora691[i] { odiff+=1; } }
    println!("ora690 vs ora691 diffs: {}", odiff);

    // Where does ora691 differ from pure mos of itself - and does emu match origin there?
    let n=15usize;
    let mut interior_ora_diff = 0;
    let mut at_those_emu_eq_origin = 0;
    let mut at_those_emu_eq_ora = 0;
    let mut origin_mismatch = 0;
    for y in 0..160 {
        for x in 0..240 {
            let ox = x / n * n;
            let oy = y / n * n;
            let pi = y*240+x;
            let oi = oy*240+ox;
            if ora691[pi] != ora691[oi] {
                interior_ora_diff += 1;
                let e = ((fb691[pi]&0xFF) as u8, ((fb691[pi]>>8)&0xFF) as u8, ((fb691[pi]>>16)&0xFF) as u8);
                let eo = ((fb691[oi]&0xFF) as u8, ((fb691[oi]>>8)&0xFF) as u8, ((fb691[oi]>>16)&0xFF) as u8);
                if e == eo { at_those_emu_eq_origin += 1; }
                if e == ora691[pi] { at_those_emu_eq_ora += 1; }
                if eo != ora691[oi] { origin_mismatch += 1; }
            }
        }
    }
    println!("ora interior non-mosaic pixels: {}", interior_ora_diff);
    println!("  at those: emu==its_origin: {} emu==ora: {} origin_emu!=ora: {}",
        at_those_emu_eq_origin, at_those_emu_eq_ora, origin_mismatch);

    // Are residual pixels exactly the non-self-mosaic oracle pixels?
    let mut residual = 0;
    let mut residual_is_ora_nonmos = 0;
    let mut residual_origin_ok = 0;
    for y in 0..160 {
        for x in 0..240 {
            let pi = y*240+x;
            let e = ((fb691[pi]&0xFF) as u8, ((fb691[pi]>>8)&0xFF) as u8, ((fb691[pi]>>16)&0xFF) as u8);
            if e != ora691[pi] {
                residual += 1;
                let ox = x / n * n; let oy = y / n * n;
                if ora691[pi] != ora691[oy*240+ox] {
                    residual_is_ora_nonmos += 1;
                }
                let eo = ((fb691[oy*240+ox]&0xFF) as u8, ((fb691[oy*240+ox]>>8)&0xFF) as u8, ((fb691[oy*240+ox]>>16)&0xFF) as u8);
                if eo == ora691[oy*240+ox] { residual_origin_ok += 1; }
            }
        }
    }
    println!("residual={}: of which ora-non-mos={} origin_ok={}", residual, residual_is_ora_nonmos, residual_origin_ok);

    // Unique colors at residual: is ora color present elsewhere in block?
    let mut ora_color_in_block = 0;
    let mut shown = 0;
    for y in 0..160 {
        for x in 0..240 {
            let pi = y*240+x;
            let e = ((fb691[pi]&0xFF) as u8, ((fb691[pi]>>8)&0xFF) as u8, ((fb691[pi]>>16)&0xFF) as u8);
            if e != ora691[pi] {
                let ox = x / n * n; let oy = y / n * n;
                let mut found = false;
                for by in oy..(oy+n).min(160) {
                    for bx in ox..(ox+n).min(240) {
                        let bi = by*240+bx;
                        let be = ((fb691[bi]&0xFF) as u8, ((fb691[bi]>>8)&0xFF) as u8, ((fb691[bi]>>16)&0xFF) as u8);
                        // check if ora color appears in fullres... we only have mosaiced emu
                        // check if ora residual color equals any ora pixel in block
                        if ora691[bi] == ora691[pi] && (bx != x || by != y) {
                            // not helpful
                        }
                        let _ = be;
                    }
                }
                // Does ora residual color match ora at a DIFFERENT mosaic origin?
                for yy in (0..160).step_by(n) {
                    for xx in (0..240).step_by(n) {
                        if ora691[yy*240+xx] == ora691[pi] { found = true; break; }
                    }
                    if found { break; }
                }
                if found { ora_color_in_block += 1; }
                if shown < 5 {
                    println!("  res ({},{}) emu={:?} ora={:?} origin_ora={:?}",
                        x,y,e,ora691[pi], ora691[oy*240+ox]);
                    shown += 1;
                }
            }
        }
    }
    println!("residual ora colors found at some mosaic origin: {}/{}", ora_color_in_block, residual);
}
