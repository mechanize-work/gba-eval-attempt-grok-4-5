//! At residual positions, what tile/color does each BG produce?
fn bgr_to_rgb(c: u16) -> (u8,u8,u8) {
    let r5=(c&0x1F) as u8; let g5=((c>>5)&0x1F) as u8; let b5=((c>>10)&0x1F) as u8;
    ((r5<<3)|(r5>>2), (g5<<3)|(g5>>2), (b5<<3)|(b5>>2))
}
fn sample_bg(vram: &[u8], pal: &[u8], cnt: u16, hofs: u16, vofs: u16, x: u16, y: u16, mos: u16) -> (u16, u32, u8, (u8,u8,u8)) {
    let mosaic_on = (cnt & 0x40) != 0;
    let mos_h = if mosaic_on { ((mos & 0xF) + 1) as u16 } else { 1 };
    let mos_v = if mosaic_on { (((mos >> 4) & 0xF) + 1) as u16 } else { 1 };
    let yy = if mos_v > 1 { y / mos_v * mos_v } else { y };
    let xx = if mos_h > 1 { x / mos_h * mos_h } else { x };
    let scroll_y = (yy as u32).wrapping_add(vofs as u32);
    let scroll_x = (xx as u32).wrapping_add(hofs as u32);
    let map_w = 32u32; // size 0
    let map_h = 32u32;
    let map_x = scroll_x % (map_w * 8);
    let map_y = scroll_y % (map_h * 8);
    let tile_x = map_x / 8;
    let tile_y = map_y / 8;
    let fine_x = map_x % 8;
    let fine_y = map_y % 8;
    let char_base = ((cnt >> 2) & 3) as u32 * 0x4000;
    let screen_base = ((cnt >> 8) & 0x1F) as u32 * 0x800;
    let entry_off = screen_base + (tile_y * 32 + tile_x) * 2;
    let entry = vram[entry_off as usize] as u16 | ((vram[entry_off as usize + 1] as u16) << 8);
    let tile_id = (entry & 0x3FF) as u32;
    let flip_h = entry & 0x400 != 0;
    let flip_v = entry & 0x800 != 0;
    let pal_bank = ((entry >> 12) & 0xF) as u32;
    let fx = if flip_h { 7 - fine_x } else { fine_x };
    let fy = if flip_v { 7 - fine_y } else { fine_y };
    let toff = char_base + tile_id * 32 + fy * 4 + (fx / 2);
    let b = *vram.get(toff as usize).unwrap_or(&0);
    let color_idx = if fx & 1 != 0 { b >> 4 } else { b & 0xF };
    let rgb = if color_idx == 0 {
        (0,0,0)
    } else {
        let pi = (pal_bank * 16 + color_idx as u32) as usize;
        let c = pal[pi*2] as u16 | ((pal[pi*2+1] as u16)<<8);
        bgr_to_rgb(c & 0x7FFF)
    };
    (entry, tile_id, color_idx, rgb)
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
    for f in 0..=691u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    let vram=&h.0.bus.vram;
    let pal=&h.0.bus.palette;
    let mos=h.0.bus.ppu.mosaic;
    let r=std::fs::read(".framedumps/ang_rechk2/frame_00691.rgba").unwrap();
    let pts = [(16u16,45u16),(23,45),(80,45),(85,45),(100,50),(120,60),(200,100)];
    for (x,y) in pts {
        let o=(r[(y as usize*240+x as usize)*4],
               r[(y as usize*240+x as usize)*4+1],
               r[(y as usize*240+x as usize)*4+2]);
        println!("=== ({},{}) ora={:?} ===", x,y,o);
        for bg in [2usize,3] {
            let cnt=h.0.bus.ppu.bgcnt[bg];
            let (e1,t1,c1,rgb1)=sample_bg(vram,pal,cnt,0,0,x,y,mos);
            // without mosaic
            let cnt2=cnt & !0x40;
            let (e2,t2,c2,rgb2)=sample_bg(vram,pal,cnt2,0,0,x,y,mos);
            println!("  BG{} MOS: entry={:04X} tile={} idx={} rgb={:?}", bg,e1,t1,c1,rgb1);
            println!("  BG{} raw: entry={:04X} tile={} idx={} rgb={:?}", bg,e2,t2,c2,rgb2);
        }
    }
    // Count: how often does raw BG3 (no mos) match residual ora color?
    let mut hit3=0; let mut hit2=0; let mut tot=0;
    for y in 0..160u16 {
        for x in 0..240u16 {
            let i=(y as usize*240+x as usize)*4;
            let o=(r[i],r[i+1],r[i+2]);
            let x0=x/15*15; let y0=y/15*15;
            let io=(y0 as usize*240+x0 as usize)*4;
            let oo=(r[io],r[io+1],r[io+2]);
            if o==oo { continue; }
            tot+=1;
            let (_,_,_,rgb3)=sample_bg(vram,pal,h.0.bus.ppu.bgcnt[3]&!0x40,0,0,x,y,mos);
            let (_,_,_,rgb2)=sample_bg(vram,pal,h.0.bus.ppu.bgcnt[2]&!0x40,0,0,x,y,mos);
            if rgb3==o { hit3+=1; }
            if rgb2==o { hit2+=1; }
        }
    }
    println!("residual matched by raw BG3: {}/{}", hit3, tot);
    println!("residual matched by raw BG2: {}/{}", hit2, tot);
}
