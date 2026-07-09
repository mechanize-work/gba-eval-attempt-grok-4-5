/// Locate TG audio cliff; test lag correlation; dump FIFO/timer state.
fn load_wav_i16(path: &str) -> Vec<i16> {
    let d = std::fs::read(path).unwrap();
    let mut i = 12;
    while i + 8 < d.len() {
        let id = &d[i..i + 4];
        let sz = u32::from_le_bytes(d[i + 4..i + 8].try_into().unwrap()) as usize;
        if id == b"data" {
            let raw = &d[i + 8..i + 8 + sz];
            return raw
                .chunks_exact(2)
                .map(|c| i16::from_le_bytes([c[0], c[1]]))
                .collect();
        }
        i += 8 + sz + (sz % 2);
    }
    d.chunks_exact(2)
        .map(|c| i16::from_le_bytes([c[0], c[1]]))
        .collect()
}
fn corr(a: &[i16], b: &[i16]) -> f64 {
    let n = a.len().min(b.len());
    if n == 0 {
        return 0.0;
    }
    let mut dot = 0.0;
    let mut na = 0.0;
    let mut nb = 0.0;
    for i in 0..n {
        let x = a[i] as f64;
        let y = b[i] as f64;
        dot += x * y;
        na += x * x;
        nb += y * y;
    }
    if na == 0.0 || nb == 0.0 {
        return 0.0;
    }
    dot / (na.sqrt() * nb.sqrt())
}
fn rms(a: &[i16]) -> f64 {
    if a.is_empty() {
        return 0.0;
    }
    let s: f64 = a.iter().map(|&x| (x as f64) * (x as f64)).sum();
    (s / a.len() as f64).sqrt()
}
fn main() {
    // Fresh emu
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut emu = Vec::new();
    let mut frame_info = vec![];
    for f in 0..1000u32 {
        gba_emu::gba_run_frame(&mut h);
        let a = gba_emu::gba_take_audio(&mut h);
        let mx = a.iter().map(|&s| (s as i32).abs()).max().unwrap_or(0);
        let b = &h.0.bus;
        if f % 50 == 0 || (f >= 250 && f <= 350) || (f >= 800 && f <= 850) {
            frame_info.push(format!(
                "f{f}: pairs={} max={mx} fa={}/{} fb={}/{} d1={:04X} d2={:04X} H={:04X} X={:04X} IME={} IE={:04X} t0={:04X}/{:04X} t1={:04X}/{:04X}",
                a.len() / 2,
                b.apu.fifo_a_len(),
                b.apu.fifo_a_samp(),
                b.apu.fifo_b_len(),
                b.apu.fifo_b_samp(),
                b.dma_ctrl[1],
                b.dma_ctrl[2],
                b.apu.snd_h(),
                b.apu.snd_x(),
                b.ime as u8,
                b.ie,
                b.tm_counter[0],
                b.tm_reload[0],
                b.tm_counter[1],
                b.tm_reload[1],
            ));
        }
        emu.extend_from_slice(&a);
    }
    for s in &frame_info {
        println!("{s}");
    }

    // Save emu wav-ish raw
    let mut bytes = Vec::with_capacity(emu.len() * 2);
    for &s in &emu {
        bytes.extend_from_slice(&s.to_le_bytes());
    }
    std::fs::write(".framedumps/tg1000_now.i16", &bytes).unwrap();

    // Load ref
    let ref_path = if std::path::Path::new(".framedumps/tg1000_ref.wav").exists() {
        ".framedumps/tg1000_ref.wav"
    } else {
        ".framedumps/tg1000_ref.i16"
    };
    let refe = load_wav_i16(ref_path);
    println!(
        "emu_len={} ref_len={} full_corr={:.4}",
        emu.len(),
        refe.len(),
        corr(&emu, &refe)
    );

    // Per-frame-ish blocks: 32768/60 ≈ 546 pairs/frame → 1092 samples/frame
    let spf = 1092; // samples per frame (approx stereo interleaved)
    let nframes = 1000.min(emu.len() / spf).min(refe.len() / spf);
    let mut first_bad = None;
    for f in 0..nframes {
        let e = &emu[f * spf..(f + 1) * spf];
        let r = &refe[f * spf..(f + 1) * spf];
        let c = corr(e, r);
        let re = rms(e);
        let rr = rms(r);
        if c < 0.9 || f % 50 == 0 {
            println!("frame_blk {f}: corr={c:.4} rms_e={re:.1} rms_r={rr:.1}");
        }
        if c < 0.5 && re > 100.0 && rr > 100.0 && first_bad.is_none() {
            first_bad = Some(f);
        }
    }
    println!("first loud desync frame_blk: {first_bad:?}");

    // Lag search around cliff
    if let Some(fb) = first_bad {
        let start = fb.saturating_sub(5) * spf;
        let len = 20 * spf;
        if start + len < emu.len() && start + len < refe.len() {
            let e = &emu[start..start + len];
            let r = &refe[start..start + len];
            let mut best = -1.0;
            let mut best_lag = 0;
            for lag in -2000i32..=2000 {
                let c = if lag >= 0 {
                    let l = lag as usize;
                    if l >= e.len() {
                        continue;
                    }
                    corr(&e[l..], &r[..r.len() - l])
                } else {
                    let l = (-lag) as usize;
                    if l >= r.len() {
                        continue;
                    }
                    corr(&e[..e.len() - l], &r[l..])
                };
                if c > best {
                    best = c;
                    best_lag = lag;
                }
            }
            println!("lag search around f{fb}: best_lag={best_lag} corr={best:.4}");
        }
    }

    // Global lag search on first 10s
    let n = (32768 * 10 * 2).min(emu.len()).min(refe.len());
    let mut best = -1.0;
    let mut best_lag = 0;
    for lag in -3000i32..=3000 {
        let c = if lag >= 0 {
            let l = lag as usize;
            corr(&emu[l..n], &refe[..n - l])
        } else {
            let l = (-lag) as usize;
            corr(&emu[..n - l], &refe[l..n])
        };
        if c > best {
            best = c;
            best_lag = lag;
        }
    }
    println!("global 10s best_lag={best_lag} corr={best:.4}");
}
