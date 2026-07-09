/// Sprite residual at f822: is it a 1px shift?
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
fn peq_shift(fb:&[u32], ora:&[(u8,u8,u8)], dx:i32, dy:i32) -> f64 {
    // Compare ora[x,y] to emu[x-dx, y-dy] inside bbox, and full screen with shift only in residual region is hard.
    // Full-screen: for each ora pixel, sample emu at shifted coord
    let mut eq=0;
    for y in 0..160i32 {
        for x in 0..240i32 {
            let sx=(x-dx).clamp(0,239) as usize;
            let sy=(y-dy).clamp(0,159) as usize;
            if rgb(fb[sy*240+sx])==ora[(y*240+x) as usize] { eq+=1; }
        }
    }
    eq as f64/(240.0*160.0)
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
    let mut best=0.0; let mut bp=(0,0);
    for dy in -3..=3 {
        for dx in -3..=3 {
            let p = peq_shift(&fb, &ora, dx, dy);
            if p > best { best=p; bp=(dx,dy); }
            if p > 0.993 {
                println!("shift ({dx},{dy}) peq={p:.6}");
            }
        }
    }
    println!("best fullframe shift {:?} peq={best:.6}", bp);

    // Dump OAM sprites that cover bbox
    let oam = &h.0.bus.oam;
    println!("\nOAM sprites:");
    for i in 0..128 {
        let a0 = u16::from_le_bytes([oam[i*8], oam[i*8+1]]);
        let a1 = u16::from_le_bytes([oam[i*8+2], oam[i*8+3]]);
        let a2 = u16::from_le_bytes([oam[i*8+4], oam[i*8+5]]);
        let y = (a0 & 0xFF) as i32;
        let x = (a1 & 0x1FF) as i32;
        let shape = (a0 >> 14) & 3;
        let size = (a1 >> 14) & 3;
        let mode = (a0 >> 8) & 3; // 0=normal, 1=semi, 2=objwin, 3=forbidden
        let affine = a0 & 0x100 != 0;
        let double = a0 & 0x200 != 0;
        let mosaic = a0 & 0x1000 != 0;
        let colors = a0 & 0x2000 != 0;
        let tid = a2 & 0x3FF;
        let prio = (a2 >> 10) & 3;
        let pal = (a2 >> 12) & 0xF;
        if y >= 160 && !affine { continue; } // hidden roughly
        // sizes
        let (w,h) = match (shape, size) {
            (0,0)=>(8,8),(0,1)=>(16,16),(0,2)=>(32,32),(0,3)=>(64,64),
            (1,0)=>(16,8),(1,1)=>(32,8),(1,2)=>(32,16),(1,3)=>(64,32),
            (2,0)=>(8,16),(2,1)=>(8,32),(2,2)=>(16,32),(2,3)=>(32,64),
            _=>(0,0),
        };
        let xx = if x >= 240 { x - 512 } else { x };
        // near bbox
        if xx < 150 && xx+w > 120 && y < 50 && y+h > 15 {
            println!("  spr{i}: y={y} x={xx} {}x{} mode={mode} aff={affine} dbl={double} mos={mosaic} c256={colors} tid={tid} prio={prio} pal={pal} a0={a0:04X} a1={a1:04X} a2={a2:04X}",
                w,h);
        }
    }
    // Check: is residual exactly a shifted sprite - compare emu region to ora shifted
    // For dy=+1: does ora[x,y] == emu[x,y-1] in bbox?
    for (dx,dy) in [(0,1),(0,-1),(1,0),(-1,0),(1,1),(-1,1),(0,0)] {
        let mut match_res=0; let mut tot=0; let mut mismatch=0;
        for y in 15..50i32 {
            for x in 120..150i32 {
                let e = rgb(fb[(y*240+x) as usize]);
                let o = ora[(y*240+x) as usize];
                if e != o {
                    tot+=1;
                    let sx=(x-dx).clamp(0,239); let sy=(y-dy).clamp(0,159);
                    if rgb(fb[(sy*240+sx) as usize]) == o { match_res+=1; }
                    else { mismatch+=1; }
                }
            }
        }
        println!("in bbox residual equals emu shifted by ({dx},{dy}): {match_res}/{tot}");
    }

    // Blend: BLDALPHA EVA=9 EVB=5. Semi OBJ.
    // Try re-render with different blend coeffs
    let vram=h.0.bus.vram.clone();
    let pal=h.0.bus.palette.clone();
    let oamc=h.0.bus.oam.clone();
    let base_a = h.0.bus.ppu.bldalpha;
    for (eva,evb) in [(9u16,5),(8,8),(10,6),(16,0),(0,16),(9,6),(9,4),(5,9)] {
        h.0.bus.ppu.bldalpha = eva | (evb<<8);
        for line in 0..160u16 {
            h.0.bus.ppu.render_scanline(line, &vram, &pal, &oamc);
        }
        let mut eq=0;
        let fb2=gba_emu::gba_framebuffer(&h);
        for i in 0..240*160 { if rgb(fb2[i])==ora[i] {eq+=1;} }
        let p=eq as f64/(240.0*160.0);
        if p > 0.993 { println!("EVA={eva} EVB={evb} peq={p:.6}"); }
    }
    h.0.bus.ppu.bldalpha = base_a;

    // Disable OBJ
    h.0.bus.ppu.dispcnt &= !0x1000;
    for line in 0..160u16 {
        h.0.bus.ppu.render_scanline(line, &vram, &pal, &oamc);
    }
    let mut eq=0;
    let fb2=gba_emu::gba_framebuffer(&h);
    for i in 0..240*160 { if rgb(fb2[i])==ora[i] {eq+=1;} }
    println!("no OBJ peq={:.6}", eq as f64/(240.0*160.0));
}
