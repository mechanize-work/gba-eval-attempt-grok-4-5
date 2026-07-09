fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..812u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 808 && f <= 811 {
            println!("f{} {}", f, gba_emu::gba_debug_sound(&h));
            // dump several buffer regions
            for &addr in &[0x02007D8C_u32, 0x02007E9C, 0x02007F9C, 0x020080AC, 0x020081AC] {
                let s = gba_emu::gba_dump_ewram_at(&h, addr, 16);
                // show as i8
                let bytes: Vec<i8> = s.split_whitespace().map(|x| u8::from_str_radix(x,16).unwrap() as i8).collect();
                println!("  {:08X}: {:?}", addr, bytes);
            }
        }
    }
}
