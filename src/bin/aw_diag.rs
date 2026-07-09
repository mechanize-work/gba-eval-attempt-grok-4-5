fn main() {
    let rom = std::fs::read("dev-roms/another-world.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..200u32 {
        gba_emu::gba_run_frame(&mut h);
        if f >= 140 && f <= 185 {
            let fb = gba_emu::gba_framebuffer(&h);
            let mut nz = 0u32;
            let mut uniq = std::collections::HashSet::new();
            for &px in fb {
                if px & 0x00FFFFFF != 0 {
                    nz += 1;
                }
                uniq.insert(px);
            }
            let d = gba_emu::gba_dispcnt(&h);
            let pc = gba_emu::gba_cpu_pc(&h);
            println!("emu f{f}: nz={nz} uniq={} DISPCNT={d:04X} PC={pc:08X} WAIT={:04X}",
                uniq.len(), gba_emu::gba_waitcnt(&h));
            if f == 155 || f == 156 || f == 160 || f == 170 || f == 180 {
                println!("  {}", gba_emu::gba_debug_state(&h, f));
                println!("  pal {}", gba_emu::gba_debug_pal(&h));
            }
        }
    }
}
