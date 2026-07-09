fn main() {
    let rom = std::fs::read("dev-roms/another-world.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..650u32 {
        gba_emu::gba_run_frame(&mut h);
        if f >= 585 && f <= 620 {
            let p = &h.0.bus.ppu;
            let fb = gba_emu::gba_framebuffer(&h);
            let nz = fb.iter().filter(|&&px| px & 0xFFFFFF != 0).count();
            let mut uniq = std::collections::HashSet::new();
            for &px in fb { uniq.insert(px); }
            println!(
                "f{} DISPCNT={:04X} PC={:08X} PA={:04X} PD={:04X} X={:08X} Y={:08X} nz={} uniq={} WAIT={:04X} IE={:04X} IME={}",
                f, p.dispcnt, h.0.cpu.r[15],
                p.bg_pa[0] as u16, p.bg_pd[0] as u16, p.bg_x[0], p.bg_y[0],
                nz, uniq.len(), h.0.bus.waitcnt, h.0.bus.ie, h.0.bus.ime,
            );
        }
    }
}
