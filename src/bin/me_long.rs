fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut prev_u = 0usize;
    let mut prev_pal = 0u16;
    for f in 0..120u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let fb = gba_emu::gba_framebuffer(&h);
        use std::collections::HashSet;
        let mut s = HashSet::new();
        for &p in fb { s.insert(p & 0x00FFFFFF); }
        let u = s.len();
        let pal0 = u16::from_le_bytes([h.0.bus.palette[0], h.0.bus.palette[1]]);
        if u != prev_u || pal0 != prev_pal || f % 20 == 0 {
            println!("f{} uniq={} pal0={:04X} pc={:08X} ime={} if={:04X}",
                f, u, pal0, h.0.cpu.r[15], h.0.bus.ime as u8, h.0.bus.if_);
            prev_u = u; prev_pal = pal0;
        }
    }
}
