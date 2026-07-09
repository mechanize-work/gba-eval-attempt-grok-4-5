fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..15u32 {
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f == 12 || f == 13 {
            let vram = &h.0.bus.vram;
            let mut total_nz = 0u32;
            for i in 0..vram.len() {
                if vram[i] != 0 { total_nz += 1; }
            }
            println!("f{} vram_nz_bytes={}", f, total_nz);
            // all screen bases from bgcnt
            for bg in 0..4 {
                let c = h.0.bus.ppu.bgcnt[bg];
                let sb = ((c >> 8) & 0x1F) as usize;
                let cb = ((c >> 2) & 3) as usize;
                let base = sb * 0x800;
                let mut nz = 0u32;
                let mut sample = 0u16;
                for i in (0..0x800).step_by(2) {
                    let e = u16::from_le_bytes([vram[base+i], vram[base+i+1]]);
                    if e != 0 { nz += 1; if sample==0 { sample=e; } }
                }
                let cbase = cb * 0x4000;
                let mut cnz = 0u32;
                for i in 0..0x4000 {
                    if vram[cbase+i] != 0 { cnz += 1; }
                }
                println!("  BG{} cnt={:04X} sb={} cb={} map_nz={} sample={:04X} char_nz={}",
                    bg, c, sb, cb, nz, sample, cnz);
            }
            // OAM
            let oam = &h.0.bus.oam;
            let mut onz=0;
            for i in 0..128 {
                let attr0 = u16::from_le_bytes([oam[i*8], oam[i*8+1]]);
                if attr0 & 0x0300 != 0x0200 { // not disabled
                    onz += 1;
                }
            }
            // actually OBJ disabled if bit 8-9 of attr0 == 2
            let mut active=0;
            for i in 0..128 {
                let a0 = u16::from_le_bytes([oam[i*8],oam[i*8+1]]);
                if (a0 >> 8) & 3 != 2 { active+=1; }
            }
            println!("  oam active-ish={}", active);
            // dump first non-zero oam
            for i in 0..16 {
                let words: Vec<u16> = (0..3).map(|k| u16::from_le_bytes([oam[i*8+k*2],oam[i*8+k*2+1]])).collect();
                if words.iter().any(|&w| w!=0) {
                    println!("  obj{} {:04X?}", i, words);
                }
            }
        }
    }
}
