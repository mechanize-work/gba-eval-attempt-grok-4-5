fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    gba_emu::gba_run_frame(&mut h); // f0
    println!("end f0 DISPCNT={:04X}", gba_emu::gba_dispcnt(&h));
    let c0 = gba_emu::gba_cycles(&h);
    let mut last = gba_emu::gba_dispcnt(&h);
    let mut steps=0u64;
    while gba_emu::gba_cycles(&h) < c0 + 280896 {
        let c = gba_emu::gba_step_mut(&mut h);
        if c==0 {break;}
        steps+=1;
        let d = gba_emu::gba_dispcnt(&h);
        let line = (gba_emu::gba_cycles(&h)-c0)/1232;
        if d != last {
            println!("DISPCNT {:04X}->{:04X} at line {} cyc+{}", last, d, line, gba_emu::gba_cycles(&h)-c0);
            last=d;
        }
        if steps>30_000_000 {break;}
    }
    println!("end f1 DISPCNT={:04X}", last);
}
