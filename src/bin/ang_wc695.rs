fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    for f in 0..710u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
            ei += 1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 685 && f <= 700 {
            let pc = h.0.cpu.r[15];
            println!("f{} waitcnt={:04X} ime={} ie={:04X} if={:04X} halt={} pc={:08X} mos={:04X} tm0={:04X}",
                f, h.0.bus.waitcnt, h.0.bus.ime as u8, h.0.bus.ie, h.0.bus.if_,
                h.0.bus.halt as u8, pc, h.0.bus.ppu.mosaic, h.0.bus.tm_counter[0]);
        }
    }
}
