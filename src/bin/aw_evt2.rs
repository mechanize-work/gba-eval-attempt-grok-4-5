fn main() {
    let rom = std::fs::read("dev-roms/another-world.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..240u32 {
        let vram0 = h.0.bus.vram[..0x9600].to_vec();
        let pal0 = h.0.bus.palette[..512].to_vec();
        let d0 = h.0.bus.ppu.dispcnt;
        let w0 = h.0.bus.waitcnt;
        gba_emu::gba_run_frame(&mut h);
        if f >= 210 && f <= 235 {
            let mut vd=0u32; let mut pd=0u32;
            for i in 0..0x9600 { if h.0.bus.vram[i]!=vram0[i] { vd+=1; } }
            for i in 0..512 { if h.0.bus.palette[i]!=pal0[i] { pd+=1; } }
            let nz = h.0.bus.vram[..0x9600].iter().filter(|&&b| b!=0).count();
            println!("f{} dC DISPCNT {:04X}->{:04X} WAIT {:04X}->{:04X} vdiff={} pdiff={} vram_nz={} PC={:08X}",
                f, d0, h.0.bus.ppu.dispcnt, w0, h.0.bus.waitcnt, vd, pd, nz, h.0.cpu.r[15]);
        }
    }
}
