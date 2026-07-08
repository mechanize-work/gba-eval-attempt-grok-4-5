use std::env;
use std::fs;

// Use internal via repeated frames is too coarse. Add public step API.
fn main() {
    let rom = fs::read(env::args().nth(1).unwrap()).unwrap();
    let max: u64 = env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(5000);
    let mut gba = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut gba, &rom);
    let mut last_region = 0u32;
    for i in 0..max {
        let pc = gba_emu::gba_cpu_pc(&gba);
        let region = pc >> 24;
        if i < 50 || region != last_region || i % 500 == 0 {
            println!("{:6} PC={:08X} CPSR={:08X} DISPCNT={:04X}",
                i, pc, gba_emu::gba_cpu_cpsr(&gba), gba_emu::gba_dispcnt(&gba));
        }
        last_region = region;
        if !gba_emu::gba_step(&mut gba) {
            println!("halt at {}", i);
        }
        // stop if logo mode
        if gba_emu::gba_dispcnt(&gba) == 0x1400 && i > 100 {
            println!("logo DISPCNT at step {} PC={:08X}", i, gba_emu::gba_cpu_pc(&gba));
            break;
        }
    }
}
