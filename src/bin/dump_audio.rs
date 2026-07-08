use std::env; use std::fs; use std::io::Write;
fn main() {
    let rom = fs::read(env::args().nth(1).unwrap()).unwrap();
    let frames: u32 = env::args().nth(2).unwrap().parse().unwrap();
    let out = env::args().nth(3).unwrap();
    let mut gba = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut gba, &rom);
    let mut all = Vec::new();
    for _ in 0..frames {
        gba_emu::gba_run_frame(&mut gba);
        // get audio from last frame - need access
        let n = gba_emu::gba_audio_pairs(&gba);
        // We need the actual samples - add API
        let s = gba_emu::gba_take_audio(&mut gba);
        all.extend_from_slice(&s);
        let _ = n;
    }
    // write wav
    let sr = 32768u32;
    let data_sz = all.len() as u32 * 2;
    let mut f = fs::File::create(out).unwrap();
    f.write_all(b"RIFF").unwrap();
    f.write_all(&(36+data_sz).to_le_bytes()).unwrap();
    f.write_all(b"WAVEfmt ").unwrap();
    f.write_all(&16u32.to_le_bytes()).unwrap();
    f.write_all(&1u16.to_le_bytes()).unwrap();
    f.write_all(&2u16.to_le_bytes()).unwrap();
    f.write_all(&sr.to_le_bytes()).unwrap();
    f.write_all(&(sr*4).to_le_bytes()).unwrap();
    f.write_all(&4u16.to_le_bytes()).unwrap();
    f.write_all(&16u16.to_le_bytes()).unwrap();
    f.write_all(b"data").unwrap();
    f.write_all(&data_sz.to_le_bytes()).unwrap();
    for s in all { f.write_all(&s.to_le_bytes()).unwrap(); }
    eprintln!("wrote {} samples", data_sz/4);
}
