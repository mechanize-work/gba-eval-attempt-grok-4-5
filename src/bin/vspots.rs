fn main() {
    let rom = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let frames: u32 = std::env::args().nth(2).unwrap().parse().unwrap();
    let out = std::env::args().nth(3).unwrap();
    let _ = std::fs::create_dir_all(&out);
    let spots: Vec<u32> = std::env::args().nth(4).unwrap().split(',').map(|s| s.parse().unwrap()).collect();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut si=0;
    for f in 0..frames {
        gba_emu::gba_run_frame(&mut h);
        let _=gba_emu::gba_take_audio(&mut h);
        if si < spots.len() && f == spots[si] {
            let fb=gba_emu::gba_framebuffer(&h);
            let mut b=Vec::new();
            for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
            std::fs::write(format!("{}/frame_{:05}.rgba", out, f), &b).unwrap();
            si+=1;
        }
    }
}
