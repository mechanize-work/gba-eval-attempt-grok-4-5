use std::fs;
fn main() {
  let rom = fs::read("dev-roms/meteorain.gba").unwrap();
  let mut h = gba_emu::create_gba();
  gba_emu::gba_load_rom(&mut h, &rom);
  for f in 0..65u32 {
    gba_emu::gba_set_keys(&mut h, 0);
    gba_emu::gba_run_frame(&mut h);
    if f >= 50 {
      println!("{}", gba_emu::gba_debug_state(&h, f));
    }
  }
}
