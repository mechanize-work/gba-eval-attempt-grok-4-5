fn dump(rom: &str, out: &str, frames: u32, spots: &[u32], keys: &[(u32, u32)]) {
    let data = std::fs::read(rom).unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &data);
    let _ = std::fs::create_dir_all(out);
    let mut ki = 0usize;
    let mut si = 0usize;
    for f in 0..frames {
        while ki < keys.len() && keys[ki].0 == f {
            gba_emu::gba_set_keys(&mut h, keys[ki].1);
            ki += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if si < spots.len() && f == spots[si] {
            let fb = gba_emu::gba_framebuffer(&h);
            let mut b = Vec::with_capacity(fb.len() * 4);
            for &p in fb {
                b.extend_from_slice(&p.to_le_bytes());
            }
            std::fs::write(format!("{}/frame_{:05}.rgba", out, f), &b).unwrap();
            si += 1;
        }
    }
    println!("done {rom} -> {out}");
}
fn main() {
    // anguna: Start@150, A@200, Right held 220-280, A@300
    dump(
        "dev-roms/anguna.gba",
        ".framedumps/ang_deep_e",
        500,
        &[150, 200, 250, 300, 350, 400, 450, 499],
        &[
            (150, 0x008),
            (170, 0x000),
            (200, 0x001),
            (220, 0x000),
            (240, 0x010), // Right
            (280, 0x000),
            (300, 0x001),
            (320, 0x000),
            (350, 0x020), // Left
            (380, 0x000),
        ],
    );
    // ME: Start@99, A@130, play to 400
    dump(
        "dev-roms/meteorain.gba",
        ".framedumps/me_deep_e",
        400,
        &[99, 150, 200, 250, 300, 350, 399],
        &[
            (99, 0x008),
            (120, 0x000),
            (130, 0x001),
            (150, 0x000),
            (180, 0x001),
            (200, 0x000),
            (250, 0x010),
            (280, 0x000),
        ],
    );
    // TG: A@60 into game, more inputs
    dump(
        "dev-roms/trogdor.gba",
        ".framedumps/tg_deep_e",
        400,
        &[60, 100, 150, 200, 250, 300, 350, 399],
        &[
            (60, 0x001),
            (80, 0x000),
            (120, 0x001),
            (140, 0x000),
            (200, 0x020),
            (230, 0x000),
            (280, 0x010),
            (310, 0x000),
        ],
    );
}
