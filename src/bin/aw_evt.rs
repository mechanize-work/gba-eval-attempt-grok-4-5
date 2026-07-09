fn main() {
    let rom = std::fs::read("dev-roms/another-world.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    // enable evt via unsafe field access if available
    h.0.bus.evt_enable = true;
    for f in 0..165u32 {
        h.0.bus.evt_log.clear();
        let c0 = h.0.bus.cycles;
        let vram0: Vec<u8> = h.0.bus.vram[..0xA000].to_vec(); // mode4 front buffer-ish
        let pal0: Vec<u8> = h.0.bus.palette[..512].to_vec();
        gba_emu::gba_run_frame(&mut h);
        if f >= 150 && f <= 162 {
            let mut vdiff = 0u32;
            for i in 0..0xA000 {
                if h.0.bus.vram[i] != vram0[i] { vdiff += 1; }
            }
            let mut pdiff = 0u32;
            for i in 0..512 {
                if h.0.bus.palette[i] != pal0[i] { pdiff += 1; }
            }
            let ev = &h.0.bus.evt_log;
            let pal_ev: Vec<_> = ev.iter().filter(|e| e.starts_with("PAL") || e.starts_with("DISPCNT")).take(20).collect();
            println!("=== f{} dCyc={} vdiff={} pdiff={} events={} ===",
                f, h.0.bus.cycles-c0, vdiff, pdiff, ev.len());
            for e in &pal_ev {
                println!("  {}", e);
            }
            // count zero-writes to vram roughly via diff to zero
            let mut vzeros = 0u32;
            for i in 0..0x9600 {
                if h.0.bus.vram[i] == 0 { vzeros += 1; }
            }
            println!("  vzeros={} PC={:08X} DISPCNT={:04X}", vzeros, h.0.cpu.r[15], h.0.bus.ppu.dispcnt);
        }
    }
}
