fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    // instrument by checking palette memory each line - use run_frame and snapshot
    for f in 0..25u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        // scan first 16 palette entries
        let mut nonzero = Vec::new();
        for i in 0..16 {
            let p = u16::from_le_bytes([h.0.bus.palette[i*2], h.0.bus.palette[i*2+1]]);
            if p != 0 { nonzero.push((i,p)); }
        }
        let pending = h.0.bus.pal_pending.len();
        println!("f{} pending={} clear={} pal_nz={:?}", f, pending, h.0.bus.pal_clear_pending as u8, nonzero);
    }
}
