fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..85u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let mut nz = 0u32;
        let mut samples = Vec::new();
        for i in 0..512 {
            let p = u16::from_le_bytes([h.0.bus.palette[i*2], h.0.bus.palette[i*2+1]]);
            if p != 0 {
                nz += 1;
                if samples.len() < 12 { samples.push((i,p)); }
            }
        }
        if nz > 0 || matches!(f, 11|12|13|14|15|20|50|79|80) {
            println!("f{} pal_nz_count={} samples={:?} dispcnt={:04X} pending={}",
                f, nz, samples, h.0.bus.ppu.dispcnt, h.0.bus.pal_pending.len());
        }
    }
}
