/// Compare 1D vs 2D tile mapping hypothesis and dump OBJ tiles used by player spr.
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
    let mut prev_oam = vec![0u8; 1024];
    let mut prev_vram_obj = vec![0u8; 32*1024];
    for f in 0..=790u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f < 758 { continue; }
        let oam = &h.0.bus.oam;
        let a0 = oam[9*8] as u16 | ((oam[9*8+1] as u16)<<8);
        let a1 = oam[9*8+2] as u16 | ((oam[9*8+3] as u16)<<8);
        let a2 = oam[9*8+4] as u16 | ((oam[9*8+5] as u16)<<8);
        let a0b = oam[10*8] as u16 | ((oam[10*8+1] as u16)<<8);
        let a1b = oam[10*8+2] as u16 | ((oam[10*8+3] as u16)<<8);
        let a2b = oam[10*8+4] as u16 | ((oam[10*8+5] as u16)<<8);
        // count OAM/VRAM changes
        let mut oam_ch = 0; for i in 0..1024 { if oam[i]!=prev_oam[i] { oam_ch+=1; } }
        let mut vr_ch = 0;
        for i in 0..32*1024 {
            if h.0.bus.vram[0x10000+i] != prev_vram_obj[i] { vr_ch+=1; }
        }
        prev_oam = oam.clone();
        prev_vram_obj = h.0.bus.vram[0x10000..0x10000+32*1024].to_vec();

        let ppath = format!(".framedumps/ang_fix920/frame_{:05}.ppm", f);
        let p = if std::path::Path::new(&ppath).exists() {
            peq(gba_emu::gba_framebuffer(&h), &parse_ppm(&std::fs::read(&ppath).unwrap()))
        } else { -1.0 };
        println!("f{} peq={:.6} spr9={:04X}/{:04X}/{:04X} spr10={:04X}/{:04X}/{:04X} oamΔ={} vramOBJΔ={} DISPCNT={:04X}",
            f, p, a0, a1, a2, a0b, a1b, a2b, oam_ch, vr_ch, h.0.bus.ppu.dispcnt);

        // For key frames, dump which tiles have non-zero data near base
        if f == 760 || f == 761 || f == 762 || f == 765 || f == 778 {
            let tile = (a2 & 0x3FF) as usize;
            print!("  non-zero OBJ tiles near {}: ", tile);
            for t in tile.saturating_sub(4)..(tile+40).min(1024) {
                let base = 0x10000 + t*32;
                let nz = h.0.bus.vram[base..base+32].iter().any(|&b| b!=0);
                if nz { print!("{} ", t); }
            }
            println!();
            // checksum of tiles used by 2D vs 1D for 32x32
            let shape = (a0>>14)&3; let size=(a1>>14)&3;
            let (sw,sh) = match (shape,size) {
                (0,2)=>(32,32),(2,2)=>(16,32),(0,1)=>(16,16),(2,1)=>(8,32),(2,0)=>(8,16),
                (1,2)=>(32,16),_ => (16,32)
            };
            let tw = sw/8; let th = sh/8;
            print!("  2D tiles: ");
            for ty in 0..th { for tx in 0..tw {
                let tn = tile + ty*32 + tx;
                let base = 0x10000 + tn*32;
                let sum: u32 = h.0.bus.vram[base..base+32].iter().map(|&b| b as u32).sum();
                print!("{}:{:04X} ", tn, sum);
            }}
            println!();
            print!("  1D tiles: ");
            for ty in 0..th { for tx in 0..tw {
                let tn = tile + ty*tw + tx;
                let base = 0x10000 + tn*32;
                let sum: u32 = h.0.bus.vram[base..base+32].iter().map(|&b| b as u32).sum();
                print!("{}:{:04X} ", tn, sum);
            }}
            println!();
        }
    }
}
