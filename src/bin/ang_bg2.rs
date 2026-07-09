fn peq(a: &[u32], b: &[u8]) -> f64 {
    let n = a.len().min(b.len()/4);
    let mut eq=0usize;
    for i in 0..n {
        let e=a[i];
        let r=b[i*4] as u32|((b[i*4+1] as u32)<<8)|((b[i*4+2] as u32)<<16)|((b[i*4+3] as u32)<<24);
        if e==r {eq+=1;}
    }
    eq as f64 / n as f64
}
fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    for f in 0..692u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    let ref_fb = std::fs::read(".framedumps/ang_rechk_s/frame_00691.rgba").unwrap();
    let vram=h.0.bus.vram.clone();
    let pal=h.0.bus.palette.clone();
    let oam=h.0.bus.oam.clone();
    let base_dispcnt=h.0.bus.ppu.dispcnt;
    let base_bld=h.0.bus.ppu.bldcnt;
    let base_alpha=h.0.bus.ppu.bldalpha;

    let variants = [
        ("normal", base_dispcnt, base_bld, base_alpha),
        ("no BG2", base_dispcnt & !(1<<10), base_bld, base_alpha),
        ("no BG3", base_dispcnt & !(1<<11), base_bld, base_alpha),
        ("no BG0", base_dispcnt & !(1<<8), base_bld, base_alpha),
        ("BG3 only", (base_dispcnt & !0x1F00) | (1<<11), 0, 0),
        ("BG2 only", (base_dispcnt & !0x1F00) | (1<<10), 0, 0),
        ("BG2+3 no blend", base_dispcnt, 0, 0),
        ("blend EVA16 EVB0", base_dispcnt, base_bld, 0x0010),
        ("blend EVA8 EVB8", base_dispcnt, base_bld, 0x0808),
        ("no blend mode", base_dispcnt, base_bld & !0xC0, base_alpha),
        ("brighten", base_dispcnt, (base_bld & !0xC0) | 0x80, base_alpha),
    ];
    for (name, disc, bld, alp) in variants {
        h.0.bus.ppu.dispcnt=disc;
        h.0.bus.ppu.bldcnt=bld;
        h.0.bus.ppu.bldalpha=alp;
        for line in 0..160u16 {
            h.0.bus.ppu.render_scanline(line,&vram,&pal,&oam);
        }
        let fb=gba_emu::gba_framebuffer(&h);
        println!("{:20} peq={:.6} disc={:04X} bld={:04X} alp={:04X}", name, peq(fb,&ref_fb), disc, bld, alp);
    }

    // Inspect BG2 map non-zero entries and tile usage
    let bg2 = h.0.bus.ppu.bgcnt[2];
    let sb = ((bg2>>8)&0x1F) as usize * 0x800;
    let mut nz=0; let mut tiles=std::collections::BTreeSet::new();
    for i in 0..32*32 {
        let e = vram[sb+i*2] as u16 | ((vram[sb+i*2+1] as u16)<<8);
        if e != 0 { nz+=1; tiles.insert(e&0x3FF); }
    }
    println!("BG2 map nz entries={} unique tiles={:?}", nz, tiles.iter().take(20).collect::<Vec<_>>());

    let bg3 = h.0.bus.ppu.bgcnt[3];
    let sb3 = ((bg3>>8)&0x1F) as usize * 0x800;
    let mut nz3=0; let mut tiles3=std::collections::BTreeSet::new();
    for i in 0..32*32 {
        let e = vram[sb3+i*2] as u16 | ((vram[sb3+i*2+1] as u16)<<8);
        if e != 0 { nz3+=1; tiles3.insert(e&0x3FF); }
    }
    println!("BG3 map nz entries={} unique tiles count={}", nz3, tiles3.len());

    // Find gold in palette
    for i in 0..256 {
        let c = pal[i*2] as u16 | ((pal[i*2+1] as u16)<<8);
        let r = (c & 0x1F) * 255 / 31;
        let g = ((c>>5)&0x1F) * 255 / 31;
        let b = ((c>>10)&0x1F) * 255 / 31;
        if (r as i32 - 198).abs() < 20 && (g as i32 - 181).abs() < 20 && (b as i32 - 132).abs() < 20 {
            println!("pal[{}]={:04X} rgb={},{},{}", i, c, r, g, b);
        }
    }
}
