//! GBA system: CPU + bus + frame runner.

use crate::bus::{Bus, CYCLES_PER_SCANLINE, HBLANK_START, TOTAL_LINES, VISIBLE_LINES};
use crate::cpu::Cpu;


pub struct Gba {
    pub cpu: Cpu,
    pub bus: Bus,
    pub audio_out: Vec<i16>,
    pub audio_pairs: usize,
}

impl Gba {
    pub fn new() -> Self {
        Self {
            cpu: Cpu::new(),
            bus: Bus::new(),
            audio_out: Vec::with_capacity(2048),
            audio_pairs: 0,
        }
    }

    pub fn load_rom(&mut self, data: &[u8]) {
        self.bus.load_rom(data);
        self.reset();
    }

    pub fn reset(&mut self) {
        self.bus.soft_reset_io();
        self.cpu.reset();
        // r15 = next fetch = 0 (ARM reset vector)
        self.cpu.r[15] = 0;
        self.cpu.cpsr = crate::cpu::MODE_SYS | (1 << 7) | (1 << 6); // SYS, I, F
        self.audio_out.clear();
        self.audio_pairs = 0;
        self.bus.ppu.latch_affine_at_vblank_end();
    }

    pub fn set_keys(&mut self, keys: u32) {
        self.bus.set_keys_active_high(keys);
    }

    pub fn run_frame(&mut self) {
        // Drain previous audio into sticky buffer only if not yet drained
        // Start of frame: reload affine
        self.bus.ppu.latch_affine_at_vblank_end();
        self.bus.ppu.set_vblank(false);

        for line in 0..TOTAL_LINES {
            self.bus.ppu.vcount = line;
            self.bus.ppu.set_hblank(false);

            // V-counter match IRQ
            let lyc = (self.bus.ppu.dispstat_w >> 8) as u16;
            if line == lyc && self.bus.ppu.dispstat_w & 0x20 != 0 {
                self.bus.request_irq(1 << 2);
            }

            // VBlank start at line 160
            if line == VISIBLE_LINES {
                self.bus.ppu.set_vblank(true);
                if self.bus.ppu.dispstat_w & 0x08 != 0 {
                    self.bus.request_irq(1 << 0);
                }
                self.bus.dma_on_vblank();
            }

            // Run most of hdraw, then render (approx: full line with regs at end of draw)
            let hdraw = HBLANK_START;
            // Split: run until near end of visible dots, render, finish to hblank
            let draw_cycles = 960u32; // 240*4
            if draw_cycles < hdraw {
                self.run_cycles(draw_cycles);
                self.render_line(line);
                self.run_cycles(hdraw - draw_cycles);
            } else {
                self.run_cycles(hdraw);
                self.render_line(line);
            }

            // HBlank
            self.bus.ppu.set_hblank(true);
            if self.bus.ppu.dispstat_w & 0x10 != 0 {
                self.bus.request_irq(1 << 1);
            }
            self.bus.dma_on_hblank();

            let hblank_cycles = CYCLES_PER_SCANLINE - hdraw;
            self.run_cycles(hblank_cycles);
        }

        // Collect audio samples produced this frame
        let (samples, n) = self.bus.apu.take_samples();
        self.audio_out = samples;
        self.audio_pairs = n;
    }

    fn render_line(&mut self, line: u16) {
        if line < VISIBLE_LINES {
            // Safe split via raw parts
            let vram_ptr = self.bus.vram.as_ptr();
            let pal_ptr = self.bus.palette.as_ptr();
            let oam_ptr = self.bus.oam.as_ptr();
            let vram_len = self.bus.vram.len();
            let pal_len = self.bus.palette.len();
            let oam_len = self.bus.oam.len();
            // SAFETY: ppu only reads these buffers, doesn't alias mutably with them
            let vram = unsafe { std::slice::from_raw_parts(vram_ptr, vram_len) };
            let palette = unsafe { std::slice::from_raw_parts(pal_ptr, pal_len) };
            let oam = unsafe { std::slice::from_raw_parts(oam_ptr, oam_len) };
            self.bus.ppu.render_scanline(line, vram, palette, oam);
        }
    }

    fn run_cycles(&mut self, cycles: u32) {
        let mut left = cycles as i32;
        while left > 0 {
            // HALT: CPU paused until (IE & IF) != 0. Advance in small slices so
            // timers/APU/FIFO keep ticking and can raise IRQs mid-halt.
            if self.cpu.halted || self.bus.halt {
                if (self.bus.ie & self.bus.if_) != 0 {
                    // Any selected IRQ pending ends Halt (even if CPSR.I set)
                    self.cpu.halted = false;
                    self.bus.halt = false;
                } else {
                    // Smaller slices when a sound FIFO timer is running so
                    // DirectSound pops stay tightly paced with the sample clock.
                    let fifo_tm = (self.bus.tm_ctrl[0] & 0x80 != 0)
                        || (self.bus.tm_ctrl[1] & 0x80 != 0);
                    let step = left.min(if fifo_tm { 4 } else { 64 }) as u32;
                    self.bus.advance_wall_cycles(step);
                    self.bus.tick_timers(step);
                    self.bus.apu.tick(step);
                    self.bus.check_fifo_dma();
                    let _ = self.bus.take_dma_cycles();
                    left -= step as i32;
                    continue;
                }
            }

            // Check IRQ before instruction
            if self.bus.irq_pending() && self.cpu.cpsr & (1 << 7) == 0 {
                self.cpu.check_irq(&self.bus);
            }

            let c = self.cpu.step(&mut self.bus);
            let dma_c = self.bus.take_dma_cycles();
            let c = (c + dma_c).max(1);
            self.bus.tick_timers(c);
            self.bus.apu.tick(c);
            self.bus.check_fifo_dma();
            let dma_c2 = self.bus.take_dma_cycles();
            // Propagate halt from SWI/HALTCNT
            if self.bus.halt {
                self.cpu.halted = true;
            }
            // Keypad IRQ
            self.poll_keypad_irq();
            left -= (c + dma_c2) as i32;
        }
    }

    fn poll_keypad_irq(&mut self) {
        let keycnt = self.bus.read_io16_raw_pub(0x132);
        if keycnt & 0x4000 == 0 {
            self.bus.key_irq_state = false;
            return;
        }
        let mask = keycnt & 0x3FF;
        let pressed = (!self.bus.keys) & 0x3FF; // active-high pressed
        let cond = if keycnt & 0x8000 != 0 {
            // AND: all selected pressed
            mask != 0 && (pressed & mask) == mask
        } else {
            // OR: any selected pressed
            (pressed & mask) != 0
        };
        // Edge-trigger: fire once when condition becomes true
        if cond && !self.bus.key_irq_state {
            self.bus.request_irq(1 << 12);
        }
        self.bus.key_irq_state = cond;
    }

    pub fn framebuffer(&self) -> &[u32] {
        &self.bus.ppu.framebuffer
    }

    pub fn audio_buffer(&self) -> &[i16] {
        &self.audio_out
    }

    pub fn audio_samples(&mut self) -> i32 {
        let n = self.audio_pairs as i32;
        self.audio_pairs = 0;
        n
    }

    pub fn audio_rate(&self) -> i32 {
        self.bus.apu.sample_rate_hz()
    }
}
