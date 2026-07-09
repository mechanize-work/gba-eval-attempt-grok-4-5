fn main() {
    let rom = std::fs::read("dev-roms/another-world.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..175u32 {
        // sample mid-frame: run half then check? just end of frame for now
        gba_emu::gba_run_frame(&mut h);
        if f >= 150 && f <= 172 {
            let p = &h.0.bus.ppu;
            println!(
                "f{} PA={:04X} PB={:04X} PC={:04X} PD={:04X} X={:08X} Y={:08X} lx={} ly={}",
                f,
                p.bg_pa[0] as u16,
                p.bg_pb[0] as u16,
                p.bg_pc[0] as u16,
                p.bg_pd[0] as u16,
                p.bg_x[0],
                p.bg_y[0],
                p.bg_x_latch[0],
                p.bg_y_latch[0],
            );
        }
    }
}
