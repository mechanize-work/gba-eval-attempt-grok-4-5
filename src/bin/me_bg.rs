fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..20u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if (11..=16).contains(&f) {
            let p = &h.0.bus.ppu;
            println!(
                "f{} dispcnt={:04X} bgcnt={:04X?}/{:04X?} hofs={:?} vofs={:?} bldcnt={:04X}",
                f, p.dispcnt, p.bgcnt, [p.bgcnt[0],p.bgcnt[1],p.bgcnt[2],p.bgcnt[3]],
                p.bghofs, p.bgvofs, p.bldcnt
            );
            // sample screenblock 0 first tiles
            let vram = &h.0.bus.vram;
            let entries: Vec<u16> = (0..8).map(|i| {
                let o = i*2;
                u16::from_le_bytes([vram[o], vram[o+1]])
            }).collect();
            println!("  vram0..8 halfs={:04X?}", entries);
            // check if any non-zero map entries in common screen bases
            for sb in [0u32, 8, 16, 24, 28, 30, 31] {
                let base = (sb * 0x800) as usize;
                let mut nz=0;
                for i in (0..0x800).step_by(2) {
                    if vram[base+i] != 0 || vram[base+i+1] != 0 { nz+=1; }
                }
                if nz>0 { println!("  screenblock {} nz_entries={}", sb, nz); }
            }
        }
    }
}
