fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events = [(60u32, 0x008u32), (64, 0)];
    let mut ei = 0;
    for f in 0..400u32 {
        if ei < events.len() && f == events[ei].0 {
            gba_emu::gba_set_keys(&mut h, events[ei].1);
            ei += 1;
        }
        let ime0 = h.0.bus.ime;
        let ie0 = h.0.bus.ie;
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if !h.0.bus.ime || !ime0 || (h.0.bus.ie & !1) != 0 {
            let fifo = (1..=2).any(|ch| {
                let c = h.0.bus.dma_ctrl[ch];
                c & 0x8000 != 0 && ((c >> 12) & 3) == 3
            });
            if !h.0.bus.ime || (h.0.bus.ie & !1) != 0 {
                println!("f{} ime {}->{} ie {:04X}->{:04X} fifo={}",
                    f, ime0 as u8, h.0.bus.ime as u8, ie0, h.0.bus.ie, fifo);
            }
        }
    }
}
