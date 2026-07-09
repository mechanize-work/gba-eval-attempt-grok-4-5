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
    let vram=&h.0.bus.vram;
    let pal=&h.0.bus.palette;
    let p=&h.0.bus.ppu;
    
    // Manual decode for several points
    for &(sx, sy) in &[(15u32,45u32),(16,45),(30,45),(80,45),(0,0),(112,45)] {
        // BG3
        let cnt=p.bgcnt[3];
        let mos_on = cnt & 0x40 != 0;
        let mh=((p.mosaic&0xF)+1) as u32;
        let mv=(((p.mosaic>>4)&0xF)+1) as u32;
        let lx = if mos_on { sx/mh*mh } else { sx };
        let ly = if mos_on { sy/mv*mv } else { sy };
        let sb = ((cnt>>8)&0x1F) as u32 * 0x800;
        let map_x = lx % 256; let map_y = ly % 256;
        let tx=map_x/8; let ty=map_y/8; let fx=map_x%8; let fy=map_y%8;
        let eoff=(sb + (ty*32+tx)*2) as usize;
        let entry=vram[eoff] as u16|((vram[eoff+1] as u16)<<8);
        let tid=(entry&0x3FF) as u32;
        let palb=((entry>>12)&0xF) as u32;
        let mut fxx=fx; let mut fyy=fy;
        if entry&0x400!=0 { fxx=7-fx; }
        if entry&0x800!=0 { fyy=7-fy; }
        let toff=tid*32+fyy*4+fxx/2;
        let b=vram[toff as usize];
        let idx=if fxx&1!=0 {b>>4} else {b&0xf};
        let pidx=palb*16+idx as u32;
        let col=if idx==0 {0} else {
            let c=pal[pidx as usize*2] as u16|((pal[pidx as usize*2+1] as u16)<<8);
            c
        };
        // Also BG2
        let cnt2=p.bgcnt[2];
        let mos2=cnt2&0x40!=0;
        let lx2=if mos2{sx/mh*mh}else{sx};
        let ly2=if mos2{sy/mv*mv}else{sy};
        let sb2=((cnt2>>8)&0x1F) as u32*0x800;
        let mx2=lx2%256; let my2=ly2%256;
        let eoff2=(sb2+(my2/8*32+mx2/8)*2) as usize;
        let entry2=vram[eoff2] as u16|((vram[eoff2+1] as u16)<<8);
        let tid2=(entry2&0x3FF) as u32;
        let palb2=((entry2>>12)&0xF) as u32;
        let fx2=if entry2&0x400!=0 {7-mx2%8} else {mx2%8};
        let fy2=if entry2&0x800!=0 {7-my2%8} else {my2%8};
        let b2=vram[(tid2*32+fy2*4+fx2/2) as usize];
        let idx2=if fx2&1!=0{b2>>4}else{b2&0xf};
        let col2=if idx2==0{0}else{
            let pidx=palb2*16+idx2 as u32;
            pal[pidx as usize*2] as u16|((pal[pidx as usize*2+1] as u16)<<8)
        };
        println!("({},{}) mos_sample=({},{}) BG3 entry={:04X} tid={} fx={} fy={} idx={} col={:04X} | BG2 entry={:04X} tid={} idx={} col={:04X}",
            sx,sy,lx,ly, entry, tid, fxx, fyy, idx, col, entry2, tid2, idx2, col2);
    }
    
    // Check palette 15 and 31
    for i in [14usize,15,30,31,46,47] {
        let c=pal[i*2] as u16|((pal[i*2+1] as u16)<<8);
        let r=(c&0x1F)*255/31; let g=((c>>5)&0x1F)*255/31; let b=((c>>10)&0x1F)*255/31;
        println!("pal[{}]={:04X} -> {},{},{}", i,c,r,g,b);
    }
}
