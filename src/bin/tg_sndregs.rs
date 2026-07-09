fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut prev = (0u16,0u16,0u16,0u16);
    for f in 0..50u32 {
        gba_emu::gba_run_frame(&mut h);
        let aud = gba_emu::gba_take_audio(&mut h);
        let b = &h.0.bus;
        let a = &b.apu;
        let cur = (a.snd_h(), a.snd_x(), b.tm_reload[0], b.tm_ctrl[0]);
        let nz = aud.iter().filter(|&&s| s != 0).count();
        if cur != prev || f < 5 || nz > 10 {
            println!("f{} H={:04X} X={:04X} bias={:04X} tm0={:04X}/{:04X} fA={} nz={}",
                f, a.snd_h(), a.snd_x(), a.snd_bias(), b.tm_reload[0], b.tm_ctrl[0], a.fifo_a_len(), nz);
            prev = cur;
        }
    }
}
