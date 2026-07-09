fn main() {
    let rom = std::fs::read("dev-roms/another-world.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..165u32 {
        gba_emu::gba_run_frame(&mut h);
        if f >= 150 && f <= 162 {
            let io = &h.0.bus;
            // read IO via raw
            let bldcnt = u16::from_le_bytes([io.io[(0x50)&0x3FF], io.io[(0x51)&0x3FF]]);
            let bldalpha = u16::from_le_bytes([io.io[0x52], io.io[0x53]]);
            let bldy = u16::from_le_bytes([io.io[0x54], io.io[0x55]]);
            let bg2pa = u16::from_le_bytes([io.io[0x20], io.io[0x21]]);
            let bg2pd = u16::from_le_bytes([io.io[0x26], io.io[0x27]]);
            let bg2x = u32::from_le_bytes([io.io[0x28], io.io[0x29], io.io[0x2A], io.io[0x2B]]);
            let win0 = u16::from_le_bytes([io.io[0x40], io.io[0x41]]);
            let winout = u16::from_le_bytes([io.io[0x4A], io.io[0x4B]]);
            let dispcnt = io.ppu.dispcnt;
            println!("f{} DISPCNT={:04X} BLDCNT={:04X} BLDY={:04X} BLDA={:04X} BG2PA={:04X} BG2PD={:04X} BG2X={:08X} WIN0H={:04X} WINOUT={:04X}",
                f, dispcnt, bldcnt, bldy, bldalpha, bg2pa, bg2pd, bg2x, win0, winout);
        }
    }
}
