fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    for f in 0..=735u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        // rough activity: count cycles not in halt by comparing before/after
        let c0 = h.0.bus.cycle;
        let irq0 = h.0.bus.irq_flags;
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 685 && f <= 740 {
            let p = &h.0.bus.ppu;
            let c1 = h.0.bus.cycle;
            // DMA counts if available
            println!(
                "f{} cyc+={} halt={} IME={} IE={:04X} IF={:04X} DISPCNT={:04X} MOS={:04X} PC={:08X}",
                f, c1-c0, h.0.bus.halt as u8, h.0.bus.ime as u8,
                h.0.bus.ie, h.0.bus.irq_flags, p.dispcnt, p.mosaic, h.0.cpu.regs[15]
            );
        }
    }
}
