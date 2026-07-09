use std::io::Write;
fn main() {
    let n: u32 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(300);
    let rom = std::fs::read("dev-roms/another-world.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    std::fs::create_dir_all("/tmp/aw_emu300").ok();
    for f in 0..n {
        gba_emu::gba_run_frame(&mut h);
        let fb = gba_emu::gba_framebuffer(&h);
        let path = format!("/tmp/aw_emu300/frame_{:05}.ppm", f);
        let mut file = std::fs::File::create(&path).unwrap();
        write!(file, "P6\n240 160\n255\n").unwrap();
        let mut buf = Vec::with_capacity(240 * 160 * 3);
        for &px in fb {
            buf.push((px & 0xFF) as u8);
            buf.push(((px >> 8) & 0xFF) as u8);
            buf.push(((px >> 16) & 0xFF) as u8);
        }
        file.write_all(&buf).unwrap();
    }
    println!("dumped {n}");
}
