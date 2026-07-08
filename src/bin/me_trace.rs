fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..80u32 {
        gba_emu::gba_run_frame(&mut h);
        if (10..=14).contains(&f) || (54..=78).contains(&f) || f % 10 == 0 {
            let fb = gba_emu::gba_framebuffer(&h);
            let mut b=0u64; let mut u=std::collections::BTreeSet::new();
            for &p in fb.iter().step_by(20) { u.insert(p); b += (p&0xff) as u64 + ((p>>8)&0xff) as u64 + ((p>>16)&0xff) as u64; }
            println!("f{} DISPCNT={:04X} PC={:08X} uniq={} mean_b={:.1} fb0={:08X}",
                f, gba_emu::gba_dispcnt(&h), gba_emu::gba_cpu_pc(&h), u.len(), b as f64/(fb.len() as f64 * 3.0 / 20.0), fb[0]);
        }
    }
}
