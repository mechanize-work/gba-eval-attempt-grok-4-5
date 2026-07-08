
fn main() {
    let rom = std::fs::read("dev-roms/meteorain.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..120u32 {
        gba_emu::gba_run_frame(&mut h);
        let pal = gba_emu::gba_debug_pal(&h);
        let zero = pal.contains("PAL: 0000 0000 0000");
        let title = pal.contains("0800 0800");
        if f<=15 || f>=70 {
            if f<=15 || zero || (f%5==0) || (70..=100).contains(&f) {
                let p0 = if zero {"ZERO"} else if title {"TITLE"} else {"OTHER"};
                println!("f{} {} DISPCNT={:04X}", f, p0, gba_emu::gba_dispcnt(&h));
            }
        }
        if zero && f>20 { println!("first zero at {}", f); break; }
    }
}
