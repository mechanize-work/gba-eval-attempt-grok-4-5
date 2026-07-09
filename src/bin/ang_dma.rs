fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..160u32 {
        if f == 150 { gba_emu::gba_set_keys(&mut h, 0x008); }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f < 5 || f % 25 == 0 || (f >= 148 && f <= 155) || f == 125 || f == 126 {
            let b = &h.0.bus;
            println!(
                "f{} d1src={:08X} sad1={:08X} d1ctrl={:04X} fifoA={} ALPHA={:04X} c2={:08X}",
                f, b.dma_src[1], b.dma_sad[1], b.dma_ctrl[1],
                b.apu.fifo_a_len(), b.ppu.bldalpha,
                u32::from_le_bytes(b.iwram[0x7E6C..0x7E70].try_into().unwrap())
            );
        }
    }
}
