fn peq(a: &[u32], b: &[u8]) -> f64 {
    let n=a.len().min(b.len()/4); if n==0 {return -1.0;}
    let mut eq=0usize;
    for i in 0..n {
        let r=b[i*4] as u32|((b[i*4+1] as u32)<<8)|((b[i*4+2] as u32)<<16)|((b[i*4+3] as u32)<<24);
        if a[i]==r {eq+=1;}
    }
    eq as f64/n as f64
}
fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    // parse ang_post.rep
    let rep = std::fs::read_to_string(".framedumps/ang_post.rep").unwrap();
    let mut events=Vec::new();
    for line in rep.lines() {
        let mut sp=line.split_whitespace();
        if let (Some(f),Some(k))=(sp.next(),sp.next()) {
            let f:u32=f.parse().unwrap();
            let k=u16::from_str_radix(k.trim_start_matches("0x"),16).unwrap();
            events.push((f,k));
        }
    }
    let mut ei=0usize;
    for f in 0..=900u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if matches!(f, 760|780|800|820|840|850|900) {
            let p = format!(".framedumps/ang_post_o/frame_{:05}.rgba", f);
            if let Ok(r)=std::fs::read(&p) {
                println!("f{} peq={:.6}", f, peq(gba_emu::gba_framebuffer(&h), &r));
            } else {
                println!("f{} (no oracle)", f);
            }
        }
    }
}
