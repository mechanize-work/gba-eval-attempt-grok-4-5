fn main() {
    for name in ["meteorain", "another-world", "xniq", "trogdor", "anguna"] {
        let rom = std::fs::read(format!("dev-roms/{}.gba", name)).unwrap();
        let mut h = gba_emu::create_gba();
        gba_emu::gba_load_rom(&mut h, &rom);
        for f in 0..500u32 {
            gba_emu::gba_run_frame(&mut h);
            let a = gba_emu::gba_take_audio(&mut h);
            let mx = a.iter().map(|s| s.abs()).max().unwrap_or(0);
            if mx > 100 {
                println!("{} first loud f{} max={}", name, f, mx);
                break;
            }
            if f == 499 { println!("{} silent through 500", name); }
        }
    }
}
