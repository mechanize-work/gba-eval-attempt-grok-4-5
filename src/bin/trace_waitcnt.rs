use std::env; use std::fs;
fn main() {
    let rom = fs::read(env::args().nth(1).unwrap()).unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut last = 0xFFFFu16;
    for step in 0..500_000u64 {
        let wc = gba_emu::gba_waitcnt(&h);
        let pc = gba_emu::gba_cpu_pc(&h);
        if wc != last {
            println!("step {} PC={:08X} WAITCNT {:04X}->{:04X} cyc={}",
                step, pc, last, wc, gba_emu::gba_cycles(&h));
            last = wc;
        }
        if pc == 0x08000150 && gba_emu::gba_cycles(&h) > 100000 {
            println!("at long clear WAITCNT={:04X}", wc);
            break;
        }
        gba_emu::gba_step_mut(&mut h);
    }
}
