/// Try mosaic variants at f691; compare VRAM f690 vs f691.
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
fn peq(fb: &[u32], ora: &[(u8,u8,u8)]) -> f64 {
    let mut eq=0; for i in 0..240*160 {
        let e=((fb[i]&0xFF) as u8, ((fb[i]>>8)&0xFF) as u8, ((fb[i]>>16)&0xFF) as u8);
        if e==ora[i] { eq+=1; }
    }
    eq as f64/(240.0*160.0)
}
fn rerender(h: &mut gba_emu::EmuHandle) {
    for line in 0..160u16 {
        let vram = unsafe { std::slice::from_raw_parts(h.0.bus.vram.as_ptr(), h.0.bus.vram.len()) };
        let pal = unsafe { std::slice::from_raw_parts(h.0.bus.palette.as_ptr(), h.0.bus.palette.len()) };
        let oam = unsafe { std::slice::from_raw_parts(h.0.bus.oam.as_ptr(), h.0.bus.oam.len()) };
        h.0.bus.ppu.render_scanline(line, vram, pal, oam);
    }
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
    let mut vram690 = Vec::new();
    let mut pal690 = Vec::new();
    for f in 0..=691u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f == 690 {
            vram690 = h.0.bus.vram.clone();
            pal690 = h.0.bus.palette.clone();
            let ora = parse_ppm(&std::fs::read(".framedumps/ang_postA/frame_00690.ppm").unwrap());
            println!("f690 peq={:.6}", peq(gba_emu::gba_framebuffer(&h), &ora));
        }
    }
    let ora = parse_ppm(&std::fs::read(".framedumps/ang_postA/frame_00691.ppm").unwrap());
    println!("f691 baseline peq={:.6} MOS={:04X}", peq(gba_emu::gba_framebuffer(&h), &ora), h.0.bus.ppu.mosaic);
    let mut vdiff=0; for i in 0..vram690.len() { if vram690[i]!=h.0.bus.vram[i] { vdiff+=1; } }
    let mut pdiff=0; for i in 0..pal690.len() { if pal690[i]!=h.0.bus.palette[i] { pdiff+=1; } }
    println!("VRAM bytes changed 690->691: {}  pal: {}", vdiff, pdiff);

    // Try various mosaic sizes
    let saved_mos = h.0.bus.ppu.mosaic;
    for size in 0u16..=15 {
        let mos = size | (size << 4); // BH=BV=size+1
        h.0.bus.ppu.mosaic = mos;
        rerender(&mut h);
        let p = peq(gba_emu::gba_framebuffer(&h), &ora);
        if p > 0.93 || size == 14 || size == 15 || size == 0 {
            println!("  force MOS BH=BV={}: peq={:.6}", size+1, p);
        }
    }
    h.0.bus.ppu.mosaic = saved_mos;

    // Disable mosaic bits on BG2/BG3
    let c2 = h.0.bus.ppu.bgcnt[2];
    let c3 = h.0.bus.ppu.bgcnt[3];
    h.0.bus.ppu.bgcnt[2] = c2 & !0x40;
    h.0.bus.ppu.bgcnt[3] = c3 & !0x40;
    rerender(&mut h);
    println!("mosaic off BG2/3: peq={:.6}", peq(gba_emu::gba_framebuffer(&h), &ora));
    h.0.bus.ppu.bgcnt[2] = c2;
    h.0.bus.ppu.bgcnt[3] = c3;

    // Only BG2 mosaic
    h.0.bus.ppu.bgcnt[3] = c3 & !0x40;
    rerender(&mut h);
    println!("only BG2 mos: peq={:.6}", peq(gba_emu::gba_framebuffer(&h), &ora));
    h.0.bus.ppu.bgcnt[3] = c3;

    // Only BG3 mosaic
    h.0.bus.ppu.bgcnt[2] = c2 & !0x40;
    rerender(&mut h);
    println!("only BG3 mos: peq={:.6}", peq(gba_emu::gba_framebuffer(&h), &ora));
    h.0.bus.ppu.bgcnt[2] = c2;

    // Disable BG0
    let dc = h.0.bus.ppu.dispcnt;
    h.0.bus.ppu.dispcnt = dc & !(1<<8);
    rerender(&mut h);
    println!("no BG0: peq={:.6}", peq(gba_emu::gba_framebuffer(&h), &ora));
    h.0.bus.ppu.dispcnt = dc;

    // Disable blend
    let bc = h.0.bus.ppu.bldcnt;
    h.0.bus.ppu.bldcnt = 0;
    rerender(&mut h);
    println!("no blend: peq={:.6}", peq(gba_emu::gba_framebuffer(&h), &ora));
    h.0.bus.ppu.bldcnt = bc;

    // Post-process: render without mos, then apply screen mosaic of size N
    h.0.bus.ppu.bgcnt[2] = c2 & !0x40;
    h.0.bus.ppu.bgcnt[3] = c3 & !0x40;
    rerender(&mut h);
    let full: Vec<u32> = gba_emu::gba_framebuffer(&h).to_vec();
    h.0.bus.ppu.bgcnt[2] = c2;
    h.0.bus.ppu.bgcnt[3] = c3;
    for n in [15u32, 14, 16, 1] {
        let mut fb = full.clone();
        for y in 0..160u32 {
            for x in 0..240u32 {
                let ox = x / n * n;
                let oy = y / n * n;
                fb[(y*240+x) as usize] = full[(oy*240+ox) as usize];
            }
        }
        // write back and measure
        // peq against ora
        let mut eq=0;
        for i in 0..240*160 {
            let e=((fb[i]&0xFF) as u8, ((fb[i]>>8)&0xFF) as u8, ((fb[i]>>16)&0xFF) as u8);
            if e==ora[i] { eq+=1; }
        }
        println!("post-mosaic screen N={}: peq={:.6}", n, eq as f64/(240.0*160.0));
    }

    // Does oracle f691 look like mosaic of oracle f690?
    let ora690 = parse_ppm(&std::fs::read(".framedumps/ang_postA/frame_00690.ppm").unwrap());
    for n in [15u32, 14, 16] {
        let mut eq=0;
        for y in 0..160u32 {
            for x in 0..240u32 {
                let ox = x / n * n;
                let oy = y / n * n;
                if ora[(y*240+x) as usize] == ora690[(oy*240+ox) as usize] { eq+=1; }
            }
        }
        println!("ora691 == mos(ora690,N={}): {:.6}", n, eq as f64/(240.0*160.0));
    }
    // ora691 == mos(ora691)?
    for n in [15u32, 14, 16, 12, 8] {
        let mut eq=0;
        for y in 0..160u32 {
            for x in 0..240u32 {
                let ox = x / n * n;
                let oy = y / n * n;
                if ora[(y*240+x) as usize] == ora[(oy*240+ox) as usize] { eq+=1; }
            }
        }
        println!("ora691 self-mosaic N={}: {:.6}", n, eq as f64/(240.0*160.0));
    }
    // emu self-mosaic
    let fb = gba_emu::gba_framebuffer(&h).to_vec();
    // re-enable normal render first
    rerender(&mut h);
    let fb = gba_emu::gba_framebuffer(&h).to_vec();
    for n in [15u32, 14] {
        let mut eq=0;
        for y in 0..160u32 {
            for x in 0..240u32 {
                let ox = x / n * n;
                let oy = y / n * n;
                let e=((fb[(y*240+x) as usize]&0xFF) as u8, ((fb[(y*240+x) as usize]>>8)&0xFF) as u8, ((fb[(y*240+x) as usize]>>16)&0xFF) as u8);
                let o=((fb[(oy*240+ox) as usize]&0xFF) as u8, ((fb[(oy*240+ox) as usize]>>8)&0xFF) as u8, ((fb[(oy*240+ox) as usize]>>16)&0xFF) as u8);
                if e==o { eq+=1; }
            }
        }
        println!("emu self-mosaic N={}: {:.6}", n, eq as f64/(240.0*160.0));
    }
}
