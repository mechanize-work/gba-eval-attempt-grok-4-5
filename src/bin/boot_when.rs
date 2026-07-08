//! Measure when DISPCNT forced-blank clears and when palette[0] changes.
fn main() {
    let rom_path = std::env::args().nth(1).unwrap_or_else(|| "dev-roms/meteorain.gba".into());
    let rom = std::fs::read(&rom_path).unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut last_disp = 0xFFFFu16;
    let mut last_pal0 = 0xFFFFu16;
    let mut steps = 0u64;
    let target_frames = 90u32;
    // step via run_frame but also need mid-frame - use gba_step
    for f in 0..target_frames {
        // run one frame in chunks of scanlines-ish via many steps
        let start_cyc = gba_emu::gba_cycles(&h);
        let end_target = start_cyc + 280896;
        while gba_emu::gba_cycles(&h) < end_target {
            let c = gba_emu::gba_step_mut(&mut h);
            steps += 1;
            if c == 0 { break; }
            // This doesn't advance PPU line rendering - incomplete.
            // Just check IO via debug after full frames instead.
            let _ = c;
            if steps > 50_000_000 { break; }
        }
        // Actually use proper run_frame
        break;
    }
    // Proper approach: run_frame and report; also instrument by monkey-patching via repeated single-frame
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    println!("rom={}", rom_path);
    for f in 0..90u32 {
        gba_emu::gba_run_frame(&mut h);
        // read DISPCNT and palette0 via debug string is hard; use framebuffer stats
        let fb = gba_emu::gba_framebuffer(&h);
        let mut sum = 0u64;
        for &p in fb.iter() {
            sum += (p & 0xff) as u64 + ((p>>8)&0xff) as u64 + ((p>>16)&0xff) as u64;
        }
        let mean = sum as f64 / (fb.len() as f64 * 3.0);
        let disp_s = gba_emu::gba_debug_state(&h, f);
        // extract DISPCNT
        if f < 15 || (f>=50 && f<=80) {
            println!("f{} mean={:.2} {}", f, mean, disp_s);
        }
        let _ = (last_disp, last_pal0);
    }
}
