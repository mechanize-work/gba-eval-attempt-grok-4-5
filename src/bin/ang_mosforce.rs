fn peq(a: &[u32], b: &[u8]) -> f64 {
    let n=a.len().min(b.len()/4); let mut eq=0usize;
    for i in 0..n {
        let r=b[i*4] as u32|((b[i*4+1] as u32)<<8)|((b[i*4+2] as u32)<<16)|((b[i*4+3] as u32)<<24);
        if a[i]==r {eq+=1;}
    }
    eq as f64/n as f64
}
fn run(label:&str, mos_override: Option<u16>, clear_mos_bits: bool) {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    let events: Vec<(u32,u16)> = vec![
        (150,0x008),(170,0x000),(250,0x001),(270,0x000),(350,0x001),(370,0x000),
        (450,0x001),(470,0x000),(550,0x001),(570,0x000),(650,0x001),(670,0x000),
    ];
    let mut ei=0usize;
    let r = std::fs::read(".framedumps/ang_rechk2/frame_00691.rgba").unwrap();
    for f in 0..=691u32 {
        while ei < events.len() && events[ei].0 == f {
            gba_emu::gba_set_keys(&mut h, events[ei].1 as u32); ei+=1;
        }
        if f == 691 {
            if let Some(m) = mos_override {
                h.0.bus.ppu.mosaic = m;
            }
            if clear_mos_bits {
                for i in 0..4 {
                    h.0.bus.ppu.bgcnt[i] &= !0x40;
                }
            }
            println!("{} pre: MOS={:04X} BLDCNT={:04X} BLDALPHA={:04X} BLDY={:04X} DISPCNT={:04X}",
                label, h.0.bus.ppu.mosaic, h.0.bus.read_io16_raw_pub(0x50),
                h.0.bus.read_io16_raw_pub(0x52), h.0.bus.read_io16_raw_pub(0x54),
                h.0.bus.ppu.dispcnt);
        }
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f == 691 {
            // force may be overwritten mid-frame - also set after? too late for render
            println!("{} peq={:.6} MOS_after={:04X}", label, peq(gba_emu::gba_framebuffer(&h), &r), h.0.bus.ppu.mosaic);
        }
    }
}
fn main() {
    run("normal", None, false);
    run("mos=0", Some(0), false);
    run("mos=00FF", Some(0x00FF), false);
    run("mos=00EE", Some(0x00EE), false);
    run("no bg mos bits", None, true);
    run("mos=0077", Some(0x0077), false);
    run("mos=00EF", Some(0x00EF), false);
    run("mos=00FE", Some(0x00FE), false);
}
