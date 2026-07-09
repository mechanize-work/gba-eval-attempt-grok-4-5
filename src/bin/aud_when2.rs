fn main() {
    for name in ["meteorain", "another-world", "xniq"] {
        let rom = std::fs::read(format!("dev-roms/{}.gba", name)).unwrap();
        // idle 2000
        {
            let mut h = gba_emu::create_gba();
            gba_emu::gba_load_rom(&mut h, &rom);
            let mut first = None;
            for f in 0..2000u32 {
                gba_emu::gba_run_frame(&mut h);
                let a = gba_emu::gba_take_audio(&mut h);
                let mx = a.iter().map(|s| s.abs()).max().unwrap_or(0);
                if mx > 100 { first = Some((f, mx)); break; }
            }
            println!("{} idle: {:?}", name, first);
        }
        // Start@60
        {
            let mut h = gba_emu::create_gba();
            gba_emu::gba_load_rom(&mut h, &rom);
            let mut first = None;
            for f in 0..500u32 {
                if f == 60 { gba_emu::gba_set_keys(&mut h, 0x008); }
                if f == 80 { gba_emu::gba_set_keys(&mut h, 0x000); }
                if f == 120 { gba_emu::gba_set_keys(&mut h, 0x001); }
                if f == 140 { gba_emu::gba_set_keys(&mut h, 0x000); }
                gba_emu::gba_run_frame(&mut h);
                let a = gba_emu::gba_take_audio(&mut h);
                let mx = a.iter().map(|s| s.abs()).max().unwrap_or(0);
                if mx > 100 { first = Some((f, mx)); break; }
            }
            println!("{} start+a: {:?}", name, first);
        }
    }
}
