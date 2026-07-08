//! Native harness: run N frames with optional replay, dump PPMs.

use std::env;
use std::fs;
use std::io::Write;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: compare <rom> <frames> [out_dir] [--replay file]");
        std::process::exit(1);
    }
    let rom_path = &args[1];
    let frames: u32 = args[2].parse().unwrap_or(1);
    let out = args.get(3).map(|s| s.as_str()).unwrap_or("/tmp/emu_out");
    let mut replay_path = None;
    let mut i = 4;
    while i < args.len() {
        if args[i] == "--replay" && i + 1 < args.len() {
            replay_path = Some(args[i + 1].clone());
            i += 2;
        } else {
            i += 1;
        }
    }
    fs::create_dir_all(out).ok();

    let mut events: Vec<(u32, u32)> = Vec::new();
    if let Some(rp) = replay_path {
        for line in fs::read_to_string(rp).unwrap().lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') { continue; }
            let mut sp = line.split_whitespace();
            let f: u32 = sp.next().unwrap().parse().unwrap();
            let k = sp.next().unwrap();
            let k = u32::from_str_radix(k.trim_start_matches("0x"), 16).unwrap();
            events.push((f, k));
        }
        events.sort_by_key(|e| e.0);
    }

    let rom = fs::read(rom_path).expect("rom");
    let mut gba = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut gba, &rom);

    let mut ei = 0usize;
    let mut keys = 0u32;
    for f in 0..frames {
        while ei < events.len() && events[ei].0 == f {
            keys = events[ei].1;
            ei += 1;
        }
        gba_emu::gba_set_keys(&mut gba, keys);
        gba_emu::gba_run_frame(&mut gba);
        let fb = gba_emu::gba_framebuffer(&gba);
        let path = format!("{}/frame_{:05}.ppm", out, f);
        write_ppm(&path, fb);
        if f % 60 == 0 || f + 1 == frames {
            eprintln!("frame {} done keys={:03x}", f, keys);
        }
    }
    eprintln!("audio pairs last frame: {}", gba_emu::gba_audio_pairs(&gba));
}

fn write_ppm(path: &str, fb: &[u32]) {
    let mut f = fs::File::create(path).unwrap();
    write!(f, "P6\n240 160\n255\n").unwrap();
    let mut buf = Vec::with_capacity(240 * 160 * 3);
    for &px in fb {
        buf.push((px & 0xFF) as u8);
        buf.push(((px >> 8) & 0xFF) as u8);
        buf.push(((px >> 16) & 0xFF) as u8);
    }
    f.write_all(&buf).unwrap();
}
