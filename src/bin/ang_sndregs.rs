fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut prev = (0u16,0u16,0u16,0u16);
    for f in 0..150u32 {
        gba_emu::gba_run_frame(&mut h);
        let aud = gba_emu::gba_take_audio(&mut h);
        let b = &h.0.bus;
        let a = &b.apu;
        let sh = a.snd_h();
        let sx = a.snd_x();
        let bias = a.snd_bias();
        let tm0r = b.tm_reload[0];
        let tm0c = b.tm_ctrl[0];
        let nz = aud.iter().filter(|&&s| s != 0).count();
        let cur = (sh, sx, tm0r, tm0c);
        if cur != prev || f < 3 || nz > 10 {
            println!(
                "f{} H={:04X} X={:04X} bias={:04X} tm0={:04X}/{:04X} fA={} sA={} fB={} sB={} nz={}",
                f, sh, sx, bias, tm0r, tm0c, a.fifo_a_len(), a.fifo_a_samp() as i8,
                a.fifo_b_len(), a.fifo_b_samp() as i8, nz
            );
            prev = cur;
        }
    }
}
