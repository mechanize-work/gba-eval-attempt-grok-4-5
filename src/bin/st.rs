fn main() {
    let data = std::fs::read("dev-roms/trogdor.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &data);
    let changes: [(u32,u32);8] = [
        (60,0x001),(70,0),(150,0x001),(160,0),(200,0x010),(210,0),(220,0x020),(230,0)
    ];
    let mut ei=0;
    let mut keys=0u32;
    for f in 0..200u32 {
        while ei < changes.len() && changes[ei].0 == f {
            keys = changes[ei].1;
            ei += 1;
        }
        gba_emu::gba_set_keys(&mut h, keys);
        gba_emu::gba_run_frame(&mut h);
        if f >= 145 && f <= 170 || f == 59 || f == 80 || f == 100 {
            println!("{}", gba_emu::gba_debug_state(&h, f));
        }
    }
}
