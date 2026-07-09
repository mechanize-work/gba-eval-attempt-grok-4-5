fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let want = [100u32,400,800,808,815,820,830,840];
    let mut i=0;
    for f in 0..=840u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if i < want.len() && f == want[i] {
            let fb = gba_emu::gba_framebuffer(&h);
            let mut bytes=Vec::with_capacity(fb.len()*4);
            for &p in fb { bytes.extend_from_slice(&p.to_le_bytes()); }
            std::fs::write(format!(".framedumps/tg_emu2/frame_{:05}.rgba", f), &bytes).unwrap();
            i+=1;
        }
    }
}
