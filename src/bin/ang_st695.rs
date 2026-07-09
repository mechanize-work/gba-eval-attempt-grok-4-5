fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    for f in 0..720u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 688 && f <= 720 {
            let p = &h.0.bus.ppu;
            let b = &h.0.bus;
            println!(
                "f{} MOS={:04X} BLDCNT={:04X} BLDY={:04X} BG0={:04X}/{:04X} BG1={:04X}/{:04X} BG2={:04X}/{:04X} BG3={:04X}/{:04X} OAM={} VRAM={} EWRAM={}",
                f, p.mosaic,
                b.read_io16_raw_pub(0x50), b.read_io16_raw_pub(0x54),
                p.bghofs[0], p.bgvofs[0], p.bghofs[1], p.bgvofs[1],
                p.bghofs[2], p.bgvofs[2], p.bghofs[3], p.bgvofs[3],
                // fingerprints partial
                {
                    let fp = gba_emu::gba_mem_fingerprint(&h);
                    fp
                }
            );
        }
    }
}
