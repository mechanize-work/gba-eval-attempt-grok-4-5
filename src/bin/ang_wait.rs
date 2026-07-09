fn main() {
    let rom = std::fs::read("dev-roms/anguna.gba").unwrap();
    let mut h = gba_emu::create_gba();
    gba_emu::gba_load_rom(&mut h, &rom);
    for f in 0..120u32 {
        if f == 60 { gba_emu::gba_set_keys(&mut h, 0x008); }
        if f == 64 { gba_emu::gba_set_keys(&mut h, 0); }
        let c0 = h.0.bus.cycles;
        let halt_pre = h.0.bus.halt;
        gba_emu::gba_run_frame(&mut h);
        let _ = gba_emu::gba_take_audio(&mut h);
        if f >= 55 && f <= 100 {
            println!(
                "f{} cyc={} halt_end={} ime={} ie={:04X} if={:04X} pc={:08X} dispcnt={:04X}",
                f, h.0.bus.cycles-c0, h.0.bus.halt as u8, h.0.bus.ime as u8,
                h.0.bus.ie, h.0.bus.if_, h.0.cpu.r[15], h.0.bus.ppu.dispcnt
            );
        }
        let _ = halt_pre;
    }
}
