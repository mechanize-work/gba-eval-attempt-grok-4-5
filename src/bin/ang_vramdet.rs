fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    let mut vram_691 = Vec::new();
    let mut pal_691 = Vec::new();
    let mut oam_691 = Vec::new();
    for f in 0..=735u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f == 691 {
            vram_691 = h.0.bus.vram.clone();
            pal_691 = h.0.bus.palette.clone();
            oam_691 = h.0.bus.oam.clone();
            let p = &h.0.bus.ppu;
            println!("f691 DISPCNT={:04X} MOS={:04X}", p.dispcnt, p.mosaic);
            for bg in 0..4 {
                let c = p.bgcnt[bg];
                println!("  BG{} CNT={:04X} HOFS={:04X} VOFS={:04X} en={}",
                    bg, c, p.bghofs[bg], p.bgvofs[bg], (p.dispcnt >> (8+bg)) & 1);
            }
            // Map dumps: count non-zero per screenblock
            for sb in 0..32 {
                let base = sb * 0x800;
                let mut nz = 0u32;
                let mut sum = 0u32;
                for i in 0..0x800 {
                    if h.0.bus.vram[base+i] != 0 { nz += 1; sum += h.0.bus.vram[base+i] as u32; }
                }
                if nz > 0 {
                    println!("  VRAM sb{} base={:04X} nz_bytes={} sum={}", sb, base, nz, sum);
                }
            }
            // OAM sprites
            let mut nobj = 0;
            for i in 0..128 {
                let a0 = u16::from_le_bytes([h.0.bus.oam[i*8], h.0.bus.oam[i*8+1]]);
                if a0 & 0x0300 != 0x0200 { // not disabled
                    nobj += 1;
                    if nobj <= 5 {
                        let a1 = u16::from_le_bytes([h.0.bus.oam[i*8+2], h.0.bus.oam[i*8+3]]);
                        let a2 = u16::from_le_bytes([h.0.bus.oam[i*8+4], h.0.bus.oam[i*8+5]]);
                        println!("  OBJ{} a0={:04X} a1={:04X} a2={:04X}", i, a0, a1, a2);
                    }
                }
            }
            println!("  active OBJs (approx)={}", nobj);
        }
        if f == 735 {
            let mut diff = 0u32;
            for i in 0..vram_691.len() {
                if h.0.bus.vram[i] != vram_691[i] { diff += 1; }
            }
            println!("f735 vs f691 VRAM byte diffs={}", diff);
            // which regions
            for region in [(0usize,0x10000,"full"), (0xC000,0x800,"BG0map"), (0xD800,0x800,"BG2map"), (0xE000,0x800,"BG3map"), (0x10000,0x8000,"objvram")] {
                let (off,len,name)=region;
                if off+len > h.0.bus.vram.len() { continue; }
                let mut d=0u32;
                for i in 0..len {
                    if h.0.bus.vram[off+i] != vram_691[off+i] { d+=1; }
                }
                println!("  region {} diffs={}", name, d);
            }
            let mut pd=0u32;
            for i in 0..pal_691.len() {
                if h.0.bus.palette[i] != pal_691[i] { pd+=1; }
            }
            let mut od=0u32;
            for i in 0..oam_691.len() {
                if h.0.bus.oam[i] != oam_691[i] { od+=1; }
            }
            println!("  PAL diffs={} OAM diffs={}", pd, od);
            let p = &h.0.bus.ppu;
            println!("f735 DISPCNT={:04X} MOS={:04X}", p.dispcnt, p.mosaic);
        }
    }
}
