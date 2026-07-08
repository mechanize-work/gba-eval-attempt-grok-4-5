fn main() {
    for rom_name in ["anguna.gba", "meteorain.gba", "trogdor.gba"] {
        let rom = std::fs::read(format!("dev-roms/{rom_name}")).unwrap();
        let mut h = gba_emu::create_gba();
        gba_emu::gba_load_rom(&mut h, &rom);
        let mut steps=0u64;
        let mut last_reg = 0u32;
        loop {
            let pc = gba_emu::gba_cpu_pc(&h);
            let reg = pc >> 24;
            if reg != last_reg {
                println!("{rom_name}: enter region {reg:02X} at PC={pc:08X} cyc={} steps={}", gba_emu::gba_cycles(&h), steps);
                last_reg = reg;
            }
            if reg == 0x08 { break; }
            gba_emu::gba_step_mut(&mut h);
            steps += 1;
            if steps > 5_000_000 { println!("timeout"); break; }
        }
        // when DISPCNT bit7 clears
        let mut last_d = gba_emu::gba_dispcnt(&h);
        for _ in 0..5_000_000u64 {
            gba_emu::gba_step_mut(&mut h);
            let d = gba_emu::gba_dispcnt(&h);
            if d != last_d {
                println!("{rom_name}: DISPCNT {last_d:04X}->{d:04X} at cyc={} (~f{:.2})",
                    gba_emu::gba_cycles(&h), gba_emu::gba_cycles(&h) as f64 / 280896.0);
                last_d = d;
                if d & 0x80 == 0 { break; }
            }
            if gba_emu::gba_cycles(&h) > 280896 * 5 { break; }
        }
    }
}
