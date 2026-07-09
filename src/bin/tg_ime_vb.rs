fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    // We can't easily sample mid-frame; count IME-off at end of frame as proxy
    // and also use a custom approach: patch is in run_frame at line 160.
    // Just run and print when post-frame IME is 0 or when IE is weird.
    let mut off_frames = 0u32;
    for f in 0..1000u32 {
        let ime_pre = h.0.bus.ime;
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if !h.0.bus.ime || !ime_pre {
            let fifo = (1..=2).any(|ch| {
                let c = h.0.bus.dma_ctrl[ch];
                c & 0x8000 != 0 && ((c >> 12) & 3) == 3
            });
            println!("f{} ime_pre={} ime_post={} fifo={} ie={:04X}", f, ime_pre as u8, h.0.bus.ime as u8, fifo, h.0.bus.ie);
            off_frames += 1;
        }
    }
    println!("total interest frames {}", off_frames);
}
