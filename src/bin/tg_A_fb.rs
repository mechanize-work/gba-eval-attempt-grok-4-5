fn main() {
    let rom = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..201u32 {
        if f==60 { gba_emu::gba_set_keys(&mut h, 0x001); }
        if f==64 { gba_emu::gba_set_keys(&mut h, 0x000); }
        gba_emu::gba_run_frame(&mut h);
        let _=gba_emu::gba_take_audio(&mut h);
        if f==100 || f==150 || f==200 {
            let fb=gba_emu::gba_framebuffer(&h);
            let mut b=Vec::new();
            for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
            std::fs::write(format!("/task/.framedumps/tg_A/emu_{}.rgba", f), &b).unwrap();
        }
    }
}
