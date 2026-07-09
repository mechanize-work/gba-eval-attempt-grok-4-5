fn peq(a: &[u32], b: &[u8]) -> f64 {
    let n=a.len().min(b.len()/4); if n==0 {return -1.0;}
    let mut eq=0usize;
    for i in 0..n {
        let r=b[i*4] as u32|((b[i*4+1] as u32)<<8)|((b[i*4+2] as u32)<<16)|((b[i*4+3] as u32)<<24);
        if a[i]==r {eq+=1;}
    }
    eq as f64/n as f64
}
fn run(rom_path: &str, frames: u32, ref_path: &str) {
    let rom = std::fs::read(rom_path).unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for _ in 0..=frames {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
    }
    let r = std::fs::read(ref_path).unwrap();
    println!("{} f{} peq={:.6}", rom_path, frames, peq(gba_emu::gba_framebuffer(&h), &r));
}
fn main() {
    let tests = [
        ("dev-roms/xniq.gba", 199, ".framedumps/smoke_e_xniq_199.rgba"),
        ("dev-roms/meteorain.gba", 199, ".framedumps/smoke_e_meteorain_199.rgba"),
        ("dev-roms/another-world.gba", 199, ".framedumps/smoke_e_another-world_199.rgba"),
        ("dev-roms/trogdor.gba", 199, ".framedumps/smoke_e_trogdor_199.rgba"),
    ];
    for (rom, f, r) in tests {
        if std::path::Path::new(r).exists() {
            run(rom, f, r);
        } else {
            println!("skip {} (no ref)", rom);
        }
    }
}
