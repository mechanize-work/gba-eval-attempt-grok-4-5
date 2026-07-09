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
fn rgba(fb:&[u32],i:usize)->(u8,u8,u8){
    ((fb[i]&0xFF) as u8, ((fb[i]>>8)&0xFF) as u8, ((fb[i]>>16)&0xFF) as u8)
}
fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![(150,0x008),(170,0x000)];
    let mut ei=0usize;
    let mut prev: Option<Vec<u32>> = None;
    for f in 0..=200u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let fb: Vec<u32> = gba_emu::gba_framebuffer(&h)[..240*160].to_vec();
        if f >= 148 && f <= 200 {
            let ppm = std::fs::read(format!(".framedumps/ang_fres691/frame_{:05}.ppm", f)).unwrap();
            let peq = peq_ppm(&fb, &ppm);
            // diff from prev emu frame
            let mut ch=0usize;
            if let Some(ref p) = prev {
                for i in 0..240*160 { if p[i]!=fb[i] { ch+=1; } }
            }
            let ppu=&h.0.bus.ppu;
            // sample center-ish and a red pixel area
            let c = rgba(&fb, 80*240+120);
            let c2 = rgba(&fb, 100*240+50);
            println!(
                "f{} peq={:.4} emu_delta={} DISPCNT={:04X} BLD={:04X}/{:04X}/{:04X} MOS={:04X} px= {:?}/{:?}",
                f, peq, ch, ppu.dispcnt, ppu.bldcnt, ppu.bldalpha, ppu.bldy, ppu.mosaic, c, c2
            );
        }
        prev = Some(fb);
    }
}
