/// Extended anguna peq via oracle session with batched run-frame.
fn rgb(p: u32) -> (u8, u8, u8) {
    ((p & 0xFF) as u8, ((p >> 8) & 0xFF) as u8, ((p >> 16) as u8))
}
fn ora_fb(id: &str) -> Vec<(u8, u8, u8)> {
    let out = std::process::Command::new("oracle")
        .args(["session", "framebuffer", id])
        .output()
        .expect("fb");
    let rgba = out.stdout;
    assert!(rgba.len() >= 240 * 160 * 4, "short fb {}", rgba.len());
    (0..240 * 160)
        .map(|i| (rgba[i * 4], rgba[i * 4 + 1], rgba[i * 4 + 2]))
        .collect()
}
fn set_keys(id: &str, k: u16) {
    let _ = std::process::Command::new("oracle")
        .args(["session", "set-keys", id, &format!("{k:x}")])
        .status();
}
fn run_frames(id: &str, n: u32) {
    if n == 0 {
        return;
    }
    let _ = std::process::Command::new("oracle")
        .args(["session", "run-frame", id, &n.to_string()])
        .status();
}
fn peq(emu: &[u32], ora: &[(u8, u8, u8)]) -> (f64, usize, (usize, usize, usize, usize)) {
    let mut eq = 0;
    let mut minx = 240;
    let mut maxx = 0;
    let mut miny = 160;
    let mut maxy = 0;
    for y in 0..160 {
        for x in 0..240 {
            let i = y * 240 + x;
            if rgb(emu[i]) == ora[i] {
                eq += 1;
            } else {
                minx = minx.min(x);
                maxx = maxx.max(x);
                miny = miny.min(y);
                maxy = maxy.max(y);
            }
        }
    }
    (
        eq as f64 / (240.0 * 160.0),
        240 * 160 - eq,
        (minx, miny, maxx, maxy),
    )
}
fn main() {
    // Sorted event list
    let events: Vec<(u32, u16)> = vec![
        (150, 0x008),
        (170, 0x000),
        (250, 0x001),
        (270, 0x000),
        (350, 0x001),
        (370, 0x000),
        (450, 0x001),
        (470, 0x000),
        (550, 0x001),
        (570, 0x000),
        (650, 0x001),
        (670, 0x000),
        (760, 0x001),
        (780, 0x000),
        (820, 0x001),
        (840, 0x000),
        (900, 0x010),
        (930, 0x000),
        (960, 0x001),
        (980, 0x000),
        (1020, 0x020),
        (1040, 0x000),
        (1080, 0x001),
        (1100, 0x000),
        (1140, 0x010),
        (1160, 0x000),
        (1200, 0x001),
        (1220, 0x000),
        (1260, 0x040),
        (1280, 0x000),
        (1320, 0x001),
        (1340, 0x000),
    ];
    let checkpoints: Vec<u32> = {
        let mut v = vec![];
        // dense through mosaic + known area
        for f in (0..750).step_by(25) {
            v.push(f);
        }
        for f in 680..=740 {
            v.push(f);
        }
        // then every 10 + around inputs
        for f in (750..1400).step_by(10) {
            v.push(f);
        }
        for &(f, _) in &events {
            if f >= 750 {
                for d in 0..5u32 {
                    v.push(f + d);
                }
            }
        }
        v.push(1399);
        v.sort_unstable();
        v.dedup();
        v
    };

    let out = std::process::Command::new("oracle")
        .args(["session", "start", "dev-roms/anguna.gba"])
        .output()
        .expect("start");
    let s = String::from_utf8_lossy(&out.stdout);
    let id = s
        .split("\"id\"")
        .nth(1)
        .and_then(|x| x.split('"').nth(1))
        .expect("id")
        .to_string();
    println!("session {id}; checkpoints={}", checkpoints.len());

    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);

    let mut ei = 0usize;
    let mut ora_frame = 0u32;
    let mut emu_frame = 0u32;
    let mut bad = vec![];

    for &target in &checkpoints {
        // Advance both to target (inclusive: after run_frame for that index)
        // We need frame `target` completed.
        while emu_frame <= target {
            // apply keys at start of frame emu_frame
            while ei < events.len() && events[ei].0 == emu_frame {
                let k = events[ei].1;
                gba_emu::gba_set_keys(&mut h, k as u32);
                // oracle keys applied when ora_frame reaches same
                ei += 1;
            }
            gba_emu::gba_run_frame(&mut h);
            let _ = gba_emu::gba_take_audio(&mut h);
            emu_frame += 1;
        }
        // oracle: apply all events with frame < ora advance, run in batches
        // Re-sync oracle from 0 is expensive; advance from ora_frame
        // Re-apply: we need keys set at event frames as we pass them
        // Simpler: restart oracle each checkpoint - TOO expensive.
        // Advance: for f from ora_frame to target inclusive
        while ora_frame <= target {
            // set keys if any event at ora_frame
            for &(ef, k) in &events {
                if ef == ora_frame {
                    set_keys(&id, k);
                }
            }
            run_frames(&id, 1);
            ora_frame += 1;
        }

        let ora = ora_fb(&id);
        let emu = gba_emu::gba_framebuffer(&h);
        let (p, res, bbox) = peq(emu, &ora);
        if res > 0 {
            println!(
                "f{target} peq={p:.6} res={res} bbox=({},{})-({},{}) MOS={:04X} DC={:04X}",
                bbox.0,
                bbox.1,
                bbox.2,
                bbox.3,
                h.0.bus.ppu.mosaic,
                h.0.bus.ppu.dispcnt
            );
            bad.push((target, p, res));
        } else if target % 100 == 0 || target >= 1380 {
            println!("f{target} peq=1.0");
        }
    }
    println!("\nbad checkpoints: {}", bad.len());
    for b in &bad {
        println!("  f{} peq={:.6} res={}", b.0, b.1, b.2);
    }
    let _ = std::process::Command::new("oracle")
        .args(["session", "end", &id])
        .status();
}
