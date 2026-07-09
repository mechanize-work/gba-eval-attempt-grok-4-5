fn load_wav_i16(path: &str) -> Vec<i16> {
    let d = std::fs::read(path).unwrap();
    // find "data" chunk
    let mut i=12;
    while i+8 < d.len() {
        let id = &d[i..i+4];
        let sz = u32::from_le_bytes(d[i+4..i+8].try_into().unwrap()) as usize;
        if id == b"data" {
            let raw = &d[i+8..i+8+sz];
            return raw.chunks_exact(2).map(|c| i16::from_le_bytes([c[0],c[1]])).collect();
        }
        i += 8 + sz + (sz%2);
    }
    // raw i16?
    d.chunks_exact(2).map(|c| i16::from_le_bytes([c[0],c[1]])).collect()
}
fn corr(a: &[i16], b: &[i16]) -> f64 {
    let n = a.len().min(b.len());
    if n==0 { return 0.0; }
    let mut dot=0.0; let mut na=0.0; let mut nb=0.0;
    for i in 0..n {
        let x=a[i] as f64; let y=b[i] as f64;
        dot+=x*y; na+=x*x; nb+=y*y;
    }
    if na==0.0 || nb==0.0 { return 0.0; }
    dot / (na.sqrt()*nb.sqrt())
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let a = load_wav_i16(&args[1]);
    let b = load_wav_i16(&args[2]);
    println!("len a={} b={}", a.len(), b.len());
    let n = a.len().min(b.len());
    println!("full corr={:.6}", corr(&a[..n], &b[..n]));
    // per 1024-sample blocks
    let bs=2048;
    for i in 0..(n/bs) {
        let c = corr(&a[i*bs..(i+1)*bs], &b[i*bs..(i+1)*bs]);
        if c < 0.95 || i%20==0 {
            println!("block {} corr={:.4}", i, c);
        }
    }
}
