fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    for f in 0..=735u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if matches!(f, 688|690|691|700|734|735) {
            let p = &h.0.bus.ppu;
            println!(
                "f{} DISPCNT={:04X} MOS={:04X} BG0CNT={:04X} BG1={:04X} BG2={:04X} BG3={:04X}",
                f, p.dispcnt, p.mosaic, p.bgcnt[0], p.bgcnt[1], p.bgcnt[2], p.bgcnt[3]
            );
            println!(
                "  HOFS={:04X}/{:04X}/{:04X}/{:04X} VOFS={:04X}/{:04X}/{:04X}/{:04X}",
                p.bghofs[0], p.bghofs[1], p.bghofs[2], p.bghofs[3],
                p.bgvofs[0], p.bgvofs[1], p.bgvofs[2], p.bgvofs[3]
            );
            let cnt = p.bgcnt[0];
            let char_base = ((cnt >> 2) & 3) as usize * 0x4000;
            let screen_base = ((cnt >> 8) & 0x1F) as usize * 0x800;
            let vram = &h.0.bus.vram;
            let mut nz = 0u32;
            for i in 0..32*32 {
                let e = u16::from_le_bytes([vram[screen_base+i*2], vram[screen_base+i*2+1]]);
                if e & 0x3FF != 0 { nz += 1; }
            }
            println!("  BG0 screen_base={:X} char_base={:X} nonzero_map={}", screen_base, char_base, nz);
            for &(sx,sy) in &[(16u32,45u32),(0,45),(30,45),(80,45),(16,150)] {
                let y = sy + p.bgvofs[0] as u32;
                let x = sx + p.bghofs[0] as u32;
                let tx = (x/8)%32; let ty = (y/8)%32;
                let entry_off = screen_base + (ty as usize*32 + tx as usize)*2;
                let entry = u16::from_le_bytes([vram[entry_off], vram[entry_off+1]]);
                // also sample rendered pixel
                let fb = gba_emu::gba_framebuffer(&h);
                let pi = (sy as usize*240 + sx as usize)*4;
                println!("  scr({},{}) map=({},{}) entry={:04X} tid={} pix=({},{},{})",
                    sx,sy,tx,ty,entry,entry&0x3FF, fb[pi], fb[pi+1], fb[pi+2]);
            }
            // BG2/BG3 map nonzero
            for bg in 2..=3 {
                let cnt = p.bgcnt[bg];
                let sb = ((cnt >> 8) & 0x1F) as usize * 0x800;
                let mut nz=0u32;
                for i in 0..32*32 {
                    let e = u16::from_le_bytes([vram[sb+i*2], vram[sb+i*2+1]]);
                    if e & 0x3FF != 0 { nz+=1; }
                }
                println!("  BG{} sb={:X} nz={} HOFS={:04X} VOFS={:04X} prio={} mos={}",
                    bg, sb, nz, p.bghofs[bg], p.bgvofs[bg], cnt&3, (cnt&0x40)!=0);
            }
        }
    }
}
