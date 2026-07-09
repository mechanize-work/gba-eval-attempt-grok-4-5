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
    for f in 0..=822u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    let ora = parse_ppm(&std::fs::read(".framedumps/ang_postA/frame_00822.ppm").unwrap());
    let fb = gba_emu::gba_framebuffer(&h).to_vec();
    let vram=h.0.bus.vram.clone();
    let pal=h.0.bus.palette.clone();
    let oam=h.0.bus.oam.clone();

    // BG only
    h.0.bus.ppu.dispcnt &= !0x1000;
    for line in 0..160u16 { h.0.bus.ppu.render_scanline(line,&vram,&pal,&oam); }
    let bg: Vec<_> = (0..240*160).map(|i| rgb(gba_emu::gba_framebuffer(&h)[i])).collect();

    // OBJ only  
    h.0.bus.ppu.dispcnt |= 0x1000;
    h.0.bus.ppu.dispcnt &= !0x0F00; // clear BGs, keep OBJ
    h.0.bus.ppu.dispcnt |= 0x1000;
    // actually need only OBJ: DC was 1D00 = 0x1000|0x800|0x400|0x100
    h.0.bus.ppu.dispcnt = 0x1000;
    h.0.bus.ppu.bldcnt = 0;
    for line in 0..160u16 { h.0.bus.ppu.render_scanline(line,&vram,&pal,&oam); }
    let obj: Vec<_> = (0..240*160).map(|i| rgb(gba_emu::gba_framebuffer(&h)[i])).collect();

    let mut ora_eq_bg=0; let mut ora_eq_obj=0; let mut emu_eq_obj=0; let mut tot=0;
    let mut shown=0;
    for y in 0..160 {
        for x in 0..240 {
            let e=rgb(fb[y*240+x]);
            if e != ora[y*240+x] {
                tot+=1;
                if ora[y*240+x]==bg[y*240+x] { ora_eq_bg+=1; }
                if ora[y*240+x]==obj[y*240+x] { ora_eq_obj+=1; }
                if e==obj[y*240+x] { emu_eq_obj+=1; }
                if shown<12 {
                    println!("  ({},{}) emu={:?} ora={:?} bg={:?} obj={:?}",
                        x,y,e,ora[y*240+x],bg[y*240+x],obj[y*240+x]);
                    shown+=1;
                }
            }
        }
    }
    println!("residual={tot}: ora==bg {ora_eq_bg}, ora==obj {ora_eq_obj}, emu==obj {emu_eq_obj}");

    // Is ora residual a blend of obj and bg?
    let eva=9u32; let evb=5u32;
    let mut blend_hit=0;
    for y in 0..160 {
        for x in 0..240 {
            let e=rgb(fb[y*240+x]);
            if e != ora[y*240+x] {
                let o=obj[y*240+x]; let b=bg[y*240+x];
                if o==(0,0,0) { continue; }
                let r5=|c:u8| (c>>3) as u32;
                let enc=|v:u32| ((v<<3)|(v>>2)) as u8;
                let br=enc(((r5(o.0)*eva+r5(b.0)*evb)/16).min(31));
                let bg_=enc(((r5(o.1)*eva+r5(b.1)*evb)/16).min(31));
                let bb=enc(((r5(o.2)*eva+r5(b.2)*evb)/16).min(31));
                if (br,bg_,bb)==ora[y*240+x] { blend_hit+=1; }
            }
        }
    }
    println!("ora==blend(obj,bg) EVA9 EVB5: {blend_hit}/{tot}");

    // Try all EVA EVB
    let mut best=0; let mut bp=(0,0);
    for eva in 0..=16u32 {
        for evb in 0..=16u32 {
            let mut hit=0;
            for y in 0..160 {
                for x in 0..240 {
                    let e=rgb(fb[y*240+x]);
                    if e != ora[y*240+x] {
                        let o=obj[y*240+x]; let b=bg[y*240+x];
                        if o==(0,0,0) { continue; }
                        let r5=|c:u8| (c>>3) as u32;
                        let enc=|v:u32| ((v<<3)|(v>>2)) as u8;
                        let br=enc(((r5(o.0)*eva+r5(b.0)*evb)/16).min(31));
                        let bg_=enc(((r5(o.1)*eva+r5(b.1)*evb)/16).min(31));
                        let bb=enc(((r5(o.2)*eva+r5(b.2)*evb)/16).min(31));
                        if (br,bg_,bb)==ora[y*240+x] { hit+=1; }
                    }
                }
            }
            if hit>best { best=hit; bp=(eva,evb); }
        }
    }
    println!("best blend match: EVA={} EVB={} hit={best}/{tot}", bp.0, bp.1);
}
