use std::env; use std::fs;
fn main() {
    let rom = fs::read(env::args().nth(1).unwrap()).unwrap();
    let frames: u32 = env::args().nth(2).unwrap_or("30".into()).parse().unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..frames {
        gba_emu::gba_set_keys(&mut h, 0);
        gba_emu::gba_run_frame(&mut h);
        if f % 5 == 0 || f + 1 == frames {
            let n = gba_emu::gba_audio_pairs(&h);
            println!("f{f}: {} pairs={} ", gba_emu::gba_debug_sound(&h), n);
        }
    }
}
