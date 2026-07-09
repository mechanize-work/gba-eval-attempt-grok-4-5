
use std::io::Write;
fn main() {
    let rom = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let frames: u32 = std::env::args().nth(2).unwrap().parse().unwrap();
    let out = std::env::args().nth(3).unwrap();
    let rep = std::env::args().nth(4);
    let mut events = Vec::new();
    if let Some(rp) = rep {
        for line in std::fs::read_to_string(rp).unwrap().lines() {
            let mut sp = line.split_whitespace();
            let f: u32 = sp.next().unwrap().parse().unwrap();
            let k = u32::from_str_radix(sp.next().unwrap().trim_start_matches("0x"), 16).unwrap();
            events.push((f,k));
        }
    }
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let mut all = Vec::new();
    let mut keys = 0u32;
    let mut ei = 0;
    for f in 0..frames {
        while ei < events.len() && events[ei].0 == f { keys = events[ei].1; ei += 1; }
        gba_emu::gba_set_keys(&mut h, keys);
        gba_emu::gba_run_frame(&mut h);
        all.extend_from_slice(&gba_emu::gba_take_audio(&mut h));
    }
    let data_sz = (all.len()*2) as u32;
    let mut o = std::fs::File::create(out).unwrap();
    o.write_all(b"RIFF").unwrap();
    o.write_all(&(36+data_sz).to_le_bytes()).unwrap();
    o.write_all(b"WAVEfmt ").unwrap();
    o.write_all(&16u32.to_le_bytes()).unwrap();
    o.write_all(&1u16.to_le_bytes()).unwrap();
    o.write_all(&2u16.to_le_bytes()).unwrap();
    o.write_all(&32768u32.to_le_bytes()).unwrap();
    o.write_all(&(32768*4u32).to_le_bytes()).unwrap();
    o.write_all(&4u16.to_le_bytes()).unwrap();
    o.write_all(&16u16.to_le_bytes()).unwrap();
    o.write_all(b"data").unwrap();
    o.write_all(&data_sz.to_le_bytes()).unwrap();
    for s in &all { o.write_all(&s.to_le_bytes()).unwrap(); }
    // stats
    let mut mx=0i32; let mut ss=0f64;
    for &s in &all { let v=s as i32; mx=mx.max(v.abs()); ss += (v as f64)*(v as f64); }
    eprintln!("pairs={} max={} rms={:.1}", all.len()/2, mx, (ss/all.len() as f64).sqrt());
}
