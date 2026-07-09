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
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
        (760,0x001),(761,0x000),
    ];
    let mut ei=0usize;
    let check = [688u32,690,691,700,735,750,760,780,800,850,900];
    let mut total_audio = 0usize;
    for f in 0..=900u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let audio = gba_emu::gba_take_audio(&mut h);
        total_audio += audio.len()/2;
        if check.contains(&f) {
            // try post oracle first, then rechk2
            let paths = [
                format!(".framedumps/ang_post_o/frame_{:05}.rgba", f),
                format!(".framedumps/ang_rechk2/frame_{:05}.rgba", f),
            ];
            let mut got=false;
            for p in &paths {
                if let Ok(r) = std::fs::read(p) {
                    println!("f{} peq={:.6} audio_pairs_so_far={}", f, peq(gba_emu::gba_framebuffer(&h), &r), total_audio);
                    got=true; break;
                }
            }
            if !got {
                println!("f{} (no ref) audio_pairs_so_far={}", f, total_audio);
            }
        }
    }
    println!("total audio pairs through f900: {}", total_audio);
    // expected ~32768 * 900 / 60 ≈ 491520 if 60fps... GBA is ~59.727 fps
    // 280896 cyc/frame, sample rate ~32768 Hz, cyc/sample ~512 → ~549 pairs/frame
    println!("avg pairs/frame: {:.1}", total_audio as f64 / 901.0);
}
