fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..=55u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 45 {
            let b = &h.0.bus;
            let dispcnt = b.ppu.dispcnt;
            let pal0 = u16::from_le_bytes([b.palette[0], b.palette[1]]);
            println!(
                "f{} dispcnt={:04X} blank={} bgmode={} pal0={:04X} {}",
                f, dispcnt, (dispcnt>>7)&1, dispcnt&7, pal0,
                gba_emu::gba_debug_ppu(&h)
            );
        }
    }
}
