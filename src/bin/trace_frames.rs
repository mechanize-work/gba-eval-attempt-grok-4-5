use std::env; use std::fs;
fn main() {
    let rom = fs::read(env::args().nth(1).unwrap()).unwrap();
    let start: u32 = env::args().nth(2).unwrap_or("0".into()).parse().unwrap();
    let count: u32 = env::args().nth(3).unwrap_or("20".into()).parse().unwrap();
    let mut gba = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut gba, &rom);
    for f in 0..(start+count) {
        gba_emu::gba_run_frame(&mut gba);
        if f >= start {
            let fb = gba_emu::gba_framebuffer(&gba);
            let mut uniq = std::collections::HashSet::new();
            for &p in fb.iter() { uniq.insert(p); }
            println!("f{f:03} PC={:08X} DISPCNT={:04X} uniq={} fb0={:08X} mid={:08X}",
                gba_emu::gba_cpu_pc(&gba), gba_emu::gba_dispcnt(&gba),
                uniq.len(), fb[0], fb[240*80+120]);
        }
    }
}
