fn main() {
    for rom in ["trogdor","meteorain","anguna","xniq","another-world"] {
        let data = std::fs::read(format!("dev-roms/{rom}.gba")).unwrap();
        let mut h = gba_emu::create_gba();
        gba_emu::gba_load_rom(&mut h, &data);
        let mut last = 0xFFFFu16;
        for f in 0..60u32 {
            gba_emu::gba_run_frame(&mut h);
            let w = gba_emu::gba_waitcnt(&h);
            if w != last {
                println!("{rom} f{} WAITCNT {:04X} -> {:04X}", f, last, w);
                last = w;
            }
        }
        println!("{rom} final WAITCNT={:04X}", last);
    }
}
