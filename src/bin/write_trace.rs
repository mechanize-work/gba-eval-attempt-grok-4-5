//! Trace palette writes and DISPCNT changes with approximate scanline.
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let rom = std::fs::read(args.get(1).map(|s|s.as_str()).unwrap_or("dev-roms/anguna.gba")).unwrap();
    let max_f: u32 = args.get(2).and_then(|s|s.parse().ok()).unwrap_or(3);
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);

    // We don't have hooks - simulate by single-stepping within a custom runner.
    // Use gba_step_mut but that doesn't advance PPU. Need full frame runner with hooks.
    // Instead: binary-search by comparing partial - just report end-of-frame state.
    // Use internal: run with modified approach via many small cycle steps... not exported.

    // Report pal at end of each frame + dispcnt
    for f in 0..max_f {
        gba_emu::gba_run_frame(&mut h);
        println!("f{} {}", f, gba_emu::gba_debug_pal(&h));
        println!("  {}", gba_emu::gba_debug_state(&h, f));
        let fb = gba_emu::gba_framebuffer(&h);
        // find first non-white and first non-black row
        for y in 0..160 {
            let p = fb[y*240];
            let r = p & 0xff;
            let g = (p>>8)&0xff;
            let b = (p>>16)&0xff;
            if r != 255 || g != 255 || b != 255 {
                println!("  first non-white row {} px={:08X}", y, p);
                break;
            }
        }
        for y in 0..160 {
            let p = fb[y*240];
            if p & 0xFFFFFF != 0 {
                // non-black
            } else {
                // black
            }
        }
        // count white rows
        let mut white=0; let mut black=0; let mut other=0;
        for y in 0..160 {
            let p = fb[y*240] & 0xFFFFFF;
            if p == 0xFFFFFF { white += 1; }
            else if p == 0 { black += 1; }
            else { other += 1; }
        }
        println!("  rows white={} black={} other={}", white, black, other);
    }
}
