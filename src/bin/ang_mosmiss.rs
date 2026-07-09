/// Where is oracle residual color in our VRAM/palette? Is BG map wrong?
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
fn expand(c: u16) -> (u8,u8,u8) {
    let r=(c&0x1F) as u8; let g=((c>>5)&0x1F) as u8; let b=((c>>10)&0x1F) as u8;
    ((r<<3)|(r>>2),(g<<3)|(g>>2),(b<<3)|(b>>2))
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
    for f in 0..=691u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    let ora = parse_ppm(&std::fs::read(".framedumps/ang_postA/frame_00691.ppm").unwrap());
    let pal = &h.0.bus.palette;
    let vram = &h.0.bus.vram;
    // find 0x42D8 in palette
    print!("palette entries matching (198,181,132): ");
    for i in 0..512 {
        let c = pal[i*2] as u16 | ((pal[i*2+1] as u16)<<8);
        if expand(c&0x7FFF) == (198,181,132) { print!("{} ", i); }
    }
    println!();
    // Compare ora f690 (perfect) vs f691 at residual - did ora gain new pixels?
    let ora690 = parse_ppm(&std::fs::read(".framedumps/ang_postA/frame_00690.ppm").unwrap());
    let fb = gba_emu::gba_framebuffer(&h);
    let mut new_in_ora = 0;
    let mut was_in_ora690 = 0;
    for i in 0..240*160 {
        let e=((fb[i]&0xFF) as u8, ((fb[i]>>8)&0xFF) as u8, ((fb[i]>>16)&0xFF) as u8);
        if e != ora[i] {
            if ora690[i] == ora[i] { was_in_ora690 += 1; }
            else { new_in_ora += 1; }
        }
    }
    println!("residual: same as ora690 color={} changed from ora690={}", was_in_ora690, new_in_ora);

    // At residual, does ora690 match our emu (both black)?
    let mut ora690_eq_emu = 0;
    let mut residual = 0;
    for i in 0..240*160 {
        let e=((fb[i]&0xFF) as u8, ((fb[i]>>8)&0xFF) as u8, ((fb[i]>>16)&0xFF) as u8);
        if e != ora[i] {
            residual += 1;
            if e == ora690[i] { ora690_eq_emu += 1; }
        }
    }
    println!("residual where emu==ora690: {}/{}", ora690_eq_emu, residual);

    // So oracle CHANGED from f690 to f691 at residual sites, introducing new colors.
    // Our VRAM didn't change. Mid-frame VRAM writes during f691?
    // Check DMA during f691
    h.0.bus.evt_enable = true;
    h.0.bus.evt_log.clear();
    // re-run just by... need fresh. Instead instrument next frames from 688.
}
