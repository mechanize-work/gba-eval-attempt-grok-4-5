fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let targets = [100u32, 200, 250, 256, 260, 270, 280, 290, 299];
    let mut ti = 0;
    for f in 0..300u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if ti < targets.len() && f == targets[ti] {
            let fb = gba_emu::gba_framebuffer(&h);
            // write raw u32 LE
            let mut bytes = Vec::with_capacity(fb.len()*4);
            for &px in fb {
                bytes.extend_from_slice(&px.to_le_bytes());
            }
            std::fs::write(format!("/task/.framedumps/tg_v/emu_{:04}.rgba", f), &bytes).unwrap();
            let mut sum = 0u64;
            for &px in fb {
                sum += (px & 0xFF) as u64 + ((px>>8)&0xFF) as u64 + ((px>>16)&0xFF) as u64;
            }
            println!("emu f{} mean={}", f, sum as f64 / (240.0*160.0*3.0));
            ti += 1;
        }
    }
}
