fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..280u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if matches!(f, 50 | 100 | 150 | 200 | 215 | 220 | 230 | 250 | 260 | 270) {
            let b = &h.0.bus;
            let dump = |addr: u32| -> String {
                let a = (addr & 0x00FF_FFFF) as usize;
                if a + 16 <= b.ewram.len() {
                    format!("{:02x?}", &b.ewram[a..a + 16])
                } else {
                    "?".into()
                }
            };
            println!(
                "f{} DM1={:08X} DM2={:08X} fifoA={} fifoB={} H={:04X}",
                f,
                b.dma_src[1],
                b.dma_src[2],
                b.apu.fifo_a_len(),
                b.apu.fifo_b_len(),
                b.apu.snd_h(),
            );
            println!("  src1 {}", dump(b.dma_src[1]));
            println!("  src2 {}", dump(b.dma_src[2]));
        }
    }
}
