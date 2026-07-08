//! Scan each frame in 1-line slices; report first line where DISPCNT/fb changes.
fn main() {
    let rom_path = std::env::args().nth(1).unwrap_or_else(|| "dev-roms/meteorain.gba".into());
    let rom = std::fs::read(&rom_path).unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let frames: u32 = std::env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(90);
    let mut last_disp = gba_emu::gba_dispcnt(&h);
    let mut last_fb0 = 0u32;
    for f in 0..frames {
        // We only have run_frame, not run_line. Use full frame and report end state;
        // for mid-frame, step via run until cycle targets through debug if available.
        // Fall back: compare framebuffer after frame.
        let c0 = gba_emu::gba_cycles(&h);
        gba_emu::gba_run_frame(&mut h);
        let disp = gba_emu::gba_dispcnt(&h);
        let fb = gba_emu::gba_framebuffer(&h);
        let fb0 = fb[0];
        // find first non-white / non-black row pattern
        let mut first_nw = None;
        let mut first_nb = None;
        let mut first_c = None;
        for y in 0..160 {
            let i = y * 240;
            let p = fb[i];
            let r = p & 0xff; let g = (p >> 8) & 0xff; let b = (p >> 16) & 0xff;
            let white = r >= 250 && g >= 250 && b >= 250;
            let black = r == 0 && g == 0 && b == 0;
            if !white && first_nw.is_none() { first_nw = Some(y); }
            if !black && first_nb.is_none() { first_nb = Some(y); }
            if !white && !black && first_c.is_none() { first_c = Some(y); }
        }
        if disp != last_disp || f < 3 || (10..=13).contains(&f) || (74..=78).contains(&f) {
            println!(
                "f{} dCyc={} DISPCNT {:04X}->{:04X} fb0={:08X} first_nonwhite={:?} first_content={:?} first_nonblack={:?}",
                f, gba_emu::gba_cycles(&h)-c0, last_disp, disp, fb0, first_nw, first_c, first_nb
            );
            last_disp = disp;
        }
        last_fb0 = fb0;
        let _ = last_fb0;
    }
}
