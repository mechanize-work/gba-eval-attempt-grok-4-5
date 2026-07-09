fn main() {
    let rom = std::fs::read("dev-roms/another-world.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..620u32 {
        let vram0 = h.0.bus.vram[..0x9600].to_vec();
        let pal0 = h.0.bus.palette[..64].to_vec();
        gba_emu::gba_run_frame(&mut h);
        if (580..=610).contains(&f) {
            let b = &h.0.bus;
            let flag = u16::from_le_bytes([b.iwram[0x1964], b.iwram[0x1965]]);
            let mut vd=0u32; let mut pd=0u32;
            for i in 0..0x9600 { if b.vram[i]!=vram0[i] { vd+=1; }}
            for i in 0..64 { if b.palette[i]!=pal0[i] { pd+=1; }}
            let p1 = u16::from_le_bytes([b.palette[2], b.palette[3]]);
            println!(
                "f{} vdiff={} pdiff={} pal1={:04X} flag={:04X} TM0={:04X}c{:04X} IE={:04X} PC={:08X}",
                f, vd, pd, p1, flag, b.tm_counter[0], b.tm_ctrl[0], b.ie, h.0.cpu.r[15]
            );
        }
    }
}
