fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
        (760,0x001),(780,0x000),
    ];
    let mut ei=0;
    let mut prev_iwram = vec![];
    for f in 0..=850u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 800 && f <= 850 {
            let iw = &h.0.bus.iwram;
            let iw_d = if !prev_iwram.is_empty() {
                iw.iter().zip(prev_iwram.iter()).filter(|(a,b)|a!=b).count()
            } else { 0 };
            let mut hsh: u32 = 0;
            for &b in iw.iter().step_by(16) { hsh = hsh.wrapping_mul(31).wrapping_add(b as u32); }
            println!("f{} halt={} cpu_halt={} ime={} ie={:04X} if={:04X} iwram_changed={} iw_hash={:08X} pc={:08X}",
                f, h.0.bus.halt as u8, h.0.cpu.halted as u8, h.0.bus.ime as u8,
                h.0.bus.ie, h.0.bus.if_, iw_d, hsh, h.0.cpu.r[15]);
            prev_iwram = iw.to_vec();
        }
    }
}
