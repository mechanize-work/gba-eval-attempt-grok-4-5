fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let dir = ".framedumps/ang_deep_e";
    let _ = std::fs::create_dir_all(dir);
    let dumps = [200u32,250,300,350,400,450,500,550,600];
    let mut di = 0;
    for f in 0..601u32 {
        if f == 150 { gba_emu::gba_set_keys(&mut h, 0x008); }
        if f == 170 { gba_emu::gba_set_keys(&mut h, 0x000); }
        if f == 250 { gba_emu::gba_set_keys(&mut h, 0x001); }
        if f == 270 { gba_emu::gba_set_keys(&mut h, 0x000); }
        if f == 350 { gba_emu::gba_set_keys(&mut h, 0x001); }
        if f == 370 { gba_emu::gba_set_keys(&mut h, 0x000); }
        if f == 450 { gba_emu::gba_set_keys(&mut h, 0x001); }
        if f == 470 { gba_emu::gba_set_keys(&mut h, 0x000); }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if di < dumps.len() && f == dumps[di] {
            let fb = gba_emu::gba_framebuffer(&h);
            let mut b = Vec::with_capacity(fb.len()*4);
            for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
            std::fs::write(format!("{}/frame_{:05}.rgba", dir, f), &b).unwrap();
            di += 1;
        }
    }
    println!("done");
}
