use std::env;
use std::fs;
fn main() {
    let rom = fs::read(env::args().nth(1).unwrap()).unwrap();
    let mut gba = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut gba, &rom);
    println!("after load PC={:08X} CPSR={:08X} DISPCNT={:04X}",
        gba_emu::gba_cpu_pc(&gba), gba_emu::gba_cpu_cpsr(&gba), gba_emu::gba_dispcnt(&gba));
    for f in 0..10u32 {
        gba_emu::gba_run_frame(&mut gba);
        println!("frame {} PC={:08X} CPSR={:08X} DISPCNT={:04X} VCOUNT={} fb0={:08X}",
            f, gba_emu::gba_cpu_pc(&gba), gba_emu::gba_cpu_cpsr(&gba),
            gba_emu::gba_dispcnt(&gba), gba_emu::gba_vcount(&gba),
            gba_emu::gba_framebuffer(&gba)[0]);
    }
}
