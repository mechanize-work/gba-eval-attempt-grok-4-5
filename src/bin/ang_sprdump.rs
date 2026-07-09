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
fn rgb(p: u32) -> (u8,u8,u8) { ((p&0xFF) as u8, ((p>>8)&0xFF) as u8, ((p>>16)&0xFF) as u8) }
fn dump_spr(oam: &[u8], spr: usize) {
    let o = spr*8;
    let a0 = oam[o] as u16 | ((oam[o+1] as u16)<<8);
    let a1 = oam[o+2] as u16 | ((oam[o+3] as u16)<<8);
    let a2 = oam[o+4] as u16 | ((oam[o+5] as u16)<<8);
    println!("spr{} a0={:04X} a1={:04X} a2={:04X}", spr, a0, a1, a2);
}
fn main() {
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
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f == 760 || f == 761 || f == 762 || f == 778 || f == 780 {
            println!("=== f{} DISPCNT={:04X} BLDCNT={:04X} BLDALPHA={:04X} BLDY={:04X} MOS={:04X}",
                f, h.0.bus.ppu.dispcnt, h.0.bus.ppu.bldcnt, h.0.bus.ppu.bldalpha,
                h.0.bus.ppu.bldy, h.0.bus.ppu.mosaic);
            println!("  bgcnt: {:04X} {:04X} {:04X} {:04X}",
                h.0.bus.ppu.bgcnt[0], h.0.bus.ppu.bgcnt[1],
                h.0.bus.ppu.bgcnt[2], h.0.bus.ppu.bgcnt[3]);
            for s in 0..40 { dump_spr(&h.0.bus.oam, s); }
            // dump 16x16 patch of fb and ora at (120,19)
            let fb = gba_emu::gba_framebuffer(&h);
            let ora = parse_ppm(&std::fs::read(format!(".framedumps/ang_fix920/frame_{:05}.ppm", f)).unwrap());
            println!("  patch emu vs ora around (120,19)-(151,50):");
            for y in 19..50 {
                let mut line_e = String::new();
                let mut line_o = String::new();
                let mut line_d = String::new();
                for x in 120..152 {
                    let pi = y*240+x;
                    let e = rgb(fb[pi]);
                    let o = ora[pi];
                    // compact: use first channel / 32 as hex-ish
                    let ce = |c: (u8,u8,u8)| -> char {
                        if c == (0,0,0) { '.' }
                        else if c.0 > 200 && c.1 > 150 { 'W' } // light flesh
                        else if c.0 > 150 && c.1 > 100 { 'F' } // flesh
                        else if c.0 > 90 && c.1 < 80 { 'B' } // brown
                        else if c.0 > 100 && c.1 < 30 { 'R' } // red
                        else if c.1 > 60 && c.0 < 100 { 'g' } // green-gray bg
                        else { '#' }
                    };
                    line_e.push(ce(e));
                    line_o.push(ce(o));
                    line_d.push(if e==o { ' ' } else { 'X' });
                }
                println!("  y{:02} e:{} o:{} d:{}", y, line_e, line_o, line_d);
            }
            // check VRAM tile 0-32 OBJ
            let vram = &h.0.bus.vram;
            // OBJ tiles at 0x10000
            print!("  OBJ tile0 first 16 bytes: ");
            for i in 0..16 { print!("{:02X} ", vram[0x10000+i]); }
            println!();
            print!("  OBJ tile20 first 16: ");
            for i in 0..16 { print!("{:02X} ", vram[0x10000+20*32+i]); }
            println!();
            // palette OBJ bank 0
            print!("  OBJ pal0: ");
            for i in 0..16 {
                let off = (256+i)*2;
                let c = h.0.bus.palette[off] as u16 | ((h.0.bus.palette[off+1] as u16)<<8);
                print!("{:04X} ", c);
            }
            println!();
        }
    }
}
