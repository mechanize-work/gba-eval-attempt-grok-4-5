fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    for f in 0..692u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f == 686 || f == 687 || f == 691 {
            println!("=== f{} palette banks 0-5 ===", f);
            for bank in 0..6 {
                print!("bank{}: ", bank);
                for i in 0..16 {
                    let o=(bank*16+i)*2;
                    let c=h.0.bus.palette[o] as u16|((h.0.bus.palette[o+1] as u16)<<8);
                    print!("{:04X} ", c);
                }
                println!();
            }
        }
    }
}
