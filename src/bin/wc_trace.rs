
fn main() {
  let romp = std::env::args().nth(1).unwrap();
  let mut h = gba_emu::create_gba();
  gba_emu::gba_load_rom(&mut h, &std::fs::read(&romp).unwrap());
  let mut last = 0xFFFFu16;
  for step in 0..5_000_000u64 {
    let wc = gba_emu::gba_waitcnt(&h);
    let pc = gba_emu::gba_cpu_pc(&h);
    if wc != last {
      println!("step {} PC={:08X} WAITCNT {:04X}->{:04X} frames~{:.2}",
        step, pc, last, wc, gba_emu::gba_cycles(&h) as f64 / 280896.0);
      last = wc;
    }
    gba_emu::gba_step_mut(&mut h);
    if gba_emu::gba_cycles(&h) > 280896u64 * 40 { break; }
  }
}
