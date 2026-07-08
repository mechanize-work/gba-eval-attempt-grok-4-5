use std::env;
use std::fs;
fn main() {
    let rom = fs::read(env::args().nth(1).unwrap()).unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    println!("=== frame mode ===");
    for f in 0..15 {
        let pc0 = gba_emu::gba_cpu_pc(&h);
        let c0 = gba_emu::gba_cycles(&h);
        gba_emu::gba_run_frame(&mut h);
        let pc1 = gba_emu::gba_cpu_pc(&h);
        let c1 = gba_emu::gba_cycles(&h);
        let fb = gba_emu::gba_framebuffer(&h);
        let mut uniq = std::collections::HashSet::new();
        for &p in fb.iter().step_by(100) { uniq.insert(p); }
        println!("frame {} PC {:08X}->{:08X} dCyc={} DISPCNT={:04X} fb0={:08X} uniq~{}",
            f, pc0, pc1, c1-c0, gba_emu::gba_dispcnt(&h), fb[0], uniq.len());
    }

    // step mode: find long clear
    h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    println!("=== step mode long loops ===");
    let mut steps=0u64;
    let mut region_start_step=0u64;
    let mut region_start_cyc=0u64;
    let mut region_pc=0u32;
    let mut region_count=0u64;
    for _ in 0..5_000_000u64 {
        let pc = gba_emu::gba_cpu_pc(&h);
        let cyc = gba_emu::gba_cycles(&h);
        // detect tight loop PCs in 0x150-154 or any
        let loopish = pc >= 0x08000150 && pc <= 0x08000156;
        if loopish {
            if region_count == 0 {
                region_start_step = steps;
                region_start_cyc = cyc;
                region_pc = pc;
            }
            region_count += 1;
        } else if region_count > 0 {
            if region_count > 100 {
                println!("loop exit after {} insns {} cycles ({:.3} frames) startPC={:08X} endPC={:08X}",
                    region_count, cyc-region_start_cyc,
                    (cyc-region_start_cyc) as f64/280896.0,
                    region_pc, pc);
            }
            region_count = 0;
        }
        gba_emu::gba_step_mut(&mut h);
        steps += 1;
        // stop when DISPCNT shows game
        if gba_emu::gba_dispcnt(&h) == 0x1C40 && steps > 1000 {
            println!("hit game DISPCNT at step {} cyc {} PC={:08X}", steps, cyc, pc);
            break;
        }
    }
}
