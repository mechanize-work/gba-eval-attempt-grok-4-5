
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let rom = std::fs::read(&args[1]).unwrap();
    let n: u32 = args[2].parse().unwrap();
    let out = &args[3];
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..n {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    let fb = gba_emu::gba_framebuffer(&h);
    let mut b = Vec::with_capacity(fb.len()*4);
    for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
    std::fs::write(out, &b).unwrap();
    println!("wrote {} after {} frames", out, n);
}
