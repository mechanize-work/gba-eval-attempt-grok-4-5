/// Force DISPCNT bit6 (1D OBJ map) and measure peq at attack frames.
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
        let p=fb[i]; let e=((p&0xFF) as u8, ((p>>8)&0xFF) as u8, ((p>>16)&0xFF) as u8);
        if e==ora[i] { eq+=1; }
    }
    eq as f64 / (240.0*160.0)
}
fn run(force_1d: bool, force_2d: bool) {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
        (760,0x001),(780,0x000),
    ];
    let mut ei = 0;
    for f in 0..=780u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei += 1;
        }
        if force_1d { h.0.bus.ppu.dispcnt |= 1<<6; }
        if force_2d { h.0.bus.ppu.dispcnt &= !(1<<6); }
        gba_emu::gba_run_frame(&mut h);
        // re-apply after frame in case game overwrites
        if force_1d { h.0.bus.ppu.dispcnt |= 1<<6; }
        if force_2d { h.0.bus.ppu.dispcnt &= !(1<<6); }
        // Actually need force DURING frame. Patch: set before run and also
        // intercept - simpler to re-render by setting then calling render.
        let _ = gba_emu::gba_take_audio(&mut h);
        if f == 760 || f == 761 || f == 762 || f == 765 || f == 770 || f == 778 || f == 780 {
            // force mapping then re-render all lines
            if force_1d { h.0.bus.ppu.dispcnt |= 1<<6; }
            if force_2d { h.0.bus.ppu.dispcnt &= !(1<<6); }
            // re-render framebuffer
            for line in 0..160u16 {
                let vram = unsafe { std::slice::from_raw_parts(h.0.bus.vram.as_ptr(), h.0.bus.vram.len()) };
                let pal = unsafe { std::slice::from_raw_parts(h.0.bus.palette.as_ptr(), h.0.bus.palette.len()) };
                let oam = unsafe { std::slice::from_raw_parts(h.0.bus.oam.as_ptr(), h.0.bus.oam.len()) };
                h.0.bus.ppu.render_scanline(line, vram, pal, oam);
            }
            let ora = parse_ppm(&std::fs::read(format!(".framedumps/ang_fix920/frame_{:05}.ppm", f)).unwrap());
            let p = peq(gba_emu::gba_framebuffer(&h), &ora);
            println!("  f{} peq={:.6} DISPCNT={:04X}", f, p, h.0.bus.ppu.dispcnt);
        }
    }
}
fn main() {
    println!("normal (no force, just re-render end state):");
    run(false, false);
    println!("force 1D:");
    run(true, false);
    println!("force 2D:");
    run(false, true);
}
