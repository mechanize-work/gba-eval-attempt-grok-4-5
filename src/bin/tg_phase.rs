fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);

    for f in 0..790u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }

    let mut prev_d1 = h.0.bus.dma_src[1];
    let mut prev_d2 = h.0.bus.dma_src[2];
    let mut prev_ime = h.0.bus.ime;
    let mut prev_ie = h.0.bus.ie;
    let mut prev_if = h.0.bus.if_;

    println!("f vc IME IE IF d1src d2src d1ctrl d2ctrl notes");
    for f in 790..=840u32 {
        gba_emu::gba_run_frame(&mut h);
        let b = &h.0.bus;
        let d1 = b.dma_src[1];
        let d2 = b.dma_src[2];
        let vc = b.ppu.vcount;
        let ime = b.ime;
        let ie = b.ie;
        let if_ = b.if_;
        let c1 = b.dma_ctrl[1];
        let c2 = b.dma_ctrl[2];
        let mut notes = String::new();
        if d1 != prev_d1 {
            notes.push_str(&format!(" D1:{:08X}->{:08X}", prev_d1, d1));
        }
        if d2 != prev_d2 {
            notes.push_str(&format!(" D2:{:08X}->{:08X}", prev_d2, d2));
        }
        if ime != prev_ime {
            notes.push_str(&format!(" IME:{}->{}", prev_ime as u8, ime as u8));
        }
        if ie != prev_ie {
            notes.push_str(&format!(" IE:{:04X}->{:04X}", prev_ie, ie));
        }
        if (if_ ^ prev_if) != 0 {
            notes.push_str(&format!(" IF:{:04X}->{:04X}", prev_if, if_));
        }

        let a = gba_emu::gba_take_audio(&mut h);
        let mut mx = 0i32;
        let mut energy = 0f64;
        for &s in &a {
            let v = s as i32;
            mx = mx.max(v.abs());
            energy += (v as f64) * (v as f64);
        }
        let rms = (energy / a.len().max(1) as f64).sqrt();

        if !notes.is_empty() || f >= 800 {
            println!(
                "f{} vc={} IME={} IE={:04X} IF={:04X} d1={:08X} d2={:08X} c1={:04X} c2={:04X} max={} rms={:.0}{}",
                f, vc, ime as u8, ie, if_, d1, d2, c1, c2, mx, rms, notes
            );
        }
        prev_d1 = d1;
        prev_d2 = d2;
        prev_ime = ime;
        prev_ie = ie;
        prev_if = if_;
    }
}
