use std::env;
use std::fs;

fn main() {
    let rom = fs::read(env::args().nth(1).unwrap()).unwrap();
    let mut gba = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut gba, &rom);
    let steps: u64 = env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(1000);
    // Step by running many frames slowly via internal - we only have frame API
    // Use many micro steps by running frames and printing state
    println!("after load PC={:08X} CPSR={:08X} DISPCNT={:04X}",
        gba_emu::gba_cpu_pc(&gba), gba_emu::gba_cpu_cpsr(&gba), gba_emu::gba_dispcnt(&gba));
    for f in 0..5u32 {
        gba_emu::gba_run_frame(&mut gba);
        println!("frame {} PC={:08X} CPSR={:08X} DISPCNT={:04X} VCOUNT={}",
            f, gba_emu::gba_cpu_pc(&gba), gba_emu::gba_cpu_cpsr(&gba),
            gba_emu::gba_dispcnt(&gba), gba_emu::gba_vcount(&gba));
        // sample a few fb pixels
        let fb = gba_emu::gba_framebuffer(&gba);
        println!("  fb[0]={:08X} fb[mid]={:08X} fb[end]={:08X}",
            fb[0], fb[240*80+120], fb[240*160-1]);
    }
    let _ = steps;
}
