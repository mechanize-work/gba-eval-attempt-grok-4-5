fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    // Instrument by reading IO timer registers each frame and also mid-frame
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..3u32 {
        // step through one frame in chunks via gba_step? 
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let st = gba_emu::gba_debug_state(&h, f);
        // TM0=counter/reload c ctrl
        println!("{st}");
    }
    // Check: period math with sub-cycle
    // If tm_sub carries wrong across frames...
    println!("period {}", 0x10000 - 0xFC64);
    println!("280896 % 924 = {}", 280896u32 % 924);
}
