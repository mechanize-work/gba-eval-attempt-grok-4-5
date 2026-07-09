fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut prev = vec![];
    for f in 0..160u32 {
        if f == 150 { gba_emu::gba_set_keys(&mut h, 0x008); }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        let oam = h.0.bus.oam.clone();
        if f < 10 || f % 20 == 0 || (f>=120 && f<=130) || (f>=148 && f<=155) {
            // print first few OBJ attrs
            let mut objs = vec![];
            for i in 0..8 {
                let off = i*8;
                let a0 = u16::from_le_bytes([oam[off], oam[off+1]]);
                let a1 = u16::from_le_bytes([oam[off+2], oam[off+3]]);
                let a2 = u16::from_le_bytes([oam[off+4], oam[off+5]]);
                objs.push(format!("{:04X}/{:04X}/{:04X}", a0, a1, a2));
            }
            println!("f{} ALPHA={:04X} OBJ {}", f, h.0.bus.ppu.bldalpha, objs.join(" "));
        }
        if oam != prev && f > 5 {
            // note changes
        }
        prev = oam;
    }
}
