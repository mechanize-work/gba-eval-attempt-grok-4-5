fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let dir = ".framedumps/ang_1k_e";
    let _ = std::fs::create_dir_all(dir);
    let mut events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
        (700,0x010),(720,0x000),(750,0x001),(770,0x000),(800,0x020),(820,0x000),
        (850,0x040),(900,0x000),(920,0x001),(940,0x000),
    ];
    let dumps = [200u32,300,400,500,600,700,800,900,999];
    let mut ei=0usize; let mut di=0usize;
    for f in 0..1000u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if di < dumps.len() && f == dumps[di] {
            let fb = gba_emu::gba_framebuffer(&h);
            let mut b=Vec::with_capacity(fb.len()*4);
            for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
            std::fs::write(format!("{}/frame_{:05}.rgba", dir, f), &b).unwrap();
            di+=1;
        }
    }
    println!("done");
}
