fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
        (760,0x001),(780,0x000),
    ];
    let mut ei=0;
    let mut prev_obj = vec![];
    let mut prev_pal = vec![];
    for f in 0..=840u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 815 && f <= 840 {
            // OBJ VRAM 0x10000-0x17FFF = offset 0x10000 in vram array? 
            // vram is 96KB: 0x00000-0x17FFF
            let obj = &h.0.bus.vram[0x10000..0x14000]; // first 16KB of OBJ tiles (tiles 0-511 4bpp)
            let tile0 = &h.0.bus.vram[0x10000..0x10000+32*8]; // tiles 0-7
            let pal_obj = &h.0.bus.palette[512..512+32]; // pal bank 0 of OBJ
            let mut hsh: u64 = 0;
            for &b in tile0 { hsh = hsh.wrapping_mul(16777619) ^ (b as u64); }
            let mut ph: u64 = 0;
            for &b in pal_obj { ph = ph.wrapping_mul(16777619) ^ (b as u64); }
            let mut oh: u64 = 0;
            for &b in obj { oh = oh.wrapping_mul(16777619) ^ (b as u64); }
            
            let tile_diff = if !prev_obj.is_empty() {
                tile0.iter().zip(prev_obj.iter()).filter(|(a,b)| a!=b).count()
            } else { 0 };
            let pal_diff = if !prev_pal.is_empty() {
                pal_obj.iter().zip(prev_pal.iter()).filter(|(a,b)| a!=b).count()
            } else { 0 };
            
            // also whole obj vram diff count
            println!("f{} tile0-7 hash={:016X} pal0hash={:016X} obj16k={:016X} tile_bytes_changed={} pal_changed={}",
                f, hsh, ph, oh, tile_diff, pal_diff);
            prev_obj = tile0.to_vec();
            prev_pal = pal_obj.to_vec();
            
            // DMA status / any pending
        }
    }
}
