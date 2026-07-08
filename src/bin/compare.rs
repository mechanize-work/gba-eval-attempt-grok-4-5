//! Native harness: run N frames and dump PPMs + basic stats.

use gba_emu::*;
use std::env;
use std::fs;
use std::io::Write;
use std::path::Path;

// Re-export internals via a thin public API in lib
// We'll use the same path as tests by making Gba public.

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: compare <rom> <frames> [out_dir]");
        std::process::exit(1);
    }
    let rom_path = &args[1];
    let frames: u32 = args[2].parse().unwrap_or(1);
    let out = args.get(3).map(|s| s.as_str()).unwrap_or("/tmp/emu_out");
    fs::create_dir_all(out).ok();

    let rom = fs::read(rom_path).expect("rom");
    let mut gba = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut gba, &rom);

    for f in 0..frames {
        gba_emu::gba_run_frame(&mut gba);
        let fb = gba_emu::gba_framebuffer(&gba);
        let path = format!("{}/frame_{:05}.ppm", out, f);
        write_ppm(&path, fb);
        if f % 60 == 0 || f + 1 == frames {
            eprintln!("frame {} done", f);
        }
    }
    let samples = gba_emu::gba_audio_pairs(&gba);
    eprintln!("audio pairs last frame: {}", samples);
}

fn write_ppm(path: &str, fb: &[u32]) {
    let mut f = fs::File::create(path).unwrap();
    write!(f, "P6\n240 160\n255\n").unwrap();
    let mut buf = Vec::with_capacity(240 * 160 * 3);
    for &px in fb {
        // 0xAABBGGRR
        buf.push((px & 0xFF) as u8);
        buf.push(((px >> 8) & 0xFF) as u8);
        buf.push(((px >> 16) & 0xFF) as u8);
    }
    f.write_all(&buf).unwrap();
    let _ = Path::new(path);
}
