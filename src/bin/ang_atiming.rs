fn has_ghost(oam: &[u8]) -> bool {
    let o = 13*8;
    let a0 = oam[o] as u16 | ((oam[o+1] as u16)<<8);
    a0 == 0x0494
}
fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    for a_frame in [740u32, 750, 755, 760, 765, 770, 775] {
        let mut h = gba_emu::create_gba();
        gba_emu::gba_load_rom(&mut h, &rom);
        let mut events: Vec<(u32, u16)> = vec![
            (150, 0x008), (170, 0x000), (250, 0x001), (270, 0x000),
            (350, 0x001), (370, 0x000), (450, 0x001), (470, 0x000),
            (550, 0x001), (570, 0x000), (650, 0x001), (670, 0x000),
            (a_frame, 0x001), (a_frame+20, 0x000),
        ];
        let mut ei = 0usize;
        let mut first_ghost = None;
        for f in 0..=850u32 {
            while ei < events.len() && events[ei].0 == f {
                gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
            }
            gba_emu::gba_run_frame(&mut h);
            let _ = gba_emu::gba_take_audio(&mut h);
            if first_ghost.is_none() && has_ghost(&h.0.bus.oam) {
                first_ghost = Some(f);
            }
        }
        println!("A@{} first_ghost={:?} final_ghost={}", a_frame, first_ghost, has_ghost(&h.0.bus.oam));
    }
}
