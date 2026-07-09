
fn main() {
  let rom_path = std::env::args().nth(1).unwrap();
  let out = std::env::args().nth(2).unwrap();
  let rom = std::fs::read(&rom_path).unwrap();
  let mut h = gba_emu::create_gba();
  gba_emu::gba_load_rom(&mut h, &rom);
  let mut all = Vec::new();
  for _ in 0..200u32 {
    gba_emu::gba_run_frame(&mut h);
    all.extend_from_slice(&gba_emu::gba_take_audio(&mut h));
  }
  let mut b = Vec::new();
  for &s in &all { b.extend_from_slice(&s.to_le_bytes()); }
  std::fs::write(&out, b).unwrap();
  println!("{} pairs {}", rom_path, all.len()/2);
}
