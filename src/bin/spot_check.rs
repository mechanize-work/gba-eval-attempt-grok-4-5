fn dump(rom: &str, out: &str, frames: u32, spots: &[u32], keys: &[(u32,u32)]) {
    let data = std::fs::read(rom).unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &data);
    let _ = std::fs::create_dir_all(out);
    let mut ki=0usize; let mut si=0usize;
    for f in 0..frames {
        while ki<keys.len() && keys[ki].0==f { gba_emu::gba_set_keys(&mut h, keys[ki].1); ki+=1; }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if si<spots.len() && f==spots[si] {
            let fb=gba_emu::gba_framebuffer(&h);
            let mut b=Vec::with_capacity(fb.len()*4);
            for &p in fb { b.extend_from_slice(&p.to_le_bytes()); }
            std::fs::write(format!("{}/frame_{:05}.rgba", out, f), &b).unwrap();
            si+=1;
        }
    }
}
fn main() {
    dump("dev-roms/anguna.gba", ".framedumps/sc_ang", 300, &[99,150,200,269,299],
        &[(150,0x008),(170,0x000),(200,0x001),(220,0x000)]);
    dump("dev-roms/meteorain.gba", ".framedumps/sc_me", 200, &[12,76,99,146,147,163,199],
        &[(99,0x008),(120,0x000),(130,0x001),(150,0x000)]);
    dump("dev-roms/trogdor.gba", ".framedumps/sc_tg", 200, &[50,99,149,199],
        &[(60,0x001),(80,0x000)]);
    dump("dev-roms/another-world.gba", ".framedumps/sc_aw", 250, &[99,200,249],
        &[(60,0x008),(80,0x000)]);
}
