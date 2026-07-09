fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut prev = String::new();
    for f in 0..200u32 {
        gba_emu::gba_run_frame(&mut h);
        let aud = gba_emu::gba_take_audio(&mut h);
        // peak
        let peak = aud.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
        let s = gba_emu::gba_debug_sound(&h);
        if s != prev || peak > 0 && f < 160 {
            if s != prev || f % 1 == 0 && peak > 0 {
                println!("f{f:3} peak={peak:5} {s}");
            }
            prev = s;
        } else if f % 30 == 0 {
            println!("f{f:3} peak={peak:5} {s}");
        }
    }
}
