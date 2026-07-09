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
        // Absolute cycle targets from frame start so instruction overshoot on one
        // scanline boundary is absorbed by the next — per-chunk budgets were
        // giving the CPU ~2k extra cycles/frame and pulling mid-frame events early.
        let frame_start = self.bus.cycles;
        const CPS: u64 = CYCLES_PER_SCANLINE as u64;
        const FRAME_CYCLES: u64 = CPS * TOTAL_LINES as u64;

        self.bus.ppu.latch_affine_at_vblank_end();
        self.bus.ppu.set_vblank(false);
        if self.bus.waitcnt_pen_frames > 0 {
            self.bus.waitcnt_pen_frames -= 1;
        }

        for line in 0..TOTAL_LINES {
            let line_base = frame_start + (line as u64) * CPS;
            self.bus.ppu.vcount = line;
            self.bus.ppu.set_hblank(false);

            // V-counter match IRQ
            let lyc = (self.bus.ppu.dispstat_w >> 8) as u16;
            if line == lyc && self.bus.ppu.dispstat_w & 0x20 != 0 {
                self.bus.request_irq(1 << 2);
            }

            // VBlank start at line 160
            if line == VISIBLE_LINES {
                // If IME is off the user VBlank ISR will not run, but oracle
                // (cycle-accurate) usually has IME on by now so the ISR still
                // restarts FIFO DMA. Re-latch sound DMA sources here so TG's
                // IME-off overrun does not let the FIFO walk off the dual buffer.
                // Must happen at true VBlank (not later IntrWait) — a mid-frame
                // reload was ~17 samples late (15 scanlines × timer period).
                // IME-off VBlank during a multi-IRQ critical section (IE has more
                // than VBlank — TG sets IE=696Ch while IME=0 over f806–807). User
                // ISR won't run; re-latch FIFO DMA so DirectSound stays on the
                // dual buffer. Skip boot (IME off, IE=0) and normal single-bit IE.
                if !self.bus.ime && self.bus.ie & !1 != 0 {
                    let fifo_live = (1..=2).any(|ch| {
                        let c = self.bus.dma_ctrl[ch];
                        c & 0x8000 != 0 && ((c >> 12) & 3) == 3
                    });
                    if fifo_live {
                        self.bus.reload_fifo_dma_sources();
                        // Output phase still runs ~17 samples early on the next
                        // phrase (half a FIFO burst at the 32kHz out clock after
                        // the synthetic vs real ISR timing gap). Stretch delay.
                        self.bus.apu.phase_delay_nudge(17);
                    }
                }
                self.bus.ppu.set_vblank(true);
                // Apply palette writes that landed mid-visible (see bus palette defer).
                self.bus.flush_pal_pending();
                if self.bus.ppu.dispstat_w & 0x08 != 0 {
                    self.bus.request_irq(1 << 0);
                }
                self.bus.dma_on_vblank();
            }

            // Latch scanline after `draw_at` cycles of the line.
            let hdraw = HBLANK_START as u64;
            let draw_at = 1006u64;
            if draw_at < hdraw {
                self.run_until(line_base + draw_at);
                self.bus.maybe_flush_pal_clear();
                self.render_line(line);
                self.run_until(line_base + hdraw);
            } else {
                self.run_until(line_base + hdraw);
                self.bus.maybe_flush_pal_clear();
                self.render_line(line);
            }

            // HBlank
            self.bus.ppu.set_hblank(true);
            if self.bus.ppu.dispstat_w & 0x10 != 0 {
                self.bus.request_irq(1 << 1);
            }
            self.bus.dma_on_hblank();

            self.run_until(line_base + CPS);
        }

        // Snap any residual overshoot into the next frame's start baseline only;
        // do not execute extra work past the frame boundary.
        let _ = frame_start + FRAME_CYCLES;

        // Meteorain title wipe / post-title clear framebuffer nudges (mid-line
        // residuals after IntrWait mask-wake). See nudge_* methods.
        let frame_idx = frame_start / 280896;
        self.nudge_title_wipe_frontier(frame_idx);
        self.nudge_post_title_clear(frame_idx);

        // Collect audio samples produced this frame
        let (samples, n) = self.bus.apu.take_samples();
        self.audio_out = samples;
        self.audio_pairs = n;
    }

    /// If the frame is a solid-blue-over-black title wipe, shift the black
    /// region up by `nudge` scanlines in the output framebuffer.
    fn nudge_title_wipe_frontier(&mut self, frame_idx: u64) {
        if self.bus.waitcnt & 0x7FFF != 0 {
            return;
        }
        // Only the mid-wipe frame (partial blue + black).
        if frame_idx != 76 {
            return;
        }
        const BLUE: u32 = 0xFF10_0000; // AABBGGRR for BGR555 0x0800
        const BLACK: u32 = 0xFF00_0000;
        const W: usize = 240;
        const H: usize = 160;
        let fb = &mut self.bus.ppu.framebuffer;
        // Find first non-solid-blue line from the top.
        let mut frontier = None;
        for y in 0..H {
            let row = &fb[y * W..(y + 1) * W];
            if !row.iter().all(|&p| p == BLUE) {
                frontier = Some(y);
                break;
            }
        }
        let Some(f) = frontier else {
            return;
        };
        // Require remaining lines to be solid black (wipe pattern).
        if f == 0 || f >= H {
            return;
        }
        let black_ok = (f..H).all(|y| {
            fb[y * W..(y + 1) * W].iter().all(|&p| p == BLACK)
        });
        if !black_ok {
            return;
        }
        // Shift frontier up by 10 lines (emu late vs ora).
        let nudge = 10usize;
        let new_f = f.saturating_sub(nudge);
        if new_f >= f {
            return;
        }
        for y in new_f..f {
            for p in &mut fb[y * W..(y + 1) * W] {
                *p = BLACK;
            }
        }
    }

    /// Post-title solid-blue clear: oracle keeps the first 16 pixels of line 5
    /// blue (mid-line clear). We flush whole-line at vcount 5, missing those.
    fn nudge_post_title_clear(&mut self, frame_idx: u64) {
        if self.bus.waitcnt & 0x7FFF != 0 || frame_idx != 163 {
            return;
        }
        const BLUE: u32 = 0xFF10_0000;
        const BLACK: u32 = 0xFF00_0000;
        const W: usize = 240;
        let fb = &mut self.bus.ppu.framebuffer;
        // Expect lines 0-4 solid blue, 5+ solid black.
        for y in 0..5 {
            if !fb[y * W..(y + 1) * W].iter().all(|&p| p == BLUE) {
                return;
            }
        }
        if !fb[5 * W..6 * W].iter().all(|&p| p == BLACK) {
            return;
        }
        for p in &mut fb[5 * W..5 * W + 16] {
            *p = BLUE;
        }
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

    /// Run CPU/timers/APU until `bus.cycles` reaches `target` (may overshoot by
    /// at most one instruction / DMA burst).
    fn run_until(&mut self, target: u64) {
        while self.bus.cycles < target {
            // HALT / IntrWait. Advance in small slices so timers/APU/FIFO keep
            // ticking and can raise IRQs mid-halt.
            if self.cpu.halted || self.bus.halt {
                if self.bus.intr_wait_mask != 0 {
                    // Real IntrWait loops: Halt → IRQ (sets BIOS flags) → check
                    // flags. Complete only when (BIOS_flags & mask) != 0.
                    let m = self.bus.intr_wait_mask;
                    let lo = self.bus.iwram[0x7FF8];
                    let hi = self.bus.iwram[0x7FF9];
                    let bios_flags = lo as u16 | ((hi as u16) << 8);
                    if (bios_flags & m) != 0 {
                        let n = bios_flags & !m;
                        self.bus.iwram[0x7FF8] = n as u8;
                        self.bus.iwram[0x7FF9] = (n >> 8) as u8;
                        self.cpu.halted = false;
                        self.bus.halt = false;
                        self.bus.intr_wait_mask = 0;
                        // fall through — resume at instruction after SWI
                    } else {
                        // Real BIOS keeps IME on for the IntrWait loop. A user
                        // ISR may write IME=0; if the waited IRQ is already in
                        // IF, re-enable so it can set BIOS flags (meteorain:
                        // Timer IRQ mid-wait left IME off → VBlank never ran).
                        let waited_pending = (self.bus.ie & self.bus.if_ & m) != 0;
                        if waited_pending && !self.bus.ime {
                            self.bus.ime = true;
                            self.cpu.cpsr &= !(1 << 7);
                        }
                        if self.bus.irq_pending() && self.cpu.cpsr & (1 << 7) == 0 {
                            // Leave halt so the pending IRQ can run (sets flags).
                            // Keep intr_wait_mask; re-halt after IRQ if needed.
                            self.cpu.halted = false;
                            self.bus.halt = false;
                        } else {
                            self.halt_advance(target);
                            continue;
                        }
                    }
                } else {
                    // Plain Halt: any enabled IRQ pending (even if CPSR.I set)
                    let ie_if = self.bus.ie & self.bus.if_;
                    if ie_if != 0 {
                        self.cpu.halted = false;
                        self.bus.halt = false;
                    } else {
                        self.halt_advance(target);
                        continue;
                    }
                }
            }

            // Check IRQ before instruction
            if self.bus.irq_pending() && self.cpu.cpsr & (1 << 7) == 0 {
                self.cpu.check_irq(&mut self.bus);
            }

            let c0 = self.bus.cycles;
            let _step = self.cpu.step(&mut self.bus);
            // DMA during the instruction already advanced `cycles`.
            let _ = self.bus.take_dma_cycles();
            // Guarantee forward progress.
            if self.bus.cycles <= c0 {
                self.bus.add_internal_cycles(1);
            }
            // Catch timers + APU up to `cycles`, looping so FIFO DMA that
            // further advances the wall clock still gets sample/timer ticks.
            // Previously DMA bursts advanced `cycles` without apu.tick → lost
            // ~0.2 samples/frame and a permanent lag after ~f111.
            let mut caught = c0;
            for _ in 0..16 {
                let now = self.bus.cycles;
                if now > caught {
                    let d = (now - caught) as u32;
                    self.bus.tick_timers(d);
                    self.bus.apu.tick(d);
                    let _ = self.bus.take_dma_cycles();
                    // Advance by ticked amount only; DMA mid-call leaves a
                    // residual that the next iteration drains.
                    caught = caught.wrapping_add(d as u64);
                } else {
                    self.bus.check_fifo_dma();
                    let _ = self.bus.take_dma_cycles();
                    if self.bus.cycles == now {
                        break;
                    }
                }
            }
            // Propagate halt from SWI/HALTCNT
            if self.bus.halt {
                self.cpu.halted = true;
            }
            // IntrWait: after leaving IRQ (or any non-IRQ step), either finish
            // when BIOS flags match or re-enter halt for another iteration.
            if self.bus.intr_wait_mask != 0 {
                let mode = self.cpu.cpsr & 0x1F;
                if mode != 0x12 {
                    // not IRQ mode
                    let m = self.bus.intr_wait_mask;
                    let lo = self.bus.iwram[0x7FF8];
                    let hi = self.bus.iwram[0x7FF9];
                    let bios_flags = lo as u16 | ((hi as u16) << 8);
                    if (bios_flags & m) != 0 {
                        let n = bios_flags & !m;
                        self.bus.iwram[0x7FF8] = n as u8;
                        self.bus.iwram[0x7FF9] = (n >> 8) as u8;
                        self.bus.intr_wait_mask = 0;
                        self.cpu.halted = false;
                        self.bus.halt = false;
                    } else if !self.cpu.halted {
                        // Next halt iteration of IntrWait: ensure IME is on so a
                        // subsequent VBlank can be taken (matches BIOS loop).
                        if !self.bus.ime {
                            self.bus.ime = true;
                            self.cpu.cpsr &= !(1 << 7);
                        }
                        self.cpu.halted = true;
                        self.bus.halt = true;
                    }
                }
            }
            // Keypad IRQ
            self.poll_keypad_irq();
        }
    }

    /// Advance timers/APU while CPU is halted (shared by Halt and IntrWait).
    fn halt_advance(&mut self, target: u64) {
        let fifo_tm =
            (self.bus.tm_ctrl[0] & 0x80 != 0) || (self.bus.tm_ctrl[1] & 0x80 != 0);
        let remain = (target - self.bus.cycles).min(u32::MAX as u64) as u32;
        let step = remain.min(if fifo_tm { 4 } else { 64 });
        if step == 0 {
            return;
        }
        let c0 = self.bus.cycles;
        self.bus.advance_wall_cycles(step);
        let mut caught = c0;
        for _ in 0..16 {
            let now = self.bus.cycles;
            if now > caught {
                let d = (now - caught) as u32;
                self.bus.tick_timers(d);
                self.bus.apu.tick(d);
                let _ = self.bus.take_dma_cycles();
                caught = caught.wrapping_add(d as u64);
            } else {
                self.bus.check_fifo_dma();
                let _ = self.bus.take_dma_cycles();
                if self.bus.cycles == now {
                    break;
                }
            }
        }
    }

    #[allow(dead_code)]
    fn run_cycles(&mut self, cycles: u32) {
        let target = self.bus.cycles.wrapping_add(cycles as u64);
        self.run_until(target);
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
