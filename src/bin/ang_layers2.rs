/// Dump each BG alone at f691 by masking DISPCNT enables after each frame setup.
fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let events: Vec<(u32, u16)> = vec![
        (150, 0x008), (170, 0x000), (250, 0x001), (270, 0x000),
        (350, 0x001), (370, 0x000), (450, 0x001), (470, 0x000),
        (550, 0x001), (570, 0x000), (650, 0x001), (670, 0x000),
    ];
    let _ = std::fs::create_dir_all(".framedumps/ang_lyr");
    for only in [0u16, 1, 2, 3, 0xFF] {
        let mut h = gba_emu::create_gba();
        gba_emu::gba_load_rom(&mut h, &rom);
        let mut ei = 0usize;
        for f in 0..=691u32 {
            while ei < events.len() && events[ei].0 == f {
                gba_emu::gba_set_keys(&mut h, events[ei].1 as u32);
                ei += 1;
            }
            if f == 691 && only != 0xFF {
                // Force only one BG visible for the render of this frame.
                // Clear other enables; keep mode bits.
                let mode = h.0.bus.ppu.dispcnt & 7;
                h.0.bus.ppu.dispcnt = mode | (1 << (8 + only as usize));
            }
            gba_emu::gba_run_frame(&mut h);
            let _ = gba_emu::gba_take_audio(&mut h);
            if f == 691 {
                // Re-apply mask and re-render? run_frame already rendered.
                // For only!=FF we set before run_frame so OK.
                let fb = gba_emu::gba_framebuffer(&h);
                let mut b = Vec::with_capacity(fb.len() * 4);
                for &p in fb {
                    b.extend_from_slice(&p.to_le_bytes());
                }
                let tag = if only == 0xFF { "all".to_string() } else { format!("bg{}", only) };
                std::fs::write(format!(".framedumps/ang_lyr/{}.rgba", tag), &b).unwrap();
                println!("wrote {} DISPCNT was applied", tag);
            }
        }
    }
}
