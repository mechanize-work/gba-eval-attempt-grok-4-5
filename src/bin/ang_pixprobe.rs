fn bgr_to_rgb(c: u16) -> (u8,u8,u8) {
    let r5=(c&0x1F) as u8; let g5=((c>>5)&0x1F) as u8; let b5=((c>>10)&0x1F) as u8;
    ((r5<<3)|(r5>>2), (g5<<3)|(g5>>2), (b5<<3)|(b5>>2))
}
fn sample_text(vram:&[u8], pal:&[u8], cnt:u16, x:u16, y:u16, hofs:u16, vofs:u16) -> (u16,u8,(u8,u8,u8), bool) {
    let colors256 = (cnt & 0x80) != 0;
    let char_base = ((cnt >> 2) & 3) as u32 * 0x4000;
    let screen_base = ((cnt >> 8) & 0x1F) as u32 * 0x800;
    let sx = (x as u32).wrapping_add(hofs as u32) % 256;
    let sy = (y as u32).wrapping_add(vofs as u32) % 256;
    let tx=sx/8; let ty=sy/8; let fx=sx%8; let fy=sy%8;
    let off = (screen_base + (ty*32+tx)*2) as usize;
    let e = vram[off] as u16 | ((vram[off+1] as u16)<<8);
    let tid=(e&0x3FF) as u32;
    let flip_h=e&0x400!=0; let flip_v=e&0x800!=0;
    let bank=((e>>12)&0xF) as u32;
    let fxx = if flip_h {7-fx} else {fx};
    let fyy = if flip_v {7-fy} else {fy};
    let (idx, opaque) = if colors256 {
        let t=char_base+tid*64+fyy*8+fxx;
        let i=*vram.get(t as usize).unwrap_or(&0);
        (i, i!=0)
    } else {
        let t=char_base+tid*32+fyy*4+(fxx/2);
        let b=*vram.get(t as usize).unwrap_or(&0);
        let i = if fxx&1!=0 {b>>4} else {b&0xF};
        (i, i!=0)
    };
    let rgb = if !opaque { (0,0,0) } else if colors256 {
        let c=pal[idx as usize*2] as u16|((pal[idx as usize*2+1] as u16)<<8);
        bgr_to_rgb(c&0x7FFF)
    } else {
        let pi=(bank*16+idx as u32) as usize;
        let c=pal[pi*2] as u16|((pal[pi*2+1] as u16)<<8);
        bgr_to_rgb(c&0x7FFF)
    };
    (e, idx, rgb, opaque)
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
    let vram=&h.0.bus.vram[..];
    let pal=&h.0.bus.palette[..];
    let p=&h.0.bus.ppu;
    let r=std::fs::read(".framedumps/ang_rechk2/frame_00691.rgba").unwrap();
    let fb=gba_emu::gba_framebuffer(&h);
    let pts=[(15u16,45u16),(16,45),(20,45),(29,45),(15,50),(20,50),(80,45),(85,45),(120,150)];
    for (x,y) in pts {
        let oi=((y as usize)*240+(x as usize));
        let ora=(r[oi*4],r[oi*4+1],r[oi*4+2]);
        let em=((fb[oi]&0xFF) as u8,((fb[oi]>>8)&0xFF) as u8,((fb[oi]>>16)&0xFF) as u8);
        println!("\n=== ({},{}) ora={:?} emu={:?} ===", x,y,ora,em);
        for bg in [0usize,1,2,3] {
            let (e,idx,rgb,op)=sample_text(vram,pal,p.bgcnt[bg],x,y,p.bghofs[bg],p.bgvofs[bg]);
            println!("  BG{} entry={:04X} idx={} op={} rgb={:?} prio={}",
                bg,e,idx,op,rgb, p.bgcnt[bg]&3);
        }
        // also mosaiced sample
        let mh=15u16; let mv=15u16;
        let xx=x/mh*mh; let yy=y/mv*mv;
        for bg in [2usize,3] {
            let (e,idx,rgb,op)=sample_text(vram,pal,p.bgcnt[bg],xx,yy,p.bghofs[bg],p.bgvofs[bg]);
            println!("  BG{} MOS@({},{}) entry={:04X} idx={} op={} rgb={:?}", bg,xx,yy,e,idx,op,rgb);
        }
    }
    // Count how many residual positions have BG3 opaque gold
    let gold=(198u8,181,132);
    let mut bg3_gold_at_res=0;
    let mut bg3_op_at_res=0;
    let mut bg2_op_at_res=0;
    let mut res=0;
    for y in 0..160u16 {
        for x in 0..240u16 {
            let oi=(y as usize)*240+(x as usize);
            let o=(r[oi*4],r[oi*4+1],r[oi*4+2]);
            let x0=x/15*15; let y0=y/15*15;
            let oo=(r[((y0 as usize)*240+(x0 as usize))*4],
                    r[((y0 as usize)*240+(x0 as usize))*4+1],
                    r[((y0 as usize)*240+(x0 as usize))*4+2]);
            if o==oo { continue; }
            res+=1;
            let (_,_,rgb3,op3)=sample_text(vram,pal,p.bgcnt[3],x,y,0,0);
            let (_,_,_,op2)=sample_text(vram,pal,p.bgcnt[2],x,y,0,0);
            if op3 { bg3_op_at_res+=1; }
            if op2 { bg2_op_at_res+=1; }
            if op3 && rgb3==gold { bg3_gold_at_res+=1; }
            if o==rgb3 && op3 { /* match */ }
        }
    }
    // recount matches
    let mut bg3_match=0;
    let mut bg3_match_if_top=0;
    for y in 0..160u16 {
        for x in 0..240u16 {
            let oi=(y as usize)*240+(x as usize);
            let o=(r[oi*4],r[oi*4+1],r[oi*4+2]);
            let x0=x/15*15; let y0=y/15*15;
            let j=((y0 as usize)*240+(x0 as usize));
            let oo=(r[j*4],r[j*4+1],r[j*4+2]);
            if o==oo { continue; }
            let (_,_,rgb3,op3)=sample_text(vram,pal,p.bgcnt[3],x,y,0,0);
            let (_,_,_,op2)=sample_text(vram,pal,p.bgcnt[2],x,y,0,0);
            if op3 && rgb3==o { bg3_match+=1; }
            if op3 && rgb3==o && !op2 { bg3_match_if_top+=1; }
        }
    }
    println!("\nresidual {}: bg3_op={} bg2_op={} bg3_gold={} bg3_color_match={} bg3_match_and_bg2_trans={}",
        res, bg3_op_at_res, bg2_op_at_res, bg3_gold_at_res, bg3_match, bg3_match_if_top);
}
