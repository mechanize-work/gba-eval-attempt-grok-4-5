fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let spots = [150u32,200,250,300,350,399];
    let mut si=0;
    for f in 0..400u32 {
        if f == 120 { gba_emu::gba_set_keys(&mut h, 0x008); }
        if f == 124 { gba_emu::gba_set_keys(&mut h, 0x000); }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if si < spots.len() && f == spots[si] {
            let fb = gba_emu::gba_framebuffer(&h);
            let mut b=Vec::with_capacity(fb.len()*4);
            for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
            std::fs::write(format!("/task/.framedumps/ang_play/emu_{:04}.rgba", f), &b).unwrap();
            si+=1;
        }
    }
}
