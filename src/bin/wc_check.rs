fn main() {
    for romn in ["meteorain","anguna","trogdor","xniq","another-world"] {
        let rom = std::fs::read(format!("dev-roms/{romn}.gba")).unwrap();
        let mut h = gba_emu::create_gba();
        gba_emu::gba_load_rom(&mut h, &rom);
        let mut last = 0u16;
        for f in 0..250u32 {
            gba_emu::gba_run_frame(&mut h);
            let w = h.0.bus.waitcnt;
            if w != last {
                println!("{romn} f{f}: WAITCNT {:04X}->{:04X}", last, w);
                last = w;
            }
        }
    }
}
