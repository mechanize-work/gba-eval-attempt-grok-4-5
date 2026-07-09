fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    for f in 0..688u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        if f == 687 {
            // custom frame with IWRAM dump before map DMA
            // Use evt to detect DMA and dump src
            h.0.bus.evt_enable = true;
            h.0.bus.evt_log.clear();
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f == 686 {
            // dump IWRAM region that will be map source
            println!("IWRAM@6E28 before f687:");
            for i in 0..32 {
                let o=0x6E28+i*2;
                let e=h.0.bus.iwram[o] as u16|((h.0.bus.iwram[o+1] as u16)<<8);
                print!("{:04X} ", e);
            }
            println!();
            println!("IWRAM@7628:");
            for i in 0..32 {
                let o=0x7628+i*2;
                let e=h.0.bus.iwram[o] as u16|((h.0.bus.iwram[o+1] as u16)<<8);
                print!("{:04X} ", e);
            }
            println!();
        }
        if f == 687 {
            println!("VRAM map BG3 after f687:");
            for i in 0..32 {
                let o=0xE000+i*2;
                let e=h.0.bus.vram[o] as u16|((h.0.bus.vram[o+1] as u16)<<8);
                print!("{:04X} ", e);
            }
            println!();
            // Check if any writes to 0xC000 happened
            let nz=(0xC000..0xC800).filter(|&i| h.0.bus.vram[i]!=0).count();
            println!("BG0 map nz={}", nz);
        }
    }
}
