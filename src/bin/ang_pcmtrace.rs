fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut first_buf = false;
    let mut first_fifo = false;
    for f in 0..150u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let buf = gba_emu::gba_debug_pcm_buf(&h);
        let snd = gba_emu::gba_debug_sound(&h);
        if buf.contains("nz=") && !first_buf {
            // parse nz
            if buf.contains("nz=0") && buf.matches("nz=0").count() >= 2 {
                // both zero
            } else if !buf.contains("nz=0 head") || buf.contains("nz=1") || buf.contains("nz=2")
                || buf.chars().filter(|c| c.is_numeric()).count() > 10
            {
                // crude: print when any nz reported non-zero
            }
        }
        // Always print when head has non-zero
        if (buf.contains("head=[") && !buf.contains("head=[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]"))
            || f >= 128 && f <= 136
        {
            if !first_buf || f >= 128 {
                println!("f{f} {buf}");
                if !buf.contains("head=[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]") {
                    first_buf = true;
                }
            }
        }
        if snd.contains("As=") {
            let asamp: i32 = snd
                .split("As=")
                .nth(1)
                .unwrap()
                .split_whitespace()
                .next()
                .unwrap()
                .parse()
                .unwrap_or(0);
            if asamp != 0 && !first_fifo {
                println!("FIRST_FIFO f{f} As={asamp} {snd}");
                first_fifo = true;
            }
        }
    }
}
