fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut total_pairs = 0u64;
    let mut saw = false;
    for f in 0..200u32 {
        gba_emu::gba_run_frame(&mut h);
        let aud = gba_emu::gba_take_audio(&mut h);
        let pairs = aud.len()/2;
        if !saw {
            for (i, ch) in aud.chunks(2).enumerate() {
                if ch[0] != 0 || ch[1] != 0 {
                    println!("first nz at pair {} frame {} offset {} val={},{}", total_pairs+i as u64, f, i, ch[0], ch[1]);
                    println!("sound {}", gba_emu::gba_debug_sound(&h));
                    saw = true;
                    break;
                }
            }
        }
        total_pairs += pairs as u64;
        if f % 20 == 0 {
            let bias = gba_emu::gba_debug_sound(&h);
            println!("f{f} pairs_so_far={total_pairs} {bias}");
        }
    }
}
