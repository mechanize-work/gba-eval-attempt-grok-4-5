fn main() {
    for rom in ["dev-roms/meteorain.gba", "dev-roms/anguna.gba", "dev-roms/trogdor.gba"] {
        let data = std::fs::read(rom).unwrap();
        let mut h = gba_emu::create_gba();
        gba_emu::gba_load_rom(&mut h, &data);
        let mut prev = gba_emu::gba_cycles(&h);
        println!("=== {} ===", rom);
        for f in 0..30u32 {
            gba_emu::gba_run_frame(&mut h);
            let c = gba_emu::gba_cycles(&h);
            let d = c - prev;
            prev = c;
            if f < 15 || f % 5 == 0 {
                println!("f{} dCyc={} (target 280896, err={})", f, d, d as i64 - 280896);
            }
        }
    }
}
