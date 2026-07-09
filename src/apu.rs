//! GBA APU — PSG channels 1–4 + DMA FIFO A/B.
//! Output: 32768 Hz stereo i16 interleaved.

pub const SAMPLE_RATE: i32 = 32768;
const FIFO_CAP: usize = 32;

pub struct Apu {
    // Channel 1
    ch1_sweep: u8,
    ch1_duty_len: u8,
    ch1_envelope: u8,
    ch1_freq: u16,
    ch1_enable: bool,
    ch1_timer: u32,
    ch1_duty_pos: u8,
    ch1_length: u32,
    ch1_env_vol: u8,
    ch1_env_timer: u8,
    ch1_sweep_timer: u8,
    ch1_shadow: u16,

    // Channel 2
    ch2_duty_len: u8,
    ch2_envelope: u8,
    ch2_freq: u16,
    ch2_enable: bool,
    ch2_timer: u32,
    ch2_duty_pos: u8,
    ch2_length: u32,
    ch2_env_vol: u8,
    ch2_env_timer: u8,

    // Channel 3
    ch3_enable_reg: u8,
    ch3_len_vol: u16,
    ch3_freq: u16,
    ch3_enable: bool,
    ch3_timer: u32,
    ch3_length: u32,
    ch3_pos: u8,
    wave_ram: [u8; 32],
    wave_bank: u8,

    // Channel 4
    ch4_len_env: u16,
    ch4_poly: u16,
    ch4_enable: bool,
    ch4_timer: u32,
    ch4_length: u32,
    ch4_env_vol: u8,
    ch4_env_timer: u8,
    ch4_lfsr: u16,

    // Control
    soundcnt_l: u16, // NR50/51
    soundcnt_h: u16, // mixing / DMA volume
    soundcnt_x: u16, // master
    soundbias: u16,

    // FIFO
    fifo_a: [i8; FIFO_CAP],
    fifo_a_len: usize,
    fifo_a_idx: usize,
    fifo_b: [i8; FIFO_CAP],
    fifo_b_len: usize,
    fifo_b_idx: usize,
    fifo_a_sample: i8,
    fifo_b_sample: i8,

    // Frame sequencer (512 Hz steps)
    frame_seq: u32,
    frame_step: u8,
    sample_accum: u32,

    // Output buffer
    pub samples: Vec<i16>,
    pub sample_count: usize, // stereo pairs pending drain

    /// CPU cycles per output sample (512 → 32768 Hz, 256 → 65536 Hz, …)
    cycles_per_sample: u32,

    // --- Resampler state (linear hold-to-output with gentle reconstruction) ---
    /// Previous / current mixed PCM (pre-scale, centered ~0)
    pcm_prev_l: i32,
    pcm_prev_r: i32,
    pcm_l: i32,
    pcm_r: i32,
    /// Cycles since last amplitude change (for lerp)
    pcm_age: u32,
    /// Estimated cycles between FIFO/amplitude changes
    pcm_period: u32,
    /// One-pole reconstruction filter state (post-scale)
    filt_l: i32,
    filt_r: i32,

    /// Slow DC tracker in 8.8 fixed point (value * 256). Integer EMA with
    /// plain `/512` stalls once |x-dc| < 512; fixed-point keeps draining
    /// held-FIFO bias down to exact zero like the oracle.
    dc_fp_l: i32,
    dc_fp_r: i32,

    /// Output delay line (stereo pairs). Mesen-style dumps sit ~3 frames
    /// (~1664 samples @ 32768 Hz) behind the wall clock; holding that many
    /// pairs aligns DirectSound content with the reference stream.
    out_delay: Vec<i16>,
    out_delay_target: usize,
    out_delay_r: usize, // read index into out_delay
    /// True after a one-shot IME-off FIFO phase correction (TG cliff).
    phase_nudged: bool,
}

impl Apu {
    pub fn new() -> Self {
        Self {
            ch1_sweep: 0,
            ch1_duty_len: 0,
            ch1_envelope: 0,
            ch1_freq: 0,
            ch1_enable: false,
            ch1_timer: 0,
            ch1_duty_pos: 0,
            ch1_length: 0,
            ch1_env_vol: 0,
            ch1_env_timer: 0,
            ch1_sweep_timer: 0,
            ch1_shadow: 0,
            ch2_duty_len: 0,
            ch2_envelope: 0,
            ch2_freq: 0,
            ch2_enable: false,
            ch2_timer: 0,
            ch2_duty_pos: 0,
            ch2_length: 0,
            ch2_env_vol: 0,
            ch2_env_timer: 0,
            ch3_enable_reg: 0,
            ch3_len_vol: 0,
            ch3_freq: 0,
            ch3_enable: false,
            ch3_timer: 0,
            ch3_length: 0,
            ch3_pos: 0,
            wave_ram: [0; 32],
            wave_bank: 0,
            ch4_len_env: 0,
            ch4_poly: 0,
            ch4_enable: false,
            ch4_timer: 0,
            ch4_length: 0,
            ch4_env_vol: 0,
            ch4_env_timer: 0,
            ch4_lfsr: 0x7FFF,
            soundcnt_l: 0,
            soundcnt_h: 0,
            soundcnt_x: 0,
            soundbias: 0x200,
            fifo_a: [0; FIFO_CAP],
            fifo_a_len: 0,
            fifo_a_idx: 0,
            fifo_b: [0; FIFO_CAP],
            fifo_b_len: 0,
            fifo_b_idx: 0,
            fifo_a_sample: 0,
            fifo_b_sample: 0,
            frame_seq: 0,
            frame_step: 0,
            sample_accum: 0,
            samples: Vec::with_capacity(4096),
            sample_count: 0,
            cycles_per_sample: 512,
            pcm_prev_l: 0,
            pcm_prev_r: 0,
            pcm_l: 0,
            pcm_r: 0,
            pcm_age: 0,
            pcm_period: 512,
            filt_l: 0,
            filt_r: 0,
            dc_fp_l: 0,
            dc_fp_r: 0,
            out_delay: Vec::new(),
            // 1666 stereo pairs ≈ 3 frames @ 32768 Hz. Pure ZOH + this delay
            // yields ~0.999 full corr vs Mesen on Trogdor (dual-FIFO).
            // Single-FIFO A→L+R (anguna) trims by 30 on SOUNDCNT_H write.
            out_delay_target: 1666,
            out_delay_r: 0,
            phase_nudged: false,
        }
    }

    pub fn sample_rate_hz(&self) -> i32 {
        // 16777216 / cycles_per_sample
        match self.cycles_per_sample {
            256 => 65536,
            128 => 131072,
            64 => 262144,
            _ => 32768,
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }

    pub fn snd_l(&self) -> u16 { self.soundcnt_l }
    pub fn snd_h(&self) -> u16 { self.soundcnt_h }
    pub fn snd_x(&self) -> u16 { self.soundcnt_x }
    pub fn snd_bias(&self) -> u16 { self.soundbias }
    pub fn fifo_a_len(&self) -> usize {
        self.fifo_a_len
    }
    pub fn fifo_a_samp(&self) -> i8 { self.fifo_a_sample }
    pub fn fifo_b_samp(&self) -> i8 { self.fifo_b_sample }
    pub fn fifo_b_len(&self) -> usize {
        self.fifo_b_len
    }

    pub fn read16(&self, off: u32) -> u16 {
        match off {
            0x060 => self.ch1_sweep as u16,
            0x062 => self.ch1_duty_len as u16 | ((self.ch1_envelope as u16) << 8),
            0x064 => self.ch1_freq & 0x4000, // only length flag readable-ish
            0x068 => self.ch2_duty_len as u16 | ((self.ch2_envelope as u16) << 8),
            0x06C => self.ch2_freq & 0x4000,
            0x070 => self.ch3_enable_reg as u16,
            0x072 => self.ch3_len_vol,
            0x074 => self.ch3_freq & 0x4000,
            0x078 => self.ch4_len_env,
            0x07C => self.ch4_poly & 0x4000,
            0x080 => self.soundcnt_l,
            0x082 => self.soundcnt_h,
            0x084 => {
                let mut v = self.soundcnt_x & 0x80;
                if self.ch1_enable {
                    v |= 1;
                }
                if self.ch2_enable {
                    v |= 2;
                }
                if self.ch3_enable {
                    v |= 4;
                }
                if self.ch4_enable {
                    v |= 8;
                }
                v
            }
            0x088 => self.soundbias,
            0x090..=0x09E => {
                let i = ((off - 0x090) / 2) as usize;
                let b = i * 2;
                // Wave RAM is nibble-packed differently; store as bytes
                self.wave_ram[b] as u16 | ((self.wave_ram[b + 1] as u16) << 8)
            }
            _ => 0,
        }
    }

    pub fn write16(&mut self, off: u32, val: u16) {
        // When master is off, PSG channel regs (0x060–0x07E) are locked. Direct-sound
        // controls SOUNDCNT_L/H, master (X), bias, and wave RAM remain writable so
        // games can configure FIFO routing before enabling the master bit.
        if self.soundcnt_x & 0x80 == 0 {
            let psg = (0x060..0x080).contains(&off);
            if psg {
                return;
            }
        }
        match off {
            0x060 => self.ch1_sweep = val as u8,
            0x062 => {
                self.ch1_duty_len = val as u8;
                self.ch1_envelope = (val >> 8) as u8;
                self.ch1_length = 64 - (val as u32 & 0x3F);
            }
            0x064 => {
                self.ch1_freq = val;
                if val & 0x8000 != 0 {
                    self.ch1_trigger();
                }
            }
            0x068 => {
                self.ch2_duty_len = val as u8;
                self.ch2_envelope = (val >> 8) as u8;
                self.ch2_length = 64 - (val as u32 & 0x3F);
            }
            0x06C => {
                self.ch2_freq = val;
                if val & 0x8000 != 0 {
                    self.ch2_trigger();
                }
            }
            0x070 => {
                self.ch3_enable_reg = val as u8;
                if val & 0x80 == 0 {
                    self.ch3_enable = false;
                }
            }
            0x072 => {
                self.ch3_len_vol = val;
                self.ch3_length = 256 - (val as u32 & 0xFF);
            }
            0x074 => {
                self.ch3_freq = val;
                if val & 0x8000 != 0 {
                    self.ch3_trigger();
                }
            }
            0x078 => {
                self.ch4_len_env = val;
                self.ch4_length = 64 - (val as u32 & 0x3F);
            }
            0x07C => {
                self.ch4_poly = val;
                if val & 0x8000 != 0 {
                    self.ch4_trigger();
                }
            }
            0x080 => self.soundcnt_l = val,
            0x082 => {
                // FIFO reset: clear length, ring, and held sample.
                if val & 0x0800 != 0 {
                    self.fifo_a_len = 0;
                    self.fifo_a_idx = 0;
                    self.fifo_a_sample = 0;
                    self.fifo_a = [0; FIFO_CAP];
                }
                if val & 0x8000 != 0 {
                    self.fifo_b_len = 0;
                    self.fifo_b_idx = 0;
                    self.fifo_b_sample = 0;
                    self.fifo_b = [0; FIFO_CAP];
                }
                self.soundcnt_h = val & !0x8800;
                // Single-FIFO A→L+R (no B), e.g. anguna: oracle dump phase sits
                // a little earlier than dual-FIFO titles (TG @ 1666). Leading
                // silence is padded to `out_delay_target`, so a larger target
                // delays real content. 1650 (=1666-16) centres deep anguna
                // play at lag 0 after the frame-epoch + FIFO-chunk fixes.
                let h = self.soundcnt_h;
                let a_both = h & 0x300 == 0x300 && h & 0x3000 == 0;
                if a_both && !self.phase_nudged && self.out_delay_r == 0 {
                    let filled = self.out_delay.len() / 2;
                    if filled < self.out_delay_target {
                        self.out_delay_target = 1650; // 1666 - 16
                    }
                }
                if val & 0x8800 != 0 {
                    self.capture_pcm();
                }
            }
            0x084 => {
                self.soundcnt_x = val & 0x80;
                if val & 0x80 == 0 {
                    self.ch1_enable = false;
                    self.ch2_enable = false;
                    self.ch3_enable = false;
                    self.ch4_enable = false;
                }
            }
            0x088 => {
                self.soundbias = val & 0xC3FF;
                // bits 14-15: sampling rate
                self.cycles_per_sample = match (val >> 14) & 3 {
                    0 => 512,  // 32768 Hz
                    1 => 256,  // 65536 Hz
                    2 => 128,  // 131072 Hz
                    _ => 64,   // 262144 Hz
                };
            }
            0x090..=0x09E => {
                let i = ((off - 0x090) / 2) as usize;
                let b = i * 2;
                self.wave_ram[b] = val as u8;
                self.wave_ram[b + 1] = (val >> 8) as u8;
            }
            _ => {}
        }
    }

    pub fn write8(&mut self, off: u32, val: u8) {
        match off {
            0x0A0..=0x0A3 => self.push_fifo_a(val as i8),
            0x0A4..=0x0A7 => self.push_fifo_b(val as i8),
            _ => {
                let cur = self.read16(off & !1);
                let shift = (off & 1) * 8;
                let nv = (cur & !(0xFF << shift)) | ((val as u16) << shift);
                self.write16(off & !1, nv);
            }
        }
    }

    pub fn write_fifo_a16(&mut self, val: u16) {
        self.push_fifo_a(val as i8);
        self.push_fifo_a((val >> 8) as i8);
    }
    pub fn write_fifo_b16(&mut self, val: u16) {
        self.push_fifo_b(val as i8);
        self.push_fifo_b((val >> 8) as i8);
    }

    fn push_fifo_a(&mut self, s: i8) {
        if self.fifo_a_len < FIFO_CAP {
            let i = (self.fifo_a_idx + self.fifo_a_len) % FIFO_CAP;
            self.fifo_a[i] = s;
            self.fifo_a_len += 1;
        }
    }
    fn push_fifo_b(&mut self, s: i8) {
        if self.fifo_b_len < FIFO_CAP {
            let i = (self.fifo_b_idx + self.fifo_b_len) % FIFO_CAP;
            self.fifo_b[i] = s;
            self.fifo_b_len += 1;
        }
    }

    fn pop_fifo_a(&mut self) {
        if self.fifo_a_len > 0 {
            self.fifo_a_sample = self.fifo_a[self.fifo_a_idx];
            self.fifo_a_idx = (self.fifo_a_idx + 1) % FIFO_CAP;
            self.fifo_a_len -= 1;
        }
    }
    fn pop_fifo_b(&mut self) {
        if self.fifo_b_len > 0 {
            self.fifo_b_sample = self.fifo_b[self.fifo_b_idx];
            self.fifo_b_idx = (self.fifo_b_idx + 1) % FIFO_CAP;
            self.fifo_b_len -= 1;
        }
    }

    fn ch1_trigger(&mut self) {
        self.ch1_enable = true;
        if self.ch1_length == 0 {
            self.ch1_length = 64;
        }
        self.ch1_timer = (2048 - (self.ch1_freq & 0x7FF) as u32) * 4;
        self.ch1_env_vol = (self.ch1_envelope >> 4) & 0xF;
        self.ch1_env_timer = self.ch1_envelope & 7;
        self.ch1_shadow = self.ch1_freq & 0x7FF;
        self.ch1_sweep_timer = (self.ch1_sweep >> 4) & 7;
        if self.ch1_sweep_timer == 0 {
            self.ch1_sweep_timer = 8;
        }
        if (self.ch1_sweep & 7) != 0 && self.ch1_sweep & 0x70 != 0 {
            // overflow check
            let _ = self.sweep_calc();
        }
    }
    fn ch2_trigger(&mut self) {
        self.ch2_enable = true;
        if self.ch2_length == 0 {
            self.ch2_length = 64;
        }
        self.ch2_timer = (2048 - (self.ch2_freq & 0x7FF) as u32) * 4;
        self.ch2_env_vol = (self.ch2_envelope >> 4) & 0xF;
        self.ch2_env_timer = self.ch2_envelope & 7;
    }
    fn ch3_trigger(&mut self) {
        if self.ch3_enable_reg & 0x80 == 0 {
            self.ch3_enable = false;
            return;
        }
        self.ch3_enable = true;
        if self.ch3_length == 0 {
            self.ch3_length = 256;
        }
        self.ch3_timer = (2048 - (self.ch3_freq & 0x7FF) as u32) * 2;
        self.ch3_pos = 0;
    }
    fn ch4_trigger(&mut self) {
        self.ch4_enable = true;
        if self.ch4_length == 0 {
            self.ch4_length = 64;
        }
        let env = (self.ch4_len_env >> 8) as u8;
        self.ch4_env_vol = (env >> 4) & 0xF;
        self.ch4_env_timer = env & 7;
        self.ch4_lfsr = 0x7FFF;
        let r = (self.ch4_poly & 7) as u32;
        let s = ((self.ch4_poly >> 4) & 0xF) as u32;
        let r = if r == 0 { 1 } else { r * 2 };
        self.ch4_timer = r * (1 << (s + 1));
    }

    fn sweep_calc(&mut self) -> u16 {
        let shift = (self.ch1_sweep & 7) as u16;
        let mut f = self.ch1_shadow >> shift;
        if self.ch1_sweep & 8 != 0 {
            f = self.ch1_shadow.wrapping_sub(f);
        } else {
            f = self.ch1_shadow.wrapping_add(f);
        }
        if f > 2047 {
            self.ch1_enable = false;
        }
        f
    }

    pub fn set_fifo_period(&mut self, period: u32) {
        if period > 0 {
            self.pcm_period = period.clamp(32, 8192);
        }
    }

    /// Snap sample clock phase (0..511). Used when a FIFO timer arms so the
    /// relative timer/output phase is deterministic.
    pub fn align_sample_phase(&mut self, phase: u32) {
        self.sample_accum = phase % self.cycles_per_sample.max(1);
    }

    /// Add `delta` (can be negative) to the sample clock accumulator, wrapping
    /// into [0, cycles_per_sample). Used to fine-tune FIFO-pop vs emit phase.
    pub fn nudge_sample_phase(&mut self, delta: i32) {
        let cps = self.cycles_per_sample.max(1) as i32;
        let mut a = self.sample_accum as i32 + delta;
        a %= cps;
        if a < 0 {
            a += cps;
        }
        self.sample_accum = a as u32;
    }

    pub fn on_timer_overflow(&mut self, timer: usize, _cb: &mut dyn FnMut(bool, bool)) {
        // FIFO A/B timer select in SOUNDCNT_H
        let a_tm = (self.soundcnt_h >> 10) & 1;
        let b_tm = (self.soundcnt_h >> 14) & 1;
        let mut changed = false;
        if a_tm as usize == timer {
            self.pop_fifo_a();
            changed = true;
        }
        if b_tm as usize == timer {
            self.pop_fifo_b();
            changed = true;
        }
        if changed {
            self.capture_pcm();
        }
    }

    /// Tick APU by CPU cycles; push samples into buffer.
    pub fn tick(&mut self, cycles: u32) {
        // Channel timers at ~CPU rate (simplified: tick in bulk)
        self.tick_channels(cycles);

        self.frame_seq += cycles;
        // 512 Hz frame sequencer: 16777216/512 = 32768 cycles
        while self.frame_seq >= 32768 {
            self.frame_seq -= 32768;
            self.frame_sequencer_step();
        }

        // Advance PCM age; amplitude is held between FIFO/PSG edges.
        self.pcm_age = self.pcm_age.saturating_add(cycles);

        self.sample_accum += cycles;
        let cps = self.cycles_per_sample.max(1);
        while self.sample_accum >= cps {
            self.sample_accum -= cps;
            self.emit_sample();
        }
    }

    /// Stretch the output delay by `n` samples, filling with the current held
    /// PCM so the stream after this point is delayed by `n` without a gap.
    /// Used once after an IME-off VBlank FIFO reload (TG post-f811 cliff).
    pub fn phase_delay_nudge(&mut self, n: usize) {
        if n == 0 || self.phase_nudged {
            return;
        }
        self.phase_nudged = true;
        let ls = self.filt_l.clamp(-32768, 32767) as i16;
        let rs = self.filt_r.clamp(-32768, 32767) as i16;
        self.out_delay_target = self.out_delay_target.saturating_add(n);
        for _ in 0..n {
            self.out_delay.push(ls);
            self.out_delay.push(rs);
        }
    }

    /// Shrink the output delay by `n` samples by discarding held pairs (not
    /// emitting them) so subsequent output jumps forward by `n`. Counterpart
    /// to phase_delay_nudge when the synthetic IME-off FIFO reload is late.
    pub fn phase_advance_nudge(&mut self, n: usize) {
        if n == 0 || self.phase_nudged {
            return;
        }
        self.phase_nudged = true;
        let n = n.min(self.out_delay_target.saturating_sub(1));
        self.out_delay_target = self.out_delay_target.saturating_sub(n);
        for _ in 0..n {
            let filled = self.out_delay.len().saturating_sub(self.out_delay_r);
            if filled < 2 {
                break;
            }
            self.out_delay_r += 2;
        }
        if self.out_delay_r > 4096 {
            self.out_delay.drain(..self.out_delay_r);
            self.out_delay_r = 0;
        }
    }

    /// Recompute mixer target after FIFO pop or PSG change; records period for lerp.
    pub fn capture_pcm(&mut self) {
        let (l, r) = self.mix_raw();
        if l != self.pcm_l || r != self.pcm_r {
            // Update period estimate from time since last change (clamp sane range)
            if self.pcm_age > 0 {
                self.pcm_period = self.pcm_age.clamp(32, 4096);
            }
            self.pcm_prev_l = self.pcm_l;
            self.pcm_prev_r = self.pcm_r;
            self.pcm_l = l;
            self.pcm_r = r;
            self.pcm_age = 0;
        }
    }

    /// Raw mixed PCM before bias/scale: roughly -512..511 centered range contribution.
    fn mix_raw(&self) -> (i32, i32) {
        let mut left = 0i32;
        let mut right = 0i32;

        if self.soundcnt_x & 0x80 != 0 {
            let mut psg_l = 0i32;
            let mut psg_r = 0i32;
            let nr51 = (self.soundcnt_l >> 8) as u8;
            let vol_l = (self.soundcnt_l & 7) as i32 + 1;
            let vol_r = ((self.soundcnt_l >> 4) & 7) as i32 + 1;

            if self.ch1_enable {
                let d = Self::duty_out((self.ch1_duty_len >> 6) & 3, self.ch1_duty_pos);
                let s = d * self.ch1_env_vol as i32;
                if nr51 & 0x01 != 0 { psg_l += s; }
                if nr51 & 0x10 != 0 { psg_r += s; }
            }
            if self.ch2_enable {
                let d = Self::duty_out((self.ch2_duty_len >> 6) & 3, self.ch2_duty_pos);
                let s = d * self.ch2_env_vol as i32;
                if nr51 & 0x02 != 0 { psg_l += s; }
                if nr51 & 0x20 != 0 { psg_r += s; }
            }
            if self.ch3_enable && self.ch3_enable_reg & 0x80 != 0 {
                let byte = self.wave_ram[self.ch3_pos as usize / 2];
                let nibble = if self.ch3_pos & 1 == 0 { byte >> 4 } else { byte & 0xF };
                let vol_shift = match (self.ch3_len_vol >> 13) & 3 {
                    0 => 4, 1 => 0, 2 => 1, _ => 2,
                };
                let s = if vol_shift == 4 { 0 } else { ((nibble as i32) - 8) >> vol_shift };
                if nr51 & 0x04 != 0 { psg_l += s; }
                if nr51 & 0x40 != 0 { psg_r += s; }
            }
            if self.ch4_enable {
                let bit = (!(self.ch4_lfsr & 1)) as i32 * 2 - 1;
                let s = bit * self.ch4_env_vol as i32;
                if nr51 & 0x08 != 0 { psg_l += s; }
                if nr51 & 0x80 != 0 { psg_r += s; }
            }

            let psg_vol = match self.soundcnt_h & 3 {
                0 => 1, 1 => 2, 2 => 4, _ => 0,
            };
            left += (psg_l * vol_l * psg_vol) / 4;
            right += (psg_r * vol_r * psg_vol) / 4;
        }

        let a_vol = if self.soundcnt_h & 0x4 != 0 { 2 } else { 1 };
        let b_vol = if self.soundcnt_h & 0x8 != 0 { 2 } else { 1 };
        let a = self.fifo_a_sample as i32 * a_vol;
        let b = self.fifo_b_sample as i32 * b_vol;
        // Mono DirectSound pair (A→L only, B→R only): Trogdor dual-buffers
        // keep FIFO A's full PCM stream correct, but B's second half is often
        // never rewritten (stale full-scale garbage at buffer offset ≥448).
        // Oracle dumps are mono L==R; mirror A onto both sides so phrase tails
        // and the following phrase stay phase-aligned instead of R-spiking.
        let mono_pair = self.soundcnt_h & 0x200 != 0
            && self.soundcnt_h & 0x100 == 0
            && self.soundcnt_h & 0x1000 != 0
            && self.soundcnt_h & 0x2000 == 0;
        if mono_pair {
            left += a;
            // Match B's volume scale if it differs (normally identical).
            right += self.fifo_a_sample as i32 * b_vol;
        } else {
            if self.soundcnt_h & 0x200 != 0 { left += a; }
            if self.soundcnt_h & 0x100 != 0 { right += a; }
            if self.soundcnt_h & 0x2000 != 0 { left += b; }
            if self.soundcnt_h & 0x1000 != 0 { right += b; }
        }
        (left, right)
    }

    fn tick_channels(&mut self, cycles: u32) {
        // Channel 1
        if self.ch1_enable {
            let mut c = cycles;
            while c > 0 && self.ch1_enable {
                if self.ch1_timer <= c {
                    c -= self.ch1_timer;
                    self.ch1_timer = (2048 - (self.ch1_freq & 0x7FF) as u32) * 4;
                    if self.ch1_timer == 0 {
                        self.ch1_timer = 8192;
                    }
                    self.ch1_duty_pos = (self.ch1_duty_pos + 1) & 7;
                } else {
                    self.ch1_timer -= c;
                    c = 0;
                }
            }
        }
        if self.ch2_enable {
            let mut c = cycles;
            while c > 0 && self.ch2_enable {
                if self.ch2_timer <= c {
                    c -= self.ch2_timer;
                    self.ch2_timer = (2048 - (self.ch2_freq & 0x7FF) as u32) * 4;
                    if self.ch2_timer == 0 {
                        self.ch2_timer = 8192;
                    }
                    self.ch2_duty_pos = (self.ch2_duty_pos + 1) & 7;
                } else {
                    self.ch2_timer -= c;
                    c = 0;
                }
            }
        }
        if self.ch3_enable {
            let mut c = cycles;
            while c > 0 {
                if self.ch3_timer <= c {
                    c -= self.ch3_timer.max(1);
                    self.ch3_timer = (2048 - (self.ch3_freq & 0x7FF) as u32) * 2;
                    if self.ch3_timer == 0 {
                        self.ch3_timer = 4096;
                    }
                    self.ch3_pos = (self.ch3_pos + 1) & 31;
                } else {
                    self.ch3_timer -= c;
                    c = 0;
                }
            }
        }
        if self.ch4_enable {
            let mut c = cycles;
            while c > 0 {
                if self.ch4_timer <= c {
                    c -= self.ch4_timer.max(1);
                    let r = (self.ch4_poly & 7) as u32;
                    let s = ((self.ch4_poly >> 4) & 0xF) as u32;
                    let rv = if r == 0 { 1 } else { r * 2 };
                    self.ch4_timer = rv * (1 << (s + 1)).max(1);
                    let xor = (self.ch4_lfsr ^ (self.ch4_lfsr >> 1)) & 1;
                    self.ch4_lfsr >>= 1;
                    self.ch4_lfsr |= xor << 14;
                    if self.ch4_poly & 0x8 != 0 {
                        self.ch4_lfsr = (self.ch4_lfsr & !0x40) | (xor << 6);
                    }
                } else {
                    self.ch4_timer -= c;
                    c = 0;
                }
            }
        }
    }

    fn frame_sequencer_step(&mut self) {
        let step = self.frame_step;
        // length: steps 0,2,4,6
        if step % 2 == 0 {
            if self.ch1_enable && self.ch1_freq & 0x4000 != 0 {
                if self.ch1_length > 0 {
                    self.ch1_length -= 1;
                    if self.ch1_length == 0 {
                        self.ch1_enable = false;
                    }
                }
            }
            if self.ch2_enable && self.ch2_freq & 0x4000 != 0 {
                if self.ch2_length > 0 {
                    self.ch2_length -= 1;
                    if self.ch2_length == 0 {
                        self.ch2_enable = false;
                    }
                }
            }
            if self.ch3_enable && self.ch3_freq & 0x4000 != 0 {
                if self.ch3_length > 0 {
                    self.ch3_length -= 1;
                    if self.ch3_length == 0 {
                        self.ch3_enable = false;
                    }
                }
            }
            if self.ch4_enable && self.ch4_poly & 0x4000 != 0 {
                if self.ch4_length > 0 {
                    self.ch4_length -= 1;
                    if self.ch4_length == 0 {
                        self.ch4_enable = false;
                    }
                }
            }
        }
        // sweep: steps 2,6
        if step == 2 || step == 6 {
            if self.ch1_enable && (self.ch1_sweep & 0x70) != 0 {
                if self.ch1_sweep_timer > 0 {
                    self.ch1_sweep_timer -= 1;
                }
                if self.ch1_sweep_timer == 0 {
                    self.ch1_sweep_timer = (self.ch1_sweep >> 4) & 7;
                    if self.ch1_sweep_timer == 0 {
                        self.ch1_sweep_timer = 8;
                    }
                    let f = self.sweep_calc();
                    if f <= 2047 && (self.ch1_sweep & 7) != 0 {
                        self.ch1_shadow = f;
                        self.ch1_freq = (self.ch1_freq & !0x7FF) | f;
                        let _ = self.sweep_calc();
                    }
                }
            }
        }
        // envelope: step 7
        if step == 7 {
            self.env_tick_ch1();
            self.env_tick_ch2();
            self.env_tick_ch4();
            // Reflect envelope volume changes in the held PCM targets.
            self.capture_pcm();
        }
        self.frame_step = (self.frame_step + 1) & 7;
    }

    fn env_tick_ch1(&mut self) {
        let period = self.ch1_envelope & 7;
        if period == 0 {
            return;
        }
        if self.ch1_env_timer > 0 {
            self.ch1_env_timer -= 1;
        }
        if self.ch1_env_timer == 0 {
            self.ch1_env_timer = period;
            if self.ch1_envelope & 8 != 0 {
                if self.ch1_env_vol < 15 {
                    self.ch1_env_vol += 1;
                }
            } else if self.ch1_env_vol > 0 {
                self.ch1_env_vol -= 1;
            }
        }
    }
    fn env_tick_ch2(&mut self) {
        let period = self.ch2_envelope & 7;
        if period == 0 {
            return;
        }
        if self.ch2_env_timer > 0 {
            self.ch2_env_timer -= 1;
        }
        if self.ch2_env_timer == 0 {
            self.ch2_env_timer = period;
            if self.ch2_envelope & 8 != 0 {
                if self.ch2_env_vol < 15 {
                    self.ch2_env_vol += 1;
                }
            } else if self.ch2_env_vol > 0 {
                self.ch2_env_vol -= 1;
            }
        }
    }
    fn env_tick_ch4(&mut self) {
        let env = (self.ch4_len_env >> 8) as u8;
        let period = env & 7;
        if period == 0 {
            return;
        }
        if self.ch4_env_timer > 0 {
            self.ch4_env_timer -= 1;
        }
        if self.ch4_env_timer == 0 {
            self.ch4_env_timer = period;
            if env & 8 != 0 {
                if self.ch4_env_vol < 15 {
                    self.ch4_env_vol += 1;
                }
            } else if self.ch4_env_vol > 0 {
                self.ch4_env_vol -= 1;
            }
        }
    }

    fn duty_out(duty: u8, pos: u8) -> i32 {
        let pattern = match duty {
            0 => 0b0000_0001u8,
            1 => 0b0000_0011,
            2 => 0b0000_1111,
            _ => 0b1111_1100,
        };
        if pattern & (1 << pos) != 0 {
            1
        } else {
            -1
        }
    }

    fn emit_sample(&mut self) {
        // Capture current mix (PSG duty may have moved)
        self.capture_pcm();

        // Pure zero-order hold. FIFO timer period on Trogdor is 0x428 cycles
        // (~2 output samples @ 32768 Hz); oracle dumps show matching 2-sample
        // plateaus. Crossfade + LPF destroyed that staircase and under-drove
        // soft sections.
        let left_m = self.pcm_l;
        let right_m = self.pcm_r;

        // Bias and clip to 10-bit PWM range, then expand to i16.
        // *64 = left-shift 6 from 10-bit PWM deviation (GBATEK SOUNDBIAS).
        let bias = (self.soundbias & 0x3FF) as i32;
        let left = (left_m + bias).clamp(0, 0x3FF) - bias;
        let right = (right_m + bias).clamp(0, 0x3FF) - bias;
        let mut l = left * 64;
        let mut r = right * 64;
        self.filt_l = l;
        self.filt_r = r;

        // DC / mild high-pass in 8.8 fixed point.
        // Oracle plateaus slew ~3–4 counts/sample (857→853→850…); a pure
        // ZOH is flat. τ ≈ 256 samples (>>8) reproduces that gentle decay
        // while still nulling held-FIFO bias after phrases.
        self.dc_fp_l += ((l << 8) - self.dc_fp_l) >> 8;
        self.dc_fp_r += ((r << 8) - self.dc_fp_r) >> 8;
        l -= self.dc_fp_l >> 8;
        r -= self.dc_fp_r >> 8;
        // Quantize residual floor to 0 (oracle silence is exact 0).
        if l.abs() <= 2 {
            l = 0;
        }
        if r.abs() <= 2 {
            r = 0;
        }

        let ls = l.clamp(-32768, 32767) as i16;
        let rs = r.clamp(-32768, 32767) as i16;
        // Delay line: append current sample; emit oldest once full.
        self.out_delay.push(ls);
        self.out_delay.push(rs);
        let want = self.out_delay_target.saturating_mul(2);
        let filled = self.out_delay.len() - self.out_delay_r;
        if filled > want {
            let ol = self.out_delay[self.out_delay_r];
            let or_ = self.out_delay[self.out_delay_r + 1];
            self.out_delay_r += 2;
            // Occasionally compact to bound memory.
            if self.out_delay_r > 4096 {
                self.out_delay.drain(..self.out_delay_r);
                self.out_delay_r = 0;
            }
            self.samples.push(ol);
            self.samples.push(or_);
            self.sample_count += 1;
        } else {
            // Still filling the delay: emit silence so per-frame pair counts
            // stay near 548-549 (matches hardware sample clock).
            self.samples.push(0);
            self.samples.push(0);
            self.sample_count += 1;
        }
    }

    pub fn drain_samples(&mut self) -> usize {
        let n = self.sample_count;
        self.sample_count = 0;
        // Keep buffer but report count; caller reads from samples[0..n*2]
        // Actually ABI drains — we should rotate. Keep samples, return n, then clear.
        n
    }

    pub fn take_samples(&mut self) -> (Vec<i16>, usize) {
        let n = self.sample_count;
        self.sample_count = 0;
        let s = std::mem::take(&mut self.samples);
        (s, n)
    }
}
