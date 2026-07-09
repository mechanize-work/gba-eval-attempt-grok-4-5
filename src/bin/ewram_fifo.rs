fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..815u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 808 && f <= 814 {
            // dump 32 bytes at each DMA source
            let b = &h; // need access
            println!("f{} {}", f, gba_emu::gba_debug_sound(&h));
            // use mem fingerprint style - add dump via format from bus
            let s = gba_emu::gba_dump_ewram_at(&h, 0x02007D8C, 32);
            let t = gba_emu::gba_dump_ewram_at(&h, 0x02007F9C, 32);
            println!("  bufA@7D8C {}", s);
            println!("  bufB@7F9C {}", t);
        }
    }
}
