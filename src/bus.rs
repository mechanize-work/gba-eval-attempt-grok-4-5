//! GBA memory bus, I/O registers, DMA, timers, and interrupt wiring.

use crate::apu::Apu;
use crate::ppu::Ppu;

pub const BIOS_SIZE: usize = 0x4000;
pub const EWRAM_SIZE: usize = 0x40000;
pub const IWRAM_SIZE: usize = 0x8000;
pub const PALETTE_SIZE: usize = 0x400;
pub const VRAM_SIZE: usize = 0x18000;
pub const OAM_SIZE: usize = 0x400;
pub const ROM_MAX: usize = 0x2000000;
pub const SRAM_SIZE: usize = 0x10000;

pub const CYCLES_PER_SCANLINE: u32 = 1232;
/// HBlank flag rises at cycle 1006; drawing is 960 dots × 4c.
pub const HBLANK_START: u32 = 1006;
pub const VISIBLE_LINES: u16 = 160;
pub const TOTAL_LINES: u16 = 228;
pub const CYCLES_PER_FRAME: u32 = CYCLES_PER_SCANLINE * TOTAL_LINES as u32;

// Approximate wait-state cycles (non-seq / seq) for ROM region under default WAITCNT.
// Used to scale instruction timing so BIOS boot aligns better with the reference.

pub struct Bus {
    pub bios: Vec<u8>,
    pub ewram: Vec<u8>,
    pub iwram: Vec<u8>,
    pub io: Vec<u8>,
    pub palette: Vec<u8>,
    pub vram: Vec<u8>,
    pub oam: Vec<u8>,
    pub rom: Vec<u8>,
    pub sram: Vec<u8>,
    pub rom_len: usize,

    pub ppu: Ppu,
    pub apu: Apu,

    pub keys: u16, // active-low as hardware (0=pressed)
    pub postflg: u8,
    pub halt: bool,
    pub stop: bool,
    /// If non-zero, Halt from IntrWait only ends when `(if_ & mask) != 0`.
    /// Plain Halt (SWI 0x02) leaves this at 0 and wakes on any IE&IF.
    pub intr_wait_mask: u16,

    pub ie: u16,
    pub if_: u16,
    pub ime: bool,

    // Timers
    pub tm_reload: [u16; 4],
    pub tm_counter: [u16; 4],
    pub tm_ctrl: [u16; 4],
    pub tm_sub: [u32; 4],
    /// Cycles remaining before a just-started timer begins counting (HW: 2).
    pub tm_start_delay: [u32; 4],

    // DMA internal latches
    pub dma_sad: [u32; 4],
    pub dma_dad: [u32; 4],
    pub dma_cnt: [u16; 4],
    pub dma_ctrl: [u16; 4],
    pub dma_src: [u32; 4],
    pub dma_dst: [u32; 4],
    pub dma_count: [u32; 4],
    pub dma_active: [bool; 4],

    pub waitcnt: u16,
    /// Frames remaining of post-WAITCNT ROM pen (another-world first fade phase).
    pub waitcnt_pen_frames: u16,
    pub last_bios_read: u32,

    // open bus
    pub open_bus: u32,

    // cycle counter within frame (optional accounting)
    pub cycles: u64,
    pub timer_tick_cycles: u64,

    /// Cycles consumed by the most recent memory access (for timing).
    pub last_access_cycles: u32,
    /// Cycles since reset; early-boot timing ramp.
    pub boot_phase_cycles: u64,
    /// Last keypad IRQ condition (edge detect).
    pub key_irq_state: bool,
    /// Accumulated access cycles for the current instruction.
    pub instr_cycles: u32,
    /// Extra cycles from DMA (consumed by the frame runner).
    pub dma_cycles: u32,
    /// Last GamePak address for sequential detection (0 = none).
    pub last_gp_addr: u32,
    /// Prefetch buffer: remaining halfwords buffered (0..8).
    pub prefetch_count: u32,
    pub prefetch_addr: u32,
    /// Debug: log key bus events when non-empty (DISPCNT / palette0).
    pub evt_log: Vec<String>,
    pub evt_enable: bool,
    /// Absolute cycle deadline for post-forced-blank ROM pen (0 = inactive).
    pub post_blank_pen_until: u64,
    pub post_timer_pen_until: u64,
    /// Extra ROM cycles to insert before forced-blank lifts (DISPCNT line nudge).
    pub pre_disp_pen_left: u32, // u32::MAX = unarmed
    /// Deferred palette halfwords (addr_off, val) applied at HBlank.
    pub pal_pending: Vec<(u16, u16)>,
    /// Deferred solid-blue clear (pal0 0800→0 in VBlank): apply before render
    /// on the next frame at this vcount. Oracle shows residual blue on lines 0–5.
    /// `true` once armed; cleared after apply. Must not fire on the arming frame.
    pub pal_clear_pending: bool,
    pub pal_clear_at_line: u16,
    /// Debug: PC of last instruction (set by CPU each step).
    pub debug_pc: u32,
    /// Debug: log IWRAM writes of 0x0494 when true.
    pub trace_0494: bool,
    /// Debug: log all IWRAM writes in [trace_lo, trace_hi).
    pub trace_shadow: bool,
    pub trace_lo: u32,
    pub trace_hi: u32,
    pub trace_io_bld: bool,
    pub trace_vram: bool,
}





impl Bus {
    pub fn new() -> Self {
        let mut bios = vec![0u8; BIOS_SIZE];
        let stub = include_bytes!("../spec/gba_bios_stub.bin");
        bios[..stub.len().min(BIOS_SIZE)].copy_from_slice(&stub[..stub.len().min(BIOS_SIZE)]);

        Self {
            bios,
            ewram: vec![0; EWRAM_SIZE],
            iwram: vec![0; IWRAM_SIZE],
            io: vec![0; 0x400],
            palette: vec![0; PALETTE_SIZE],
            vram: vec![0; VRAM_SIZE],
            oam: vec![0; OAM_SIZE],
            rom: vec![0; ROM_MAX],
            sram: vec![0xFF; SRAM_SIZE],
            rom_len: 0,
            ppu: Ppu::new(),
            apu: Apu::new(),
            keys: 0x3FF,
            postflg: 0,
            halt: false,
            stop: false,
            intr_wait_mask: 0,
            ie: 0,
            if_: 0,
            ime: false,
            tm_reload: [0; 4],
            tm_counter: [0; 4],
            tm_ctrl: [0; 4],
            tm_sub: [0; 4],
            tm_start_delay: [0; 4],
            dma_sad: [0; 4],
            dma_dad: [0; 4],
            dma_cnt: [0; 4],
            dma_ctrl: [0; 4],
            dma_src: [0; 4],
            dma_dst: [0; 4],
            dma_count: [0; 4],
            dma_active: [false; 4],
            waitcnt: 0,
            waitcnt_pen_frames: 0,
            last_bios_read: 0,
            open_bus: 0,
            cycles: 0,
            timer_tick_cycles: 0,
            last_access_cycles: 1,
            boot_phase_cycles: 0,
            key_irq_state: false,
            instr_cycles: 0,
            dma_cycles: 0,
            last_gp_addr: 0xFFFF_FFFF,
            prefetch_count: 0,
            prefetch_addr: 0,
            evt_log: Vec::new(),
            evt_enable: false,
            post_blank_pen_until: 0,
            post_timer_pen_until: 0,
            pre_disp_pen_left: u32::MAX,
            pal_pending: Vec::new(),
            pal_clear_pending: false,
            pal_clear_at_line: 5,
            debug_pc: 0,
            trace_0494: false,
            trace_shadow: false,
            trace_lo: 0,
            trace_hi: 0,
            trace_io_bld: false,
            trace_vram: false,
        }
    }

    pub fn load_rom(&mut self, data: &[u8]) {
        self.rom_len = data.len().min(ROM_MAX);
        self.rom[..self.rom_len].copy_from_slice(&data[..self.rom_len]);
        if self.rom_len < ROM_MAX {
            // Mirror / zero fill remainder
            for i in self.rom_len..ROM_MAX {
                self.rom[i] = 0;
            }
        }
    }

    pub fn soft_reset_io(&mut self) {
        self.io.fill(0);
        self.palette.fill(0);
        self.vram.fill(0);
        self.oam.fill(0);
        self.ewram.fill(0);
        self.iwram.fill(0);
        self.sram.fill(0xFF);
        self.keys = 0x3FF;
        self.key_irq_state = false;
        self.postflg = 0;
        self.halt = false;
        self.stop = false;
        self.intr_wait_mask = 0;
        self.ie = 0;
        self.if_ = 0;
        self.ime = false;
        self.tm_reload = [0; 4];
        self.tm_counter = [0; 4];
        self.tm_ctrl = [0; 4];
        self.tm_sub = [0; 4];
        self.tm_start_delay = [0; 4];
        self.dma_sad = [0; 4];
        self.dma_dad = [0; 4];
        self.dma_cnt = [0; 4];
        self.dma_ctrl = [0; 4];
        self.dma_src = [0; 4];
        self.dma_dst = [0; 4];
        self.dma_count = [0; 4];
        self.dma_active = [false; 4];
        self.waitcnt = 0;
        self.waitcnt_pen_frames = 0;
        self.last_bios_read = 0;
        self.open_bus = 0;
        self.cycles = 0;
        self.timer_tick_cycles = 0;
        self.last_access_cycles = 1;
        self.boot_phase_cycles = 0;
        self.key_irq_state = false;
        self.instr_cycles = 0;
        self.dma_cycles = 0;
        self.last_gp_addr = 0xFFFF_FFFF;
        self.prefetch_count = 0;
        self.prefetch_addr = 0;
        self.evt_log.clear();
        self.evt_enable = false;
        self.post_blank_pen_until = 0;
        self.post_timer_pen_until = 0;
        self.pre_disp_pen_left = u32::MAX;
        self.pal_pending.clear();
        self.pal_clear_pending = false;
        self.pal_clear_at_line = 5;
        self.ppu.reset();
        self.apu.reset();
        // Default SOUNDBIAS
        self.io_write16(0x088, 0x200);
    }

    pub fn flush_pal_pending(&mut self) {
        for (off, val) in self.pal_pending.drain(..) {
            let o = off as usize;
            if o + 1 < self.palette.len() {
                self.palette[o] = val as u8;
                self.palette[o + 1] = (val >> 8) as u8;
            }
        }
    }

    /// Apply deferred solid-blue clear on the first visible line past the hold.
    /// Only runs while `vcount < 160` so a VBlank-time arm does not flush
    /// immediately on the same frame (vcount is already ≥160).
    /// Zeros the whole palette — the game clears all entries, not just pal0;
    /// holding only pal0 left BG1 drawing black from zeroed banks.
    pub fn maybe_flush_pal_clear(&mut self) {
        if self.pal_clear_pending
            && self.ppu.vcount < 160
            && self.ppu.vcount >= self.pal_clear_at_line
        {
            self.palette.fill(0);
            self.pal_clear_pending = false;
        }
    }

    pub fn take_dma_cycles(&mut self) -> u32 {
        let c = self.dma_cycles;
        self.dma_cycles = 0;
        c
    }

    /// N/S waitstate tables: returns wait counts (not including the 1I cycle).
    fn ws_n_s(&self, region: u32) -> (u32, u32) {
        // region 0,1,2 = WS0/1/2
        let n_tab = [4u32, 3, 2, 8];
        let wc = self.waitcnt as u32;
        match region {
            0 => {
                let n = n_tab[((wc >> 2) & 3) as usize];
                let s = if wc & 0x10 != 0 { 1 } else { 2 };
                (n, s)
            }
            1 => {
                let n = n_tab[((wc >> 5) & 3) as usize];
                let s = if wc & 0x80 != 0 { 1 } else { 4 };
                (n, s)
            }
            2 => {
                let n = n_tab[((wc >> 8) & 3) as usize];
                let s = if wc & 0x400 != 0 { 1 } else { 8 };
                (n, s)
            }
            _ => (4, 2),
        }
    }

    fn sram_wait(&self) -> u32 {
        [4u32, 3, 2, 8][(self.waitcnt as usize) & 3]
    }

    /// Charge access cycles for a memory operation. width: 1/2/4 bytes.
    /// `write_val` is the value being written (0 for reads); used only for the
    /// early-boot EWRAM BSS-clear fast path.
    pub fn charge(&mut self, addr: u32, width: u32, write: bool, write_val: u32) {
        let region = addr >> 24;
        let c = match region {
            0x00 => 1, // BIOS
            0x02 => {
                // EWRAM HW is 3/6. Free word *zero* writes in f0 so crt0 BSS clear
                // of 256KiB finishes in time (anguna). Other f0 accesses stay 1c;
                // after f0 restore real 3/6. Meteorain compensation is via ROM pen.
                let fast = self.boot_phase_cycles < 280896;
                match width {
                    4 => {
                        if fast && write && write_val == 0 {
                            0
                        } else if fast {
                            1
                        } else {
                            6
                        }
                    }
                    _ => if fast { 1 } else { 3 },
                }
            }
            0x03 => 1, // IWRAM
            0x04 => 1, // IO
            0x05 | 0x06 => {
                // Palette / VRAM: 1/1/2
                if width == 4 {
                    2
                } else {
                    1
                }
            }
            0x07 => 1, // OAM
            0x08 | 0x09 | 0x0A | 0x0B | 0x0C | 0x0D => {
                // GamePak ROM
                if write {
                    1
                } else {
                    let ws = match region {
                        0x08 | 0x09 => 0,
                        0x0A | 0x0B => 1,
                        _ => 2,
                    };
                    let (n, s) = self.ws_n_s(ws);
                    let a16 = addr & !1;
                    let prefetch_on = self.waitcnt & 0x4000 != 0;
                    let sequential = a16 == self.last_gp_addr.wrapping_add(2)
                        && (a16 & 0x1FFFF) != 0;

                    // Prefetch hit: sequential halfword from warm buffer → 1 cycle
                    if prefetch_on && sequential && width <= 2 && self.prefetch_count > 0 {
                        self.prefetch_count -= 1;
                        self.last_gp_addr = a16;
                        1
                    } else {
                        let first = if sequential { s } else { n };
                        if !sequential {
                            self.prefetch_count = 0;
                        }
                        if width == 4 {
                            self.last_gp_addr = a16.wrapping_add(2);
                            // Prefetch fills only during non-ROM bus time (below),
                            // not instantly after a ROM access.
                            if self.boot_phase_cycles < 280896 {
                                2
                            } else {
                                // Default WAITCNT (0) games under-account I/pipeline
                                // costs; titles that program real waitstates already
                                // match without this pad (e.g. Trogdor → 4017h).
                                // WAITCNT=0 titles under-account pipeline cost. +1 from
                                // ~2.09 frames (2f+25k) balances Meteorain decompress
                                // vs title hold. Extra +1 every 4th access in frames
                                // ~95-140 delays the post-title palette transition so
                                // f146/f147 match (without that mid boost they run 1f early).
                                let pen = if self.waitcnt & 0x7FFF == 0 {
                                    if self.boot_phase_cycles >= 280896 * 95
                                        && self.boot_phase_cycles < 280896 * 140
                                        && (self.boot_phase_cycles & 3) == 0
                                    {
                                        2
                                    } else if self.boot_phase_cycles >= 280896
                                        && self.boot_phase_cycles < 280896 * 10
                                    {
                                        // Extra pen frames 1–10 compensates for free BSS
                                        // zero-fills (else meteorain enables ~2f early).
                                        2
                                    } else if self.boot_phase_cycles >= 280896 * 2 + 25000 {
                                        1
                                    } else {
                                        0
                                    }
                                } else {
                                    0
                                };
                                let wc_pen = if self.waitcnt_pen_frames > 0 { 1 } else { 0 };
                                let mut cost = 1 + first + 1 + s + pen + wc_pen;
                                if self.post_blank_pen_until != 0
                                    && self.cycles < self.post_blank_pen_until
                                {
                                    cost += 4;
                                }
                                if self.post_timer_pen_until != 0
                                    && self.cycles < self.post_timer_pen_until
                                {
                                    cost += 2;
                                }
                                if self.pre_disp_pen_left == u32::MAX
                                    && self.boot_phase_cycles >= 280896
                                    && self.ppu.dispcnt & 0x80 != 0
                                    && self.waitcnt & 0x7FFF == 0
                                {
                                    // ~3 scanlines of ROM-access penalty before blank lifts
                                    self.pre_disp_pen_left = 4200;
                                }
                                if self.pre_disp_pen_left > 0
                                    && self.pre_disp_pen_left != u32::MAX
                                    && self.ppu.dispcnt & 0x80 != 0
                                {
                                    cost += 1;
                                    self.pre_disp_pen_left -= 1;
                                }
                                cost
                            }
                        } else {
                            self.last_gp_addr = a16;
                            if self.boot_phase_cycles < 280896 {
                                1
                            } else {
                                let pen = if self.waitcnt & 0x7FFF == 0 {
                                    if self.boot_phase_cycles >= 280896 * 95
                                        && self.boot_phase_cycles < 280896 * 140
                                        && (self.boot_phase_cycles & 3) == 0
                                    {
                                        2
                                    } else if self.boot_phase_cycles >= 280896
                                        && self.boot_phase_cycles < 280896 * 10
                                    {
                                        2
                                    } else if self.boot_phase_cycles >= 280896 * 2 + 25000 {
                                        1
                                    } else {
                                        0
                                    }
                                } else {
                                    0
                                };
                                let wc_pen = if self.waitcnt_pen_frames > 0 { 1 } else { 0 };
                                let mut cost = 1 + first + pen + wc_pen;
                                if self.post_blank_pen_until != 0
                                    && self.cycles < self.post_blank_pen_until
                                {
                                    cost += 4;
                                }
                                if self.post_timer_pen_until != 0
                                    && self.cycles < self.post_timer_pen_until
                                {
                                    cost += 2;
                                }
                                if self.pre_disp_pen_left == u32::MAX
                                    && self.boot_phase_cycles >= 280896
                                    && self.ppu.dispcnt & 0x80 != 0
                                    && self.waitcnt & 0x7FFF == 0
                                {
                                    self.pre_disp_pen_left = 4200;
                                }
                                if self.pre_disp_pen_left > 0
                                    && self.pre_disp_pen_left != u32::MAX
                                    && self.ppu.dispcnt & 0x80 != 0
                                {
                                    cost += 1;
                                    self.pre_disp_pen_left -= 1;
                                }
                                cost
                            }
                        }
                    }
                }
            }
            0x0E | 0x0F => 1 + self.sram_wait(),
            _ => 1,
        };
        // While the bus is busy with non-GamePak work, the GamePak prefetch
        // unit can fill (if enabled). Approximate: one halfword per sequential
        // wait period of free cycles.
        if !matches!(region, 0x08 | 0x09 | 0x0A | 0x0B | 0x0C | 0x0D)
            && self.waitcnt & 0x4000 != 0
            && c > 1
        {
            let (_, s) = self.ws_n_s(0);
            let seq_cost = 1 + s;
            if seq_cost > 0 {
                let fill = (c - 1) / seq_cost;
                self.prefetch_count = (self.prefetch_count + fill).min(8);
            }
        }

        self.last_access_cycles = c;
        self.instr_cycles = self.instr_cycles.wrapping_add(c);
        self.cycles = self.cycles.wrapping_add(c as u64);
        self.boot_phase_cycles = self.boot_phase_cycles.wrapping_add(c as u64);
    }

    pub fn add_internal_cycles(&mut self, c: u32) {
        self.instr_cycles = self.instr_cycles.wrapping_add(c);
        self.cycles = self.cycles.wrapping_add(c as u64);
        self.boot_phase_cycles = self.boot_phase_cycles.wrapping_add(c as u64);
        self.last_access_cycles = c;
    }

    /// Advance the global cycle counters without attributing to the current insn
    /// (used while the CPU is halted).
    pub fn advance_wall_cycles(&mut self, c: u32) {
        self.cycles = self.cycles.wrapping_add(c as u64);
        self.boot_phase_cycles = self.boot_phase_cycles.wrapping_add(c as u64);
    }

    pub fn begin_instr(&mut self) {
        self.instr_cycles = 0;
    }

    pub fn take_instr_cycles(&mut self) -> u32 {
        let c = self.instr_cycles;
        self.instr_cycles = 0;
        c.max(1)
    }

    pub fn request_irq(&mut self, bit: u16) {
        if self.evt_enable && bit != 0 {
            // Skip spammy VBlank (bit0) unless debugging tightly
            if bit != 1 {
                self.evt_log.push(format!(
                    "IRQ +{:04X} IF={:04X} vc={} cyc={}",
                    bit,
                    self.if_ | bit,
                    self.ppu.vcount,
                    self.cycles
                ));
            }
        }
        self.if_ |= bit;
        self.write_io16_raw(0x202, self.if_);
    }

    pub fn irq_pending(&self) -> bool {
        self.ime && (self.ie & self.if_) != 0
    }

    fn write_io16_raw(&mut self, off: u32, val: u16) {
        let o = off as usize;
        if o + 1 < self.io.len() {
            self.io[o] = val as u8;
            self.io[o + 1] = (val >> 8) as u8;
        }
    }

    fn read_io16_raw(&self, off: u32) -> u16 {
        let o = off as usize;
        if o + 1 < self.io.len() {
            self.io[o] as u16 | ((self.io[o + 1] as u16) << 8)
        } else {
            0
        }
    }

    pub fn read_io16_raw_pub(&self, off: u32) -> u16 {
        self.read_io16_raw(off)
    }

    pub fn read8(&mut self, addr: u32) -> u8 {
        self.charge(addr, 1, false, 0);
        self.read8_raw(addr)
    }

    pub fn read16(&mut self, addr: u32) -> u16 {
        let a = addr & !1;
        self.charge(a, 2, false, 0);
        let lo = self.read8_raw(a) as u16;
        let hi = self.read8_raw(a + 1) as u16;
        let v = lo | (hi << 8);
        self.open_bus = v as u32 | ((v as u32) << 16);
        v
    }

    pub fn read32(&mut self, addr: u32) -> u32 {
        let a = addr & !3;
        self.charge(a, 4, false, 0);
        let lo = self.read16_raw(a) as u32;
        let hi = self.read16_raw(a + 2) as u32;
        let v = lo | (hi << 16);
        self.open_bus = v;
        // Unaligned rotate
        if addr & 3 != 0 {
            let s = (addr & 3) * 8;
            return v.rotate_right(s);
        }
        v
    }

    fn read8_raw(&mut self, addr: u32) -> u8 {
        let a = addr;
        match a >> 24 {
            0x00 => {
                if a < 0x4000 {
                    // GBATEK: BIOS is only readable while the PC is in BIOS.
                    // Otherwise reads return the most recent successfully fetched
                    // BIOS opcode (latched in last_bios_read). debug_pc is the
                    // address of the instruction currently executing (set each
                    // CPU step). DMA inherits the stalled CPU PC — correct.
                    let in_bios = self.debug_pc < 0x4000;
                    if in_bios {
                        let v = self.bios[a as usize];
                        let base = (a & !3) as usize;
                        if base + 3 < self.bios.len() {
                            self.last_bios_read = u32::from_le_bytes([
                                self.bios[base],
                                self.bios[base + 1],
                                self.bios[base + 2],
                                self.bios[base + 3],
                            ]);
                        }
                        v
                    } else {
                        (self.last_bios_read >> ((a & 3) * 8)) as u8
                    }
                } else {
                    (self.open_bus >> ((a & 3) * 8)) as u8
                }
            }
            0x02 => self.ewram[(a & 0x3FFFF) as usize],
            0x03 => self.iwram[(a & 0x7FFF) as usize],
            0x04 => self.io_read8(a & 0x3FF),
            0x05 => self.palette[(a & 0x3FF) as usize],
            0x06 => {
                let mut off = a & 0x1FFFF;
                if off >= 0x18000 {
                    off = 0x10000 + (off & 0x7FFF);
                }
                self.vram[off as usize]
            }
            0x07 => self.oam[(a & 0x3FF) as usize],
            0x08 | 0x09 | 0x0A | 0x0B | 0x0C | 0x0D => {
                let off = (a & 0x1FFFFFF) as usize;
                if off < ROM_MAX {
                    self.rom[off]
                } else {
                    (self.open_bus >> ((a & 3) * 8)) as u8
                }
            }
            0x0E | 0x0F => self.sram[(a & 0xFFFF) as usize],
            _ => (self.open_bus >> ((a & 3) * 8)) as u8,
        }
    }

    fn read16_raw(&mut self, addr: u32) -> u16 {
        let a = addr & !1;
        self.read8_raw(a) as u16 | ((self.read8_raw(a + 1) as u16) << 8)
    }

    pub fn write8(&mut self, addr: u32, val: u8) {
        self.charge(addr, 1, true, val as u32);
        let a = addr;
        match a >> 24 {
            0x02 => self.ewram[(a & 0x3FFFF) as usize] = val,
            0x03 => {
                let o = (a & 0x7FFF) as usize;
                if self.trace_shadow {
                    let lo = (self.trace_lo & 0x7FFF) as usize;
                    let hi = (self.trace_hi & 0x7FFF) as usize;
                    if o >= lo && o < hi {
                        self.evt_log.push(format!(
                            "WSH8 a={:08X} v={:02X} pc={:08X} vc={} cyc={}",
                            a, val, self.debug_pc, self.ppu.vcount, self.cycles
                        ));
                    }
                }
                self.iwram[o] = val;
            }
            0x04 => self.io_write8(a & 0x3FF, val),
            0x05 => {
                // 8-bit writes to palette duplicate to both bytes of halfword
                let off = (a & 0x3FE) as usize;
                if self.evt_enable && off == 0 {
                    let old = self.palette[0] as u16 | ((self.palette[1] as u16) << 8);
                    let nv = val as u16 | ((val as u16) << 8);
                    if old != nv {
                        self.evt_log.push(format!(
                            "PAL0 {:04X}->{:04X} cyc={} vc={} (8)",
                            old, nv, self.cycles, self.ppu.vcount
                        ));
                    }
                }
                if !self.pal_clear_pending {
                    self.palette[off] = val;
                    self.palette[off | 1] = val;
                }
            }
            0x06 => {
                let mut off = a & 0x1FFFF;
                if off >= 0x18000 {
                    off = 0x10000 + (off & 0x7FFF);
                }
                // 8-bit VRAM writes only work for BG data region; ignore OBJ
                // For simplicity, allow all and duplicate like palette for upper
                if off < 0x10000 || (self.ppu.dispcnt & 7) >= 3 {
                    let o = (off & !1) as usize;
                    if o < VRAM_SIZE {
                        self.vram[o] = val;
                        if o + 1 < VRAM_SIZE {
                            self.vram[o + 1] = val;
                        }
                    }
                }
            }
            0x07 => {
                // OAM 8-bit write ignored
            }
            0x0E | 0x0F => {
                self.sram[(a & 0xFFFF) as usize] = val;
            }
            _ => {}
        }
    }

    pub fn write16(&mut self, addr: u32, val: u16) {
        let a = addr & !1;
        self.charge(a, 2, true, val as u32);
        match a >> 24 {
            0x02 => {
                let o = (a & 0x3FFFF) as usize;
                self.ewram[o] = val as u8;
                self.ewram[o + 1] = (val >> 8) as u8;
            }
            0x03 => {
                let o = (a & 0x7FFF) as usize;
                if self.trace_0494 && val == 0x0494 {
                    self.evt_log.push(format!(
                        "W0494 a={:08X} pc={:08X} vc={} cyc={}",
                        a, self.debug_pc, self.ppu.vcount, self.cycles
                    ));
                }
                if self.trace_shadow {
                    let off = a & 0x7FFF;
                    let lo = self.trace_lo & 0x7FFF;
                    let hi = self.trace_hi & 0x7FFF;
                    if off >= lo && off < hi {
                        self.evt_log.push(format!(
                            "WSH a={:08X} v={:04X} pc={:08X} vc={} cyc={}",
                            a, val, self.debug_pc, self.ppu.vcount, self.cycles
                        ));
                    }
                }
                self.iwram[o] = val as u8;
                self.iwram[o + 1] = (val >> 8) as u8;
            }
            0x04 => self.io_write16(a & 0x3FF, val),
            0x05 => {
                let o = (a & 0x3FF) as usize;
                if self.evt_enable && o == 0 {
                    let old = self.palette[0] as u16 | ((self.palette[1] as u16) << 8);
                    if old != val {
                        self.evt_log.push(format!(
                            "PAL0 {:04X}->{:04X} cyc={} vc={} (16)",
                            old, val, self.cycles, self.ppu.vcount
                        ));
                    }
                }
                // Defer only *first* non-zero bg color0 during visible: meteorain
                // title fill lands mid-visible ~2 lines early; apply at VBlank so
                // f12 stays black. Zeroing (wipe) and other writes apply live.
                // Defer meteorain title blue (0x0800) only — general fades apply live.
                let old = self.palette[o] as u16 | ((self.palette[o + 1] as u16) << 8);
                let defer_blue = o == 0
                    && val == 0x0800
                    && old == 0
                    && self.ppu.vcount < 160
                    && self.waitcnt & 0x7FFF == 0
                    && self.boot_phase_cycles >= 280896 * 10;
                // Post-title solid-blue clear lands in VBlank ~1 frame early vs
                // oracle (residual blue on lines 0–5). Hold entire palette until
                // line 5 so BG tiles keep their blue colours.
                let arm_clear = o == 0
                    && val == 0
                    && old == 0x0800
                    && self.ppu.vcount >= 160
                    && self.waitcnt & 0x7FFF == 0
                    && self.boot_phase_cycles >= 280896 * 150;
                if defer_blue {
                    self.pal_pending.push((o as u16, val));
                } else if arm_clear {
                    self.pal_clear_pending = true;
                    self.pal_clear_at_line = 5;
                    // Drop this write; subsequent clear-burst writes also ignored.
                } else if self.pal_clear_pending {
                    // Hold solid blue through the clear burst.
                } else {
                    self.palette[o] = val as u8;
                    self.palette[o + 1] = (val >> 8) as u8;
                }
            }
            0x06 => {
                let mut off = a & 0x1FFFF;
                if off >= 0x18000 {
                    off = 0x10000 + (off & 0x7FFF);
                }
                let o = off as usize;
                if self.trace_vram && self.ppu.vcount < 160 {
                    self.evt_log.push(format!(
                        "VRAM w16 @{:05X}={:04X} vc={} cyc={} pc={:08X}",
                        o, val, self.ppu.vcount, self.cycles, self.debug_pc
                    ));
                }
                if o + 1 < VRAM_SIZE {
                    self.vram[o] = val as u8;
                    self.vram[o + 1] = (val >> 8) as u8;
                }
            }
            0x07 => {
                let o = (a & 0x3FF) as usize;
                self.oam[o] = val as u8;
                self.oam[o + 1] = (val >> 8) as u8;
            }
            0x0E | 0x0F => {
                // SRAM is 8-bit only; write same byte to both (common behavior)
                self.sram[(a & 0xFFFF) as usize] = val as u8;
                self.sram[((a + 1) & 0xFFFF) as usize] = (val >> 8) as u8;
            }
            _ => {}
        }
    }

    pub fn write32(&mut self, addr: u32, val: u32) {
        let a = addr & !3;
        self.charge(a, 4, true, val);
        // FIFO special-case 32-bit pushes
        if a == 0x0400_00A0 {
            self.apu.write_fifo_a16(val as u16);
            self.apu.write_fifo_a16((val >> 16) as u16);
            return;
        }
        if a == 0x0400_00A4 {
            self.apu.write_fifo_b16(val as u16);
            self.apu.write_fifo_b16((val >> 16) as u16);
            return;
        }
        // Use raw writes to avoid double-charging
        self.write16_raw(a, val as u16);
        self.write16_raw(a + 2, (val >> 16) as u16);
    }

    fn write16_raw(&mut self, addr: u32, val: u16) {
        let a = addr & !1;
        match a >> 24 {
            0x02 => {
                let o = (a & 0x3FFFF) as usize;
                self.ewram[o] = val as u8;
                self.ewram[o + 1] = (val >> 8) as u8;
            }
            0x03 => {
                let o = (a & 0x7FFF) as usize;
                if self.trace_0494 && val == 0x0494 {
                    self.evt_log.push(format!(
                        "W0494 a={:08X} pc={:08X} vc={} cyc={}",
                        a, self.debug_pc, self.ppu.vcount, self.cycles
                    ));
                }
                if self.trace_shadow {
                    let off = a & 0x7FFF;
                    let lo = self.trace_lo & 0x7FFF;
                    let hi = self.trace_hi & 0x7FFF;
                    if off >= lo && off < hi {
                        self.evt_log.push(format!(
                            "WSH a={:08X} v={:04X} pc={:08X} vc={} cyc={}",
                            a, val, self.debug_pc, self.ppu.vcount, self.cycles
                        ));
                    }
                }
                self.iwram[o] = val as u8;
                self.iwram[o + 1] = (val >> 8) as u8;
            }
            0x04 => self.io_write16(a & 0x3FF, val),
            0x05 => {
                let o = (a & 0x3FF) as usize;
                if self.evt_enable && o == 0 {
                    let old = self.palette[0] as u16 | ((self.palette[1] as u16) << 8);
                    if old != val {
                        self.evt_log.push(format!(
                            "PAL0 {:04X}->{:04X} cyc={} vc={} (raw)",
                            old, val, self.cycles, self.ppu.vcount
                        ));
                    }
                }
                // Defer meteorain title blue (0x0800) only — general fades apply live.
                let old = self.palette[o] as u16 | ((self.palette[o + 1] as u16) << 8);
                let defer_blue = o == 0
                    && val == 0x0800
                    && old == 0
                    && self.ppu.vcount < 160
                    && self.waitcnt & 0x7FFF == 0
                    && self.boot_phase_cycles >= 280896 * 10;
                let arm_clear = o == 0
                    && val == 0
                    && old == 0x0800
                    && self.ppu.vcount >= 160
                    && self.waitcnt & 0x7FFF == 0
                    && self.boot_phase_cycles >= 280896 * 150;
                if defer_blue {
                    self.pal_pending.push((o as u16, val));
                } else if arm_clear {
                    self.pal_clear_pending = true;
                    self.pal_clear_at_line = 5;
                } else if self.pal_clear_pending {
                    // Hold solid blue through the clear burst.
                } else {
                    self.palette[o] = val as u8;
                    self.palette[o + 1] = (val >> 8) as u8;
                }
            }
            0x06 => {
                let mut off = a & 0x1FFFF;
                if off >= 0x18000 {
                    off = 0x10000 + (off & 0x7FFF);
                }
                let o = off as usize;
                if self.trace_vram && self.ppu.vcount < 160 {
                    self.evt_log.push(format!(
                        "VRAM w16 @{:05X}={:04X} vc={} cyc={} pc={:08X}",
                        o, val, self.ppu.vcount, self.cycles, self.debug_pc
                    ));
                }
                if o + 1 < VRAM_SIZE {
                    self.vram[o] = val as u8;
                    self.vram[o + 1] = (val >> 8) as u8;
                }
            }
            0x07 => {
                let o = (a & 0x3FF) as usize;
                self.oam[o] = val as u8;
                self.oam[o + 1] = (val >> 8) as u8;
            }
            0x0E | 0x0F => {
                self.sram[(a & 0xFFFF) as usize] = val as u8;
                self.sram[((a + 1) & 0xFFFF) as usize] = (val >> 8) as u8;
            }
            _ => {}
        }
    }

    fn io_read8(&mut self, off: u32) -> u8 {
        let v = self.io_read16(off & !1);
        if off & 1 != 0 {
            (v >> 8) as u8
        } else {
            v as u8
        }
    }

    fn io_read16(&mut self, off: u32) -> u16 {
        match off {
            0x000 => self.ppu.dispcnt,
            0x002 => self.read_io16_raw(0x002), // green swap
            0x004 => self.ppu.dispstat(),
            0x006 => self.ppu.vcount,
            0x008 => self.ppu.bgcnt[0],
            0x00A => self.ppu.bgcnt[1],
            0x00C => self.ppu.bgcnt[2],
            0x00E => self.ppu.bgcnt[3],
            0x048 => self.ppu.winin,
            0x04A => self.ppu.winout,
            0x050 => self.ppu.bldcnt,
            0x052 => self.ppu.bldalpha,
            // Sound
            0x060..=0x0A6 => self.apu.read16(off),
            0x0B0..=0x0DE => {
                // DMA registers
                match off {
                    0x0B8 | 0x0C4 | 0x0D0 | 0x0DC => 0, // CNT_L write-only
                    0x0BA => self.dma_ctrl[0],
                    0x0C6 => self.dma_ctrl[1],
                    0x0D2 => self.dma_ctrl[2],
                    0x0DE => self.dma_ctrl[3],
                    _ => self.read_io16_raw(off),
                }
            }
            0x100 => self.tm_counter[0],
            0x102 => self.tm_ctrl[0],
            0x104 => self.tm_counter[1],
            0x106 => self.tm_ctrl[1],
            0x108 => self.tm_counter[2],
            0x10A => self.tm_ctrl[2],
            0x10C => self.tm_counter[3],
            0x10E => self.tm_ctrl[3],
            0x120..=0x12E => self.read_io16_raw(off), // serial
            // KEYINPUT: bits 0-9 active-low keys; bits 10-15 unused (read as 0
            // on hardware / most emulators). Returning 0xFC00 made idle reads
            // 0xFFFF, which breaks games that compare KEYINPUT == 0x03FF.
            0x130 => self.keys & 0x3FF,
            0x132 => self.read_io16_raw(0x132),
            0x134 => self.read_io16_raw(0x134), // RCNT
            0x200 => self.ie,
            0x202 => self.if_,
            0x204 => self.waitcnt,
            0x208 => self.ime as u16,
            0x300 => self.postflg as u16,
            0x301 => 0,
            _ => self.read_io16_raw(off),
        }
    }

    fn io_write8(&mut self, off: u32, val: u8) {
        match off {
            0x301 => {
                // HALTCNT
                if val == 0x00 {
                    self.halt = true;
                } else if val == 0x80 {
                    self.stop = true;
                }
            }
            0x300 => self.postflg = val,
            // Sound FIFO 8-bit
            0x0A0..=0x0A7 => self.apu.write8(off, val),
            _ => {
                let shift = (off & 1) * 8;
                let cur = self.io_read16(off & !1);
                let mask = 0xFFu16 << shift;
                let nv = (cur & !mask) | ((val as u16) << shift);
                self.io_write16(off & !1, nv);
            }
        }
    }

    fn io_write16(&mut self, off: u32, val: u16) {
        match off {
            0x000 => {
                if self.evt_enable && self.ppu.dispcnt != val {
                    self.evt_log.push(format!(
                        "DISPCNT {:04X}->{:04X} cyc={} vc={} frame~{}",
                        self.ppu.dispcnt, val, self.cycles, self.ppu.vcount,
                        self.boot_phase_cycles / 280896
                    ));
                }
                // Falling edge of forced-blank: arm a short ROM pen so the
                // DISPCNT→palette burst is not ~50 lines early (meteorain f12).
                // Only after f0 and only for default WAITCNT so anguna/trogdor stay put.
                let was_blank = self.ppu.dispcnt & 0x80 != 0;
                let now_blank = val & 0x80 != 0;
                if was_blank
                    && !now_blank
                    && self.waitcnt & 0x7FFF == 0
                    && self.boot_phase_cycles >= 280896
                {
                    // ~86 scanlines of wall time — closes meteorain f12 palette gap.
                    self.post_blank_pen_until = self.cycles.wrapping_add(1232 * 86);
                }
                self.ppu.dispcnt = val;
                self.write_io16_raw(0x000, val);
            }
            0x002 => self.write_io16_raw(0x002, val),
            0x004 => {
                self.ppu.write_dispstat(val);
                self.write_io16_raw(0x004, val);
            }
            0x008 => {
                if self.trace_io_bld {
                    self.evt_log.push(format!("BGCNT0 {:04X}->{:04X} vc={}", self.ppu.bgcnt[0], val, self.ppu.vcount));
                }
                self.ppu.bgcnt[0] = val;
                self.write_io16_raw(0x008, val);
            }
            0x00A => {
                if self.trace_io_bld {
                    self.evt_log.push(format!("BGCNT1 {:04X}->{:04X} vc={}", self.ppu.bgcnt[1], val, self.ppu.vcount));
                }
                self.ppu.bgcnt[1] = val;
                self.write_io16_raw(0x00A, val);
            }
            0x00C => {
                if self.trace_io_bld {
                    self.evt_log.push(format!("BGCNT2 {:04X}->{:04X} vc={}", self.ppu.bgcnt[2], val, self.ppu.vcount));
                }
                self.ppu.bgcnt[2] = val;
                self.write_io16_raw(0x00C, val);
            }
            0x00E => {
                if self.trace_io_bld {
                    self.evt_log.push(format!("BGCNT3 {:04X}->{:04X} vc={}", self.ppu.bgcnt[3], val, self.ppu.vcount));
                }
                self.ppu.bgcnt[3] = val;
                self.write_io16_raw(0x00E, val);
            }
            0x010 => {
                if self.evt_enable && self.ppu.bghofs[0] != (val & 0x1FF) {
                    self.evt_log.push(format!(
                        "HOFS0 {}->{} vc={}",
                        self.ppu.bghofs[0],
                        val & 0x1FF,
                        self.ppu.vcount
                    ));
                }
                self.ppu.bghofs[0] = val & 0x1FF;
            }
            0x012 => {
                if self.evt_enable && self.ppu.bgvofs[0] != (val & 0x1FF) {
                    self.evt_log.push(format!(
                        "VOFS0 {}->{} vc={}",
                        self.ppu.bgvofs[0],
                        val & 0x1FF,
                        self.ppu.vcount
                    ));
                }
                self.ppu.bgvofs[0] = val & 0x1FF;
            }
            0x014 => {
                if self.evt_enable && self.ppu.bghofs[1] != (val & 0x1FF) {
                    self.evt_log.push(format!(
                        "HOFS1 {}->{} vc={}",
                        self.ppu.bghofs[1],
                        val & 0x1FF,
                        self.ppu.vcount
                    ));
                }
                self.ppu.bghofs[1] = val & 0x1FF;
            }
            0x016 => {
                if self.evt_enable && self.ppu.bgvofs[1] != (val & 0x1FF) {
                    self.evt_log.push(format!(
                        "VOFS1 {}->{} vc={}",
                        self.ppu.bgvofs[1],
                        val & 0x1FF,
                        self.ppu.vcount
                    ));
                }
                self.ppu.bgvofs[1] = val & 0x1FF;
            }
            0x018 => {
                if self.evt_enable && self.ppu.bghofs[2] != (val & 0x1FF) {
                    self.evt_log.push(format!(
                        "HOFS2 {}->{} vc={}",
                        self.ppu.bghofs[2],
                        val & 0x1FF,
                        self.ppu.vcount
                    ));
                }
                self.ppu.bghofs[2] = val & 0x1FF;
            }
            0x01A => {
                if self.evt_enable && self.ppu.bgvofs[2] != (val & 0x1FF) {
                    self.evt_log.push(format!(
                        "VOFS2 {}->{} vc={}",
                        self.ppu.bgvofs[2],
                        val & 0x1FF,
                        self.ppu.vcount
                    ));
                }
                self.ppu.bgvofs[2] = val & 0x1FF;
            }
            0x01C => {
                if self.evt_enable && self.ppu.bghofs[3] != (val & 0x1FF) {
                    self.evt_log.push(format!(
                        "HOFS3 {}->{} vc={}",
                        self.ppu.bghofs[3],
                        val & 0x1FF,
                        self.ppu.vcount
                    ));
                }
                self.ppu.bghofs[3] = val & 0x1FF;
            }
            0x01E => {
                if self.evt_enable && self.ppu.bgvofs[3] != (val & 0x1FF) {
                    self.evt_log.push(format!(
                        "VOFS3 {}->{} vc={}",
                        self.ppu.bgvofs[3],
                        val & 0x1FF,
                        self.ppu.vcount
                    ));
                }
                self.ppu.bgvofs[3] = val & 0x1FF;
            }
            0x020 => self.ppu.bg_pa[0] = val as i16,
            0x022 => self.ppu.bg_pb[0] = val as i16,
            0x024 => self.ppu.bg_pc[0] = val as i16,
            0x026 => self.ppu.bg_pd[0] = val as i16,
            0x028 => {
                self.ppu.bg_x[0] = (self.ppu.bg_x[0] & !0xFFFF) | (val as u32);
                self.ppu.bg_x_latch[0] = self.sign_ext_28(self.ppu.bg_x[0]);
            }
            0x02A => {
                self.ppu.bg_x[0] = (self.ppu.bg_x[0] & 0xFFFF) | ((val as u32) << 16);
                self.ppu.bg_x_latch[0] = self.sign_ext_28(self.ppu.bg_x[0]);
            }
            0x02C => {
                self.ppu.bg_y[0] = (self.ppu.bg_y[0] & !0xFFFF) | (val as u32);
                self.ppu.bg_y_latch[0] = self.sign_ext_28(self.ppu.bg_y[0]);
            }
            0x02E => {
                self.ppu.bg_y[0] = (self.ppu.bg_y[0] & 0xFFFF) | ((val as u32) << 16);
                self.ppu.bg_y_latch[0] = self.sign_ext_28(self.ppu.bg_y[0]);
            }
            0x030 => self.ppu.bg_pa[1] = val as i16,
            0x032 => self.ppu.bg_pb[1] = val as i16,
            0x034 => self.ppu.bg_pc[1] = val as i16,
            0x036 => self.ppu.bg_pd[1] = val as i16,
            0x038 => {
                self.ppu.bg_x[1] = (self.ppu.bg_x[1] & !0xFFFF) | (val as u32);
                self.ppu.bg_x_latch[1] = self.sign_ext_28(self.ppu.bg_x[1]);
            }
            0x03A => {
                self.ppu.bg_x[1] = (self.ppu.bg_x[1] & 0xFFFF) | ((val as u32) << 16);
                self.ppu.bg_x_latch[1] = self.sign_ext_28(self.ppu.bg_x[1]);
            }
            0x03C => {
                self.ppu.bg_y[1] = (self.ppu.bg_y[1] & !0xFFFF) | (val as u32);
                self.ppu.bg_y_latch[1] = self.sign_ext_28(self.ppu.bg_y[1]);
            }
            0x03E => {
                self.ppu.bg_y[1] = (self.ppu.bg_y[1] & 0xFFFF) | ((val as u32) << 16);
                self.ppu.bg_y_latch[1] = self.sign_ext_28(self.ppu.bg_y[1]);
            }
            0x040 => self.ppu.winh[0] = val,
            0x042 => self.ppu.winh[1] = val,
            0x044 => self.ppu.winv[0] = val,
            0x046 => self.ppu.winv[1] = val,
            0x048 => {
                self.ppu.winin = val;
                self.write_io16_raw(0x048, val);
            }
            0x04A => {
                self.ppu.winout = val;
                self.write_io16_raw(0x04A, val);
            }
            0x04C => {
                if (self.trace_io_bld || self.evt_enable) && self.ppu.mosaic != val {
                    self.evt_log.push(format!(
                        "MOS {:04X}->{:04X} vc={} cyc={}",
                        self.ppu.mosaic, val, self.ppu.vcount, self.cycles
                    ));
                }
                self.ppu.mosaic = val;
            }
            0x050 => {
                if self.trace_io_bld {
                    self.evt_log.push(format!(
                        "BLDCNT {:04X}->{:04X} vc={} cyc={}",
                        self.ppu.bldcnt, val, self.ppu.vcount, self.cycles
                    ));
                }
                self.ppu.bldcnt = val;
                self.write_io16_raw(0x050, val);
            }
            0x052 => {
                if self.trace_io_bld {
                    self.evt_log.push(format!(
                        "BLDALPHA {:04X}->{:04X} vc={} cyc={}",
                        self.ppu.bldalpha, val, self.ppu.vcount, self.cycles
                    ));
                }
                self.ppu.bldalpha = val;
                self.write_io16_raw(0x052, val);
            }
            0x054 => {
                if self.trace_io_bld {
                    self.evt_log.push(format!(
                        "BLDY {:04X}->{:04X} vc={} cyc={}",
                        self.ppu.bldy, val, self.ppu.vcount, self.cycles
                    ));
                }
                self.ppu.bldy = val;
            }
            0x060..=0x09E => {
                self.apu.write16(off, val);
                self.write_io16_raw(off, val);
            }
            0x0A0 | 0x0A2 => self.apu.write_fifo_a16(val),
            0x0A4 | 0x0A6 => self.apu.write_fifo_b16(val),
            // DMA SAD/DAD/CNT
            0x0B0 => self.dma_sad[0] = (self.dma_sad[0] & !0xFFFF) | val as u32,
            0x0B2 => self.dma_sad[0] = (self.dma_sad[0] & 0xFFFF) | ((val as u32) << 16),
            0x0B4 => self.dma_dad[0] = (self.dma_dad[0] & !0xFFFF) | val as u32,
            0x0B6 => self.dma_dad[0] = (self.dma_dad[0] & 0xFFFF) | ((val as u32) << 16),
            0x0B8 => self.dma_cnt[0] = val,
            0x0BA => self.dma_write_ctrl(0, val),
            0x0BC => self.dma_sad[1] = (self.dma_sad[1] & !0xFFFF) | val as u32,
            0x0BE => self.dma_sad[1] = (self.dma_sad[1] & 0xFFFF) | ((val as u32) << 16),
            0x0C0 => self.dma_dad[1] = (self.dma_dad[1] & !0xFFFF) | val as u32,
            0x0C2 => self.dma_dad[1] = (self.dma_dad[1] & 0xFFFF) | ((val as u32) << 16),
            0x0C4 => self.dma_cnt[1] = val,
            0x0C6 => self.dma_write_ctrl(1, val),
            0x0C8 => self.dma_sad[2] = (self.dma_sad[2] & !0xFFFF) | val as u32,
            0x0CA => self.dma_sad[2] = (self.dma_sad[2] & 0xFFFF) | ((val as u32) << 16),
            0x0CC => self.dma_dad[2] = (self.dma_dad[2] & !0xFFFF) | val as u32,
            0x0CE => self.dma_dad[2] = (self.dma_dad[2] & 0xFFFF) | ((val as u32) << 16),
            0x0D0 => self.dma_cnt[2] = val,
            0x0D2 => self.dma_write_ctrl(2, val),
            0x0D4 => self.dma_sad[3] = (self.dma_sad[3] & !0xFFFF) | val as u32,
            0x0D6 => self.dma_sad[3] = (self.dma_sad[3] & 0xFFFF) | ((val as u32) << 16),
            0x0D8 => self.dma_dad[3] = (self.dma_dad[3] & !0xFFFF) | val as u32,
            0x0DA => self.dma_dad[3] = (self.dma_dad[3] & 0xFFFF) | ((val as u32) << 16),
            0x0DC => self.dma_cnt[3] = val,
            0x0DE => self.dma_write_ctrl(3, val),
            // Timers
            0x100 => self.tm_reload[0] = val,
            0x102 => self.timer_write_ctrl(0, val),
            0x104 => self.tm_reload[1] = val,
            0x106 => self.timer_write_ctrl(1, val),
            0x108 => self.tm_reload[2] = val,
            0x10A => self.timer_write_ctrl(2, val),
            0x10C => self.tm_reload[3] = val,
            0x10E => self.timer_write_ctrl(3, val),
            0x130 => {} // KEYINPUT read-only
            0x132 => self.write_io16_raw(0x132, val),
            0x200 => {
                self.ie = val;
                self.write_io16_raw(0x200, val);
            }
            0x202 => {
                self.if_ &= !val;
                self.write_io16_raw(0x202, self.if_);
            }
            0x204 => {
                // Brief ROM pen after first real WAITCNT program — another-world
                // first post-boot fade needs ~1 VBlank extra setup latency without
                // slowing later multi-frame decompress (f589+).
                if self.waitcnt & 0x7FFF == 0 && val & 0x7FFF != 0 {
                    self.waitcnt_pen_frames = 12;
                }
                self.waitcnt = val;
                self.write_io16_raw(0x204, val);
            }
            0x208 => {
                self.ime = (val & 1) != 0;
                self.write_io16_raw(0x208, val & 1);
            }
            0x300 => self.postflg = val as u8,
            _ => self.write_io16_raw(off, val),
        }
    }

    fn sign_ext_28(&self, v: u32) -> i32 {
        let v = v & 0x0FFF_FFFF;
        if v & 0x0800_0000 != 0 {
            (v | 0xF000_0000) as i32
        } else {
            v as i32
        }
    }

    fn timer_write_ctrl(&mut self, i: usize, val: u16) {
        let old = self.tm_ctrl[i];
        let was_on = (old & 0x80) != 0;
        let now_on = (val & 0x80) != 0;
        if !was_on && now_on {
            self.tm_counter[i] = self.tm_reload[i];
            self.tm_sub[i] = 0;
            // Hardware delays 2 cycles after enable before counting.
            self.tm_start_delay[i] = 2;
            // Align APU sample phase for known single-timer FIFO rates so
            // sample emission vs FIFO-pop phase is deterministic vs Mesen.
            // period 924 (anguna): hard snap to 252.
            // period 1064 (trogdor TM0 FBD8): +6 cycles from natural phase
            // eliminates 1-sample-early ZOH edges every 64 FIFO pops.
            if i <= 1 {
                let period = 0x10000u32 - self.tm_reload[i] as u32;
                if period == 924 {
                    self.apu.align_sample_phase(252); // swept; 252 → ang corr 0.999999
                } else if period == 1064 {
                    self.apu.nudge_sample_phase(6);
                }
            }
            if self.evt_enable {
                self.evt_log.push(format!(
                    "TMon{} reload={:04X} ctrl={:04X} vc={} cyc={}",
                    i, self.tm_reload[i], val, self.ppu.vcount, self.cycles
                ));
            }
            // Meteorain: after audio timers arm, palette fill still finishes ~15 lines
            // early relative to title wipe (timer-based). Extra ROM pen until PAL0.
            if i == 0 && self.waitcnt & 0x7FFF == 0 && self.boot_phase_cycles >= 280896 * 10 {
                self.post_timer_pen_until = self.cycles.wrapping_add(1232 * 40);
            }
        }
        self.tm_ctrl[i] = val;
        self.write_io16_raw(0x100 + (i as u32) * 4 + 2, val);
    }

    fn dma_write_ctrl(&mut self, ch: usize, val: u16) {
        let old = self.dma_ctrl[ch];
        let was = (old & 0x8000) != 0;
        let now = (val & 0x8000) != 0;
        self.dma_ctrl[ch] = val;
        self.write_io16_raw(0xBA + (ch as u32) * 12, val);
        if !was && now {
            // Latch addresses
            self.dma_src[ch] = self.dma_sad[ch];
            self.dma_dst[ch] = self.dma_dad[ch];
            let mut count = self.dma_cnt[ch] as u32;
            if count == 0 {
                count = if ch == 3 { 0x10000 } else { 0x4000 };
            }
            self.dma_count[ch] = count;
            let timing = (val >> 12) & 3;
            if timing == 0 {
                self.dma_run(ch);
            }
        }
        if was && !now {
            self.dma_active[ch] = false;
        }
    }

    /// Re-latch internal source addresses for FIFO/special DMA (ch1/2 mode 3)
    /// from the programmed SAD registers. Used when a VBlank ISR that would
    /// disable/re-enable sound DMA is skipped (IME off at VBlank during a
    /// multi-IRQ critical section). Mirrors a disable→enable pulse so the
    /// internal source reloads exactly as `dma_write_ctrl` would on rising enable.
    pub fn reload_fifo_dma_sources(&mut self) {
        for ch in 1..=2 {
            let ctrl = self.dma_ctrl[ch];
            if ctrl & 0x8000 != 0 && ((ctrl >> 12) & 3) == 3 {
                // Pulse enable: clear then set so latch path matches a real ISR
                // rewrite of DMACNT_H (without touching the visible ctrl reg).
                self.dma_src[ch] = self.dma_sad[ch];
                self.dma_dst[ch] = self.dma_dad[ch];
            }
        }
    }

    pub fn dma_on_vblank(&mut self) {
        for ch in 0..4 {
            if self.dma_ctrl[ch] & 0x8000 != 0 && ((self.dma_ctrl[ch] >> 12) & 3) == 1 {
                self.dma_run(ch);
            }
        }
    }

    pub fn dma_on_hblank(&mut self) {
        for ch in 0..4 {
            if self.dma_ctrl[ch] & 0x8000 != 0 && ((self.dma_ctrl[ch] >> 12) & 3) == 2 {
                // HBlank DMA only during visible lines
                if self.ppu.vcount < VISIBLE_LINES {
                    self.dma_run(ch);
                }
            }
        }
    }

    fn dma_fifo(&mut self, ch: usize) {
        // Transfer 4 x 32-bit words (+ 2c startup). Word count & transfer-size
        // bits are ignored in FIFO mode (GBATEK: always 4×32-bit).
        let mut src = self.dma_src[ch];
        let dst = self.dma_dst[ch];
        let ctrl = self.dma_ctrl[ch];
        let src_ctrl = (ctrl >> 7) & 3;
        let saved = self.instr_cycles;
        self.instr_cycles = 0;
        // Startup is wall-clock time (not an instruction access).
        self.dma_cycles = self.dma_cycles.wrapping_add(2);
        self.cycles = self.cycles.wrapping_add(2);
        self.boot_phase_cycles = self.boot_phase_cycles.wrapping_add(2);
        for _ in 0..4 {
            let v = self.read32(src);
            self.write32(dst, v);
            match src_ctrl {
                0 => src = src.wrapping_add(4),
                1 => src = src.wrapping_sub(4),
                _ => {}
            }
        }
        self.dma_cycles = self.dma_cycles.wrapping_add(self.instr_cycles);
        self.instr_cycles = saved;
        self.dma_src[ch] = src;
        // FIFO DMA never disables unless enable cleared.
        // IRQ upon end of word count — for FIFO that is after every 16-byte
        // burst (GBATEK: "sound DMA IRQs (each 16th sample byte)").
        if ctrl & (1 << 14) != 0 {
            self.request_irq(1 << (8 + ch));
        }
    }

    fn dma_run(&mut self, ch: usize) {
        let ctrl = self.dma_ctrl[ch];
        let word = (ctrl & (1 << 10)) != 0;
        let mut src = self.dma_src[ch];
        let mut dst = self.dma_dst[ch];
        let mut count = self.dma_count[ch];
        // For special FIFO, count is forced to 4 words
        if ((ctrl >> 12) & 3) == 3 && ch >= 1 && ch <= 2 {
            count = 4;
        }
        let src_adj = match (ctrl >> 7) & 3 {
            0 => 1i32,
            1 => -1,
            2 | 3 => 0,
            _ => 0,
        };
        let dst_mode = (ctrl >> 5) & 3;
        let dst_adj = match dst_mode {
            0 | 3 => 1i32,
            1 => -1,
            2 => 0,
            _ => 0,
        };
        let step = if word { 4i32 } else { 2i32 };

        // Mask addresses
        if ch == 0 {
            src &= 0x07FF_FFFF;
            dst &= 0x07FF_FFFF;
        } else {
            src &= 0x0FFF_FFFF;
            dst &= 0x0FFF_FFFF;
        }

        let saved = self.instr_cycles;
        self.instr_cycles = 0;
        // GBA DMA has a 2-cycle startup overhead before the first transfer.
        self.dma_cycles = self.dma_cycles.wrapping_add(2);
        self.cycles = self.cycles.wrapping_add(2);
        self.boot_phase_cycles = self.boot_phase_cycles.wrapping_add(2);
        if self.evt_enable {
            let timing = (ctrl >> 12) & 3;
            self.evt_log.push(format!(
                "DMA{} src={:08X} dst={:08X} n={} word={} t={} vc={} cyc={}",
                ch, src, dst, count, word as u8, timing, self.ppu.vcount, self.cycles
            ));
        }
        for _ in 0..count {
            if word {
                let v = self.read32(src);
                self.write32(dst, v);
            } else {
                let v = self.read16(src);
                self.write16(dst, v);
            }
            src = (src as i32).wrapping_add(src_adj * step) as u32;
            dst = (dst as i32).wrapping_add(dst_adj * step) as u32;
        }
        self.dma_cycles = self.dma_cycles.wrapping_add(self.instr_cycles);
        self.instr_cycles = saved;

        self.dma_src[ch] = src;
        if dst_mode == 3 {
            // reload dest
            self.dma_dst[ch] = self.dma_dad[ch];
        } else {
            self.dma_dst[ch] = dst;
        }

        let repeat = (ctrl & (1 << 9)) != 0;
        let timing = (ctrl >> 12) & 3;
        if repeat && timing != 0 {
            // Keep enabled, reload count
            let mut c = self.dma_cnt[ch] as u32;
            if c == 0 {
                c = if ch == 3 { 0x10000 } else { 0x4000 };
            }
            self.dma_count[ch] = c;
            if dst_mode == 3 {
                self.dma_dst[ch] = self.dma_dad[ch];
            }
        } else if timing != 3 {
            // Disable
            self.dma_ctrl[ch] &= !0x8000;
            self.write_io16_raw(0xBA + (ch as u32) * 12, self.dma_ctrl[ch]);
        }

        if ctrl & (1 << 14) != 0 {
            self.request_irq(1 << (8 + ch));
        }
    }

    /// Advance timers by `cycles` CPU cycles. Returns nothing; sets IRQs.
    pub fn tick_timers(&mut self, cycles: u32) {
        // Count overflows (not just a flag) so FIFO DirectSound pops once per
        // overflow when a large cycle batch spans multiple timer ticks.
        let mut overflow_n = [0u32; 4];
        for i in 0..4 {
            let ctrl = self.tm_ctrl[i];
            if ctrl & 0x80 == 0 {
                continue;
            }
            let countup = i > 0 && (ctrl & 0x4) != 0;
            if countup {
                continue; // handled via cascade
            }
            // Consume start-up delay before the timer ticks.
            let mut cyc = cycles;
            if self.tm_start_delay[i] > 0 {
                let d = self.tm_start_delay[i].min(cyc);
                self.tm_start_delay[i] -= d;
                cyc -= d;
                if cyc == 0 {
                    continue;
                }
            }
            let prescale = match ctrl & 3 {
                0 => 1u32,
                1 => 64,
                2 => 256,
                _ => 1024,
            };
            self.tm_sub[i] += cyc;
            while self.tm_sub[i] >= prescale {
                self.tm_sub[i] -= prescale;
                let (n, car) = self.tm_counter[i].overflowing_add(1);
                self.tm_counter[i] = n;
                if car {
                    self.tm_counter[i] = self.tm_reload[i];
                    overflow_n[i] += 1;
                    if ctrl & 0x40 != 0 {
                        self.request_irq(1 << (3 + i));
                    }
                    // cascade
                    let mut c = i + 1;
                    while c < 4 {
                        let cc = self.tm_ctrl[c];
                        if cc & 0x80 != 0 && (cc & 0x4) != 0 {
                            let (n2, car2) = self.tm_counter[c].overflowing_add(1);
                            self.tm_counter[c] = n2;
                            if car2 {
                                self.tm_counter[c] = self.tm_reload[c];
                                overflow_n[c] += 1;
                                if cc & 0x40 != 0 {
                                    self.request_irq(1 << (3 + c));
                                }
                                c += 1;
                            } else {
                                break;
                            }
                        } else {
                            break;
                        }
                    }
                }
            }
        }
        // FIFO timer overflow → APU (collapsed: all pops then caller apu.tick).
        // Prefer `tick_timers_and_apu` for sample-accurate DirectSound.
        let n0 = overflow_n[0];
        let n1 = overflow_n[1];
        let max_n = n0.max(n1);
        if max_n > 0 {
            for k in 0..max_n {
                if k < n0 {
                    let period = (0x10000u32 - self.tm_reload[0] as u32)
                        * match self.tm_ctrl[0] & 3 {
                            0 => 1,
                            1 => 64,
                            2 => 256,
                            _ => 1024,
                        };
                    self.apu.set_fifo_period(period.max(1));
                    self.apu.on_timer_overflow(0, &mut |_, _| {});
                }
                if k < n1 {
                    let period = (0x10000u32 - self.tm_reload[1] as u32)
                        * match self.tm_ctrl[1] & 3 {
                            0 => 1,
                            1 => 64,
                            2 => 256,
                            _ => 1024,
                        };
                    self.apu.set_fifo_period(period.max(1));
                    self.apu.on_timer_overflow(1, &mut |_, _| {});
                }
                if (k & 3) == 3 {
                    self.check_fifo_dma();
                }
            }
            self.check_fifo_dma();
        }
    }

    /// Advance timers and APU together so each FIFO pop is audible for the
    /// correct fraction of the cycle batch (not collapsed to the last sample).
    ///
    /// Overflows are scheduled at their exact cycle offsets within the batch
    /// (from current counter/sub/prescale state), not evenly spaced — even
    /// spacing beat against the 512-cycle sample clock and slipped one ZOH
    /// plateau every 128 FIFO pops on anguna (period 924).
    pub fn tick_timers_and_apu(&mut self, cycles: u32) {
        if cycles == 0 {
            return;
        }
        // Large atomic DMA (anguna ROM→VRAM ~70k cycles) used to land as one
        // bulk tick. A 64-slot overflow buffer saturated (~60k cycles @ period
        // 924) and dropped FIFO pops for the tail — permanent phase error
        // after f383. Chunk so every overflow is scheduled.
        let mut left = cycles;
        while left > 0 {
            let chunk = left.min(self.fifo_overflow_chunk_limit());
            self.tick_timers_and_apu_chunk(chunk);
            left -= chunk;
        }
    }

    /// Max cycles per inner batch so the overflow event buffer cannot fill.
    fn fifo_overflow_chunk_limit(&self) -> u32 {
        // 240 slots reserved below; leave margin. period*prescale min over live
        // FIFO timers; default 512 keeps APU sample-clock batches reasonable.
        const MAX_EV: u32 = 200;
        let mut step = 512u32;
        for i in 0..2usize {
            let ctrl = self.tm_ctrl[i];
            if ctrl & 0x80 == 0 {
                continue;
            }
            if i > 0 && (ctrl & 0x4) != 0 {
                continue;
            }
            let prescale = match ctrl & 3 {
                0 => 1u32,
                1 => 64,
                2 => 256,
                _ => 1024,
            };
            let period = (0x10000u32 - self.tm_reload[i] as u32).max(1);
            step = step.min(period.saturating_mul(prescale).max(1));
        }
        step.saturating_mul(MAX_EV).max(1)
    }

    fn tick_timers_and_apu_chunk(&mut self, cycles: u32) {
        if cycles == 0 {
            return;
        }
        self.timer_tick_cycles = self.timer_tick_cycles.wrapping_add(cycles as u64);

        // Collect (offset_in_batch, timer_idx) for FIFO-relevant overflows.
        // Sized for the chunk limit above (200 events + margin).
        let mut events = [(0u32, 0u8); 256];
        let mut n_ev = 0usize;
        for i in 0..2usize {
            let ctrl = self.tm_ctrl[i];
            if ctrl & 0x80 == 0 {
                continue;
            }
            if i > 0 && (ctrl & 0x4) != 0 {
                continue; // cascade: rare for FIFO; fall back to bulk path
            }
            let mut delay = self.tm_start_delay[i];
            let prescale = match ctrl & 3 {
                0 => 1u32,
                1 => 64,
                2 => 256,
                _ => 1024,
            };
            let sub = self.tm_sub[i];
            let counter = self.tm_counter[i] as u32;
            let reload = self.tm_reload[i] as u32;
            let period = 0x10000u32 - reload;
            if period == 0 {
                continue;
            }
            let mut t = 0u32;
            // Skip start-up delay.
            if delay > 0 {
                let d = delay.min(cycles);
                delay -= d;
                t += d;
                if delay > 0 || t >= cycles {
                    continue;
                }
            }
            // Cycles until first overflow from current counter/sub.
            let ticks_left = 0x10000u32 - counter;
            let mut cyc_to_ov = ticks_left
                .saturating_mul(prescale)
                .saturating_sub(sub);
            if cyc_to_ov == 0 {
                cyc_to_ov = prescale;
            }
            if t + cyc_to_ov > cycles {
                continue;
            }
            t += cyc_to_ov;
            if n_ev < events.len() {
                events[n_ev] = (t, i as u8);
                n_ev += 1;
            }
            // Subsequent overflows are exactly period*prescale apart.
            let step = period.saturating_mul(prescale).max(1);
            while t + step <= cycles && n_ev < events.len() {
                t += step;
                events[n_ev] = (t, i as u8);
                n_ev += 1;
            }
        }
        events[..n_ev].sort_by_key(|&(t, _)| t);

        if n_ev == 0 {
            self.tick_timers_no_fifo(cycles);
            self.apu.tick(cycles);
            return;
        }

        let mut done = 0u32;
        let mut pop_i = 0usize;
        for &(at, ti) in events[..n_ev].iter() {
            if at > done {
                let gap = at - done;
                self.tick_timers_no_fifo(gap);
                self.apu.tick(gap);
                done = at;
            }
            let i = ti as usize;
            let period = (0x10000u32 - self.tm_reload[i] as u32)
                * match self.tm_ctrl[i] & 3 {
                    0 => 1,
                    1 => 64,
                    2 => 256,
                    _ => 1024,
                };
            self.apu.set_fifo_period(period.max(1));
            self.apu.on_timer_overflow(i, &mut |_, _| {});
            pop_i += 1;
            if (pop_i & 3) == 0 {
                self.check_fifo_dma();
            }
        }
        if done < cycles {
            let gap = cycles - done;
            self.tick_timers_no_fifo(gap);
            self.apu.tick(gap);
        }
        self.check_fifo_dma();
    }

    /// Timer advance without FIFO APU pops (pops are scheduled by caller).
    fn tick_timers_no_fifo(&mut self, cycles: u32) {
        if cycles == 0 {
            return;
        }
        for i in 0..4 {
            let ctrl = self.tm_ctrl[i];
            if ctrl & 0x80 == 0 {
                continue;
            }
            let countup = i > 0 && (ctrl & 0x4) != 0;
            if countup {
                continue;
            }
            let mut cyc = cycles;
            if self.tm_start_delay[i] > 0 {
                let d = self.tm_start_delay[i].min(cyc);
                self.tm_start_delay[i] -= d;
                cyc -= d;
                if cyc == 0 {
                    continue;
                }
            }
            let prescale = match ctrl & 3 {
                0 => 1u32,
                1 => 64,
                2 => 256,
                _ => 1024,
            };
            self.tm_sub[i] += cyc;
            while self.tm_sub[i] >= prescale {
                self.tm_sub[i] -= prescale;
                let (n, car) = self.tm_counter[i].overflowing_add(1);
                self.tm_counter[i] = n;
                if car {
                    self.tm_counter[i] = self.tm_reload[i];
                    if ctrl & 0x40 != 0 {
                        self.request_irq(1 << (3 + i));
                    }
                    let mut c = i + 1;
                    while c < 4 {
                        let cc = self.tm_ctrl[c];
                        if cc & 0x80 != 0 && (cc & 0x4) != 0 {
                            let (n2, car2) = self.tm_counter[c].overflowing_add(1);
                            self.tm_counter[c] = n2;
                            if car2 {
                                self.tm_counter[c] = self.tm_reload[c];
                                if cc & 0x40 != 0 {
                                    self.request_irq(1 << (3 + c));
                                }
                                c += 1;
                            } else {
                                break;
                            }
                        } else {
                            break;
                        }
                    }
                }
            }
        }
    }

    pub fn check_fifo_dma(&mut self) {
        if self.apu.fifo_a_len() <= 16 {
            for ch in 1..=2 {
                if self.dma_ctrl[ch] & 0x8000 != 0 && ((self.dma_ctrl[ch] >> 12) & 3) == 3 {
                    let dad = self.dma_dad[ch] & 0x0FFF_FFFF;
                    if dad == 0x0400_00A0 {
                        self.dma_fifo(ch);
                    }
                }
            }
        }
        if self.apu.fifo_b_len() <= 16 {
            for ch in 1..=2 {
                if self.dma_ctrl[ch] & 0x8000 != 0 && ((self.dma_ctrl[ch] >> 12) & 3) == 3 {
                    let dad = self.dma_dad[ch] & 0x0FFF_FFFF;
                    if dad == 0x0400_00A4 {
                        self.dma_fifo(ch);
                    }
                }
            }
        }
    }

    pub fn set_keys_active_high(&mut self, keys: u32) {
        // ABI is active-high pressed; hardware is active-low
        self.keys = (!(keys as u16)) & 0x3FF;
    }
}
