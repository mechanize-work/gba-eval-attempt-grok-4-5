fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..=820u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 800 && f <= 815 {
            let b = &h.0.bus;
            println!(
                "f{} sad1={:08X} src1={:08X} sad2={:08X} src2={:08X} c1={:04X} c2={:04X}",
                f, b.dma_sad[1], b.dma_src[1], b.dma_sad[2], b.dma_src[2],
                b.dma_ctrl[1], b.dma_ctrl[2]
            );
        }
    }
}
