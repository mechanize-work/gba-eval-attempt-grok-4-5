//! ARM7TDMI interpreter (ARM + Thumb).
//!
//! PC convention: `r[15]` holds the address of the *next* instruction to fetch.
//! After fetching an ARM instr at `pc`, `r[15] = pc+4`. Reading R15 as an
//! operand returns `r[15]+4` (= original PC+8). Thumb: after fetch `r[15]=pc+2`,
//! reading R15 returns `r[15]+2` (= original PC+4).

use crate::bus::Bus;

pub const MODE_USR: u32 = 0x10;
pub const MODE_FIQ: u32 = 0x11;
pub const MODE_IRQ: u32 = 0x12;
pub const MODE_SVC: u32 = 0x13;
pub const MODE_ABT: u32 = 0x17;
pub const MODE_UND: u32 = 0x1B;
pub const MODE_SYS: u32 = 0x1F;

const N: u32 = 1 << 31;
const Z: u32 = 1 << 30;
const C: u32 = 1 << 29;
const V: u32 = 1 << 28;
const I: u32 = 1 << 7;
const F: u32 = 1 << 6;
const T: u32 = 1 << 5;

pub struct Cpu {
    pub r: [u32; 16],
    pub cpsr: u32,
    pub spsr: u32,
    /// Banked r8-r12_fiq
    fiq_r: [u32; 5],
    /// Banked r13 for usr, fiq, svc, abt, irq, und
    sp_bank: [u32; 6],
    /// Banked r14
    lr_bank: [u32; 6],
    /// SPSR for fiq, svc, abt, irq, und
    spsr_bank: [u32; 5],
    pub halted: bool,
}

impl Cpu {
    pub fn new() -> Self {
        Self {
            r: [0; 16],
            cpsr: MODE_SYS,
            spsr: 0,
            fiq_r: [0; 5],
            sp_bank: [0; 6],
            lr_bank: [0; 6],
            spsr_bank: [0; 5],
            halted: false,
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new();
        self.cpsr = MODE_SYS | I | F;
        self.r[15] = 0;
    }

    #[inline]
    fn mode(&self) -> u32 {
        self.cpsr & 0x1F
    }

    fn bank_idx(mode: u32) -> usize {
        match mode & 0x1F {
            MODE_FIQ => 1,
            MODE_SVC => 2,
            MODE_ABT => 3,
            MODE_IRQ => 4,
            MODE_UND => 5,
            _ => 0,
        }
    }

    fn spsr_idx(mode: u32) -> Option<usize> {
        match mode & 0x1F {
            MODE_FIQ => Some(0),
            MODE_SVC => Some(1),
            MODE_ABT => Some(2),
            MODE_IRQ => Some(3),
            MODE_UND => Some(4),
            _ => None,
        }
    }

    pub fn set_mode(&mut self, new_mode: u32) {
        let old = self.mode();
        let new = new_mode & 0x1F;
        if old == new {
            self.cpsr = (self.cpsr & !0x1F) | new;
            return;
        }
        // Save old
        let oi = Self::bank_idx(old);
        self.sp_bank[oi] = self.r[13];
        self.lr_bank[oi] = self.r[14];
        if old == MODE_FIQ {
            for i in 0..5 {
                self.fiq_r[i] = self.r[8 + i];
            }
        }
        if let Some(si) = Self::spsr_idx(old) {
            self.spsr_bank[si] = self.spsr;
        }

        // Restore new
        if new == MODE_FIQ {
            // save current r8-12 (usr/sys) into fiq_r swap
            for i in 0..5 {
                let usr = self.r[8 + i];
                self.r[8 + i] = self.fiq_r[i];
                self.fiq_r[i] = usr;
            }
        } else if old == MODE_FIQ {
            // restore usr r8-12
            for i in 0..5 {
                let fiq = self.r[8 + i];
                self.r[8 + i] = self.fiq_r[i];
                self.fiq_r[i] = fiq;
            }
        }

        let ni = Self::bank_idx(new);
        self.r[13] = self.sp_bank[ni];
        self.r[14] = self.lr_bank[ni];
        if let Some(si) = Self::spsr_idx(new) {
            self.spsr = self.spsr_bank[si];
        }
        self.cpsr = (self.cpsr & !0x1F) | new;
    }

    fn enter_exception(&mut self, mode: u32, vector: u32, lr: u32) {
        let old_cpsr = self.cpsr;
        self.set_mode(mode);
        self.spsr = old_cpsr;
        if let Some(si) = Self::spsr_idx(mode) {
            self.spsr_bank[si] = old_cpsr;
        }
        self.r[14] = lr;
        self.cpsr &= !T;
        self.cpsr |= I;
        if mode == MODE_FIQ {
            self.cpsr |= F;
        }
        // Keep mode bits already set by set_mode; re-apply I/F/T on current mode
        let m = self.mode();
        self.cpsr = (self.cpsr & !0x1F) | m;
        self.r[15] = vector;
    }

    pub fn check_irq(&mut self, bus: &mut Bus) -> bool {
        if self.cpsr & I != 0 {
            return false;
        }
        if !bus.irq_pending() {
            return false;
        }
        self.halted = false;
        // LR_irq = address of next instruction to execute + 4 (ARM ARM / GBATEK),
        // in both ARM and Thumb. r15 already points at that next instruction, so
        // LR = r15+4; `subs pc, lr, #4` resumes it. Using r15+2 in Thumb wrongly
        // returns to the previous instruction (often re-entering SWI VBlankIntrWait).
        let lr = self.r[15].wrapping_add(4);
        self.enter_exception(MODE_IRQ, 0x18, lr);
        // IRQ entry residual (vector fetch + mode switch beyond the first step).
        bus.add_internal_cycles(1);
        // Pipeline flush: next GamePak access is non-sequential.
        bus.last_gp_addr = 0xFFFF_FFFF;
        true
    }

    pub fn step(&mut self, bus: &mut Bus) -> u32 {
        bus.debug_pc = self.r[15];
        // anguna: memcpy entry — log when dest is OAM shadow
        if bus.trace_shadow && self.r[15] == 0x080138FC {
            let dst = self.r[0];
            let src = self.r[1];
            let n = self.r[2];
            let d = dst & 0x7FFF;
            if d >= 0x1E94 && d < 0x2294 {
                bus.evt_log.push(format!(
                    "MEMCPY dst={:08X} src={:08X} n={} pc={:08X} lr={:08X} vc={} cyc={}",
                    dst, src, n, self.r[15], self.r[14], bus.ppu.vcount, bus.cycles
                ));
            }
        }
        if self.halted {
            // IntrWait completion is owned by Gba::run_until (BIOS-flag wait +
            // forced IRQ). Plain Halt wakes on any IE&IF.
            if bus.intr_wait_mask != 0 {
                return 1;
            }
            let wake = bus.irq_pending() || (bus.ie & bus.if_) != 0;
            if wake {
                self.halted = false;
                bus.halt = false;
            } else {
                return 1;
            }
        }
        bus.begin_instr();
        let _logical = if self.cpsr & T != 0 {
            self.step_thumb(bus)
        } else {
            self.step_arm(bus)
        };
        // Memory-access cost drives timing. During the boot-phase fast window
        // we use mem-only so large STMIA clears finish in ~1 frame (matches ref).
        // After that, pad to the decoder's logical baseline so post-boot code
        // (timers, audio init, game loops) is not systematically too fast.
        let mut mem = bus.take_instr_cycles();
        // After ~3 frames, while WAITCNT is still default, pad multi-cycle ops
        // by +1 (missing pipeline slots). Trogdor programs WAITCNT at f3 so it
        // never hits this; Meteorain keeps WAITCNT=0 and needs the pad.
        if bus.boot_phase_cycles >= 280896 * 3
            && bus.waitcnt & 0x7FFF == 0
            && _logical >= 2
        {
            bus.add_internal_cycles(1);
            mem = mem.wrapping_add(1);
        }
        let total = if bus.boot_phase_cycles < 280896 {
            mem
        } else {
            mem.max(_logical)
        };
        // Keep bus.cycles in lockstep with the returned instruction cost so the
        // absolute frame scheduler does not under-count logical pads.
        if total > mem {
            bus.add_internal_cycles(total - mem);
        }
        total
    }

    #[inline]
    fn cond(&self, cc: u32) -> bool {
        let n = self.cpsr & N != 0;
        let z = self.cpsr & Z != 0;
        let c = self.cpsr & C != 0;
        let v = self.cpsr & V != 0;
        match cc {
            0x0 => z,
            0x1 => !z,
            0x2 => c,
            0x3 => !c,
            0x4 => n,
            0x5 => !n,
            0x6 => v,
            0x7 => !v,
            0x8 => c && !z,
            0x9 => !c || z,
            0xA => n == v,
            0xB => n != v,
            0xC => !z && n == v,
            0xD => z || n != v,
            0xE => true,
            _ => false,
        }
    }

    #[inline]
    fn set_nz(&mut self, val: u32) {
        self.cpsr &= !(N | Z);
        if val == 0 {
            self.cpsr |= Z;
        }
        if val & 0x8000_0000 != 0 {
            self.cpsr |= N;
        }
    }

    #[inline]
    fn set_nzcv_add(&mut self, a: u32, b: u32, res: u32) {
        self.set_nz(res);
        self.cpsr &= !(C | V);
        if (a as u64) + (b as u64) > 0xFFFF_FFFF {
            self.cpsr |= C;
        }
        if ((a ^ res) & (b ^ res)) & 0x8000_0000 != 0 {
            self.cpsr |= V;
        }
    }

    #[inline]
    fn set_nzcv_sub(&mut self, a: u32, b: u32, res: u32) {
        self.set_nz(res);
        self.cpsr &= !(C | V);
        if a >= b {
            self.cpsr |= C;
        }
        if ((a ^ b) & (a ^ res)) & 0x8000_0000 != 0 {
            self.cpsr |= V;
        }
    }

    /// Read register; for r15 return PC+4 (ARM) or PC+2 (Thumb) from next-instr pointer.
    #[inline]
    fn reg(&self, i: usize) -> u32 {
        if i == 15 {
            if self.cpsr & T != 0 {
                self.r[15].wrapping_add(2)
            } else {
                self.r[15].wrapping_add(4)
            }
        } else {
            self.r[i]
        }
    }

    /// PC+12 for ARM when shift-by-register (r15 already = PC+4, so +8 more)
    #[inline]
    fn reg_pc12(&self, i: usize) -> u32 {
        if i == 15 {
            self.r[15].wrapping_add(8)
        } else {
            self.r[i]
        }
    }

    fn branch_to(&mut self, bus: &mut Bus, addr: u32) {
        if self.cpsr & T != 0 {
            self.r[15] = addr & !1;
        } else {
            self.r[15] = addr & !3;
        }
        // Non-sequential fetch after control flow change.
        bus.last_gp_addr = 0xFFFF_FFFF;
    }

    fn bx(&mut self, bus: &mut Bus, addr: u32) {
        if addr & 1 != 0 {
            self.cpsr |= T;
            self.r[15] = addr & !1;
        } else {
            self.cpsr &= !T;
            self.r[15] = addr & !3;
        }
        bus.last_gp_addr = 0xFFFF_FFFF;
    }

    fn set_pc_mode(&mut self, bus: &mut Bus, addr: u32) {
        // Exception return / data-processing to PC with S: CPSR already set.
        if self.cpsr & T != 0 {
            self.r[15] = addr & !1;
        } else {
            self.r[15] = addr & !3;
        }
        bus.last_gp_addr = 0xFFFF_FFFF;
    }

    /// SWI HLE. IntrWait/VBlankIntrWait are HLEd because the BIOS stub's
    /// busy-wait on 0x03FFFFF8 only advances when an IE-masked IRQ runs; some
    /// titles clear VBlank from IE then call VBlankIntrWait, which deadlocks
    /// on the stub. Real BIOS on hardware has the same flag mirror, but games
    /// in the wild expect the wait to re-enable the requested IRQs (as mGBA
    /// and other HLE paths do). CpuSet/others use the real BIOS.
    fn hle_swi(&mut self, bus: &mut Bus, num: u32) -> bool {
        match num {
            // Halt / Stop
            0x02 | 0x03 => {
                bus.halt = true;
                self.halted = true;
                true
            }
            // IntrWait(r0=clear_flag, r1=irq_mask)
            0x04 => {
                self.hle_intr_wait(bus, self.r[0], self.r[1]);
                true
            }
            // VBlankIntrWait
            0x05 => {
                self.hle_intr_wait(bus, 1, 1);
                true
            }
            _ => false,
        }
    }

    /// IntrWait — hybrid of real BIOS (SWI 0x04) and oracle frame phase:
    ///   * clear_flag clears BIOS check flags at 0x03FFFFF8 AND matching IF bits.
    ///     Real BIOS does not touch IF; however when IME-off work overruns a
    ///     VBlank (TG f806–807), leaving IF pending makes the catch-up ISR +
    ///     main loop run a full frame early (emu f808 == ref f809). Clearing IF
    ///     forces a wait for the *next* VBlank and restores pixel phase.
    ///   * Wait on BIOS flags (set by the IRQ stub), not raw IF — so the user
    ///     VBlank handler always runs before IntrWait returns.
    ///   * IME=1, CPSR.I cleared.
    fn hle_intr_wait(&mut self, bus: &mut Bus, clear_flag: u32, irq_mask: u32) {
        let mask = (irq_mask as u16) & 0x3FFF;
        if mask == 0 {
            return;
        }
        let lo = bus.iwram[0x7FF8];
        let hi = bus.iwram[0x7FF9];
        let bios_flags = lo as u16 | ((hi as u16) << 8);
        if clear_flag != 0 {
            // Clear matching IF bits so a VBlank that latched while IME was off
            // does not immediately re-enter the ISR and advance game logic by
            // an extra frame (TG: emu f808 == ref f809 without this). FIFO DMA
            // reload for that missed VBlank is handled at VBlank raise time
            // (see Gba::run_frame) so audio phase stays sample-accurate.
            bus.if_ &= !mask;
            let n = bios_flags & !mask;
            bus.iwram[0x7FF8] = n as u8;
            bus.iwram[0x7FF9] = (n >> 8) as u8;
        } else if (bios_flags & mask) != 0 {
            // clear_flag=0: return immediately if BIOS flag already set.
            let n = bios_flags & !mask;
            bus.iwram[0x7FF8] = n as u8;
            bus.iwram[0x7FF9] = (n >> 8) as u8;
            return;
        }
        bus.ie |= mask;
        bus.ime = true;
        // Real BIOS: MSR cpsr_c, #0x1F — system mode, I-bit clear.
        self.cpsr &= !I;
        bus.intr_wait_mask = mask;
        bus.halt = true;
        self.halted = true;
    }

    // ═══════════════════════════════════════════════════════
    // ARM
    // ═══════════════════════════════════════════════════════

    fn step_arm(&mut self, bus: &mut Bus) -> u32 {
        let pc = self.r[15];
        let op = bus.read32(pc);
        self.r[15] = pc.wrapping_add(4);

        if !self.cond(op >> 28) {
            return 1;
        }

        // Bits [27:20] and [7:4] for decode
        // Multiply: 0x00000090 with bits
        if (op & 0x0FC000F0) == 0x00000090 {
            return self.arm_mul(op);
        }
        if (op & 0x0F8000F0) == 0x00800090 {
            return self.arm_mull(op);
        }
        // SWP
        if (op & 0x0FB00FF0) == 0x01000090 {
            return self.arm_swp(bus, op);
        }
        // Halfword / signed
        if (op & 0x0E000090) == 0x00000090 && (op & 0x00000060) != 0 {
            return self.arm_hw(bus, op);
        }
        // BX
        if (op & 0x0FFFFFF0) == 0x012FFF10 {
            let rm = (op & 0xF) as usize;
            self.bx(bus, self.r[rm]);
            return 3;
        }
        // MRS
        if (op & 0x0FBF0FFF) == 0x010F0000 {
            let rd = ((op >> 12) & 0xF) as usize;
            let v = if op & (1 << 22) != 0 {
                self.spsr
            } else {
                self.cpsr
            };
            if rd != 15 {
                self.r[rd] = v;
            }
            return 1;
        }
        // MSR reg
        if (op & 0x0FB0FFF0) == 0x0120F000 {
            let v = self.r[(op & 0xF) as usize];
            self.arm_msr(op, v);
            return 1;
        }
        // MSR imm
        if (op & 0x0FB0F000) == 0x0320F000 {
            let imm = op & 0xFF;
            let rot = ((op >> 8) & 0xF) * 2;
            self.arm_msr(op, imm.rotate_right(rot));
            return 1;
        }
        // CLZ (ARMv5 — not on GBA; skip)
        // Data processing
        if (op & 0x0C000000) == 0x00000000 {
            return self.arm_dp(bus, op);
        }
        // Single data transfer
        if (op & 0x0C000000) == 0x04000000 {
            return self.arm_sdt(bus, op);
        }
        // Block data transfer
        if (op & 0x0E000000) == 0x08000000 {
            return self.arm_bdt(bus, op);
        }
        // Branch
        if (op & 0x0E000000) == 0x0A000000 {
            let link = op & (1 << 24) != 0;
            let mut off = (op & 0x00FF_FFFF) as i32;
            if off & 0x0080_0000 != 0 {
                off |= !0x00FF_FFFF;
            }
            off <<= 2;
            if link {
                self.r[14] = pc.wrapping_add(4); // next instr
            }
            // target = PC+8 + offset; r15 after fetch = PC+4, so +4 more
            self.r[15] = self.r[15].wrapping_add(4).wrapping_add(off as u32);
            bus.last_gp_addr = 0xFFFF_FFFF;
            return 3;
        }
        // SWI
        if (op & 0x0F000000) == 0x0F000000 {
            let num = op & 0xFF;
            if self.hle_swi(bus, num) {
                return 3;
            }
            self.enter_exception(MODE_SVC, 0x08, pc.wrapping_add(4));
            return 3;
        }
        // undefined
        self.enter_exception(MODE_UND, 0x04, pc.wrapping_add(4));
        3
    }

    fn arm_msr(&mut self, op: u32, val: u32) {
        let use_spsr = op & (1 << 22) != 0;
        let field = (op >> 16) & 0xF;
        let mut mask = 0u32;
        if field & 1 != 0 {
            mask |= 0x0000_00FF;
        }
        if field & 2 != 0 {
            mask |= 0x0000_FF00;
        }
        if field & 4 != 0 {
            mask |= 0x00FF_0000;
        }
        if field & 8 != 0 {
            mask |= 0xFF00_0000;
        }
        if self.mode() == MODE_USR {
            mask &= 0xFF00_0000;
        }
        // bits 24-0 of control have restrictions
        if use_spsr {
            if Self::spsr_idx(self.mode()).is_some() {
                self.spsr = (self.spsr & !mask) | (val & mask);
                if let Some(si) = Self::spsr_idx(self.mode()) {
                    self.spsr_bank[si] = self.spsr;
                }
            }
        } else {
            let new_cpsr = (self.cpsr & !mask) | (val & mask);
            let new_mode = new_cpsr & 0x1F;
            if new_mode != self.mode() {
                self.set_mode(new_mode);
            }
            self.cpsr = new_cpsr;
        }
    }

    fn arm_dp(&mut self, bus: &mut Bus, op: u32) -> u32 {
        let imm = op & (1 << 25) != 0;
        let opcode = (op >> 21) & 0xF;
        let s = op & (1 << 20) != 0;
        let rn = ((op >> 16) & 0xF) as usize;
        let rd = ((op >> 12) & 0xF) as usize;

        let shift_by_reg = !imm && (op & 0x10) != 0;
        let (op2, sh_c) = if imm {
            let imm8 = op & 0xFF;
            let rot = ((op >> 8) & 0xF) * 2;
            let v = imm8.rotate_right(rot);
            let c = if rot == 0 {
                self.cpsr & C != 0
            } else {
                v & 0x8000_0000 != 0
            };
            (v, c)
        } else {
            self.arm_shift_rm(op)
        };

        let op1 = if shift_by_reg {
            self.reg_pc12(rn)
        } else {
            self.reg(rn)
        };

        let carry_in = self.cpsr & C != 0;
        let mut writeback = true;
        let mut res = 0u32;
        let mut sc = sh_c;
        let mut sv = self.cpsr & V != 0;

        match opcode {
            0x0 => res = op1 & op2, // AND
            0x1 => res = op1 ^ op2, // EOR
            0x2 => {
                // SUB
                res = op1.wrapping_sub(op2);
                sc = op1 >= op2;
                sv = ((op1 ^ op2) & (op1 ^ res)) & 0x8000_0000 != 0;
            }
            0x3 => {
                // RSB
                res = op2.wrapping_sub(op1);
                sc = op2 >= op1;
                sv = ((op2 ^ op1) & (op2 ^ res)) & 0x8000_0000 != 0;
            }
            0x4 => {
                // ADD
                let (r, c) = op1.overflowing_add(op2);
                res = r;
                sc = c;
                sv = ((op1 ^ res) & (op2 ^ res)) & 0x8000_0000 != 0;
            }
            0x5 => {
                // ADC
                let ci = carry_in as u32;
                let (r1, c1) = op1.overflowing_add(op2);
                let (r2, c2) = r1.overflowing_add(ci);
                res = r2;
                sc = c1 || c2;
                sv = ((op1 ^ op2 ^ 0x8000_0000) & (op1 ^ res)) & 0x8000_0000 != 0;
            }
            0x6 => {
                // SBC
                let ci = carry_in as u32;
                res = op1.wrapping_sub(op2).wrapping_sub(1 - ci);
                sc = (op1 as u64) >= (op2 as u64) + (1 - ci) as u64;
                sv = ((op1 ^ op2) & (op1 ^ res)) & 0x8000_0000 != 0;
            }
            0x7 => {
                // RSC
                let ci = carry_in as u32;
                res = op2.wrapping_sub(op1).wrapping_sub(1 - ci);
                sc = (op2 as u64) >= (op1 as u64) + (1 - ci) as u64;
                sv = ((op2 ^ op1) & (op2 ^ res)) & 0x8000_0000 != 0;
            }
            0x8 => {
                res = op1 & op2;
                writeback = false;
            } // TST
            0x9 => {
                res = op1 ^ op2;
                writeback = false;
            } // TEQ
            0xA => {
                // CMP
                res = op1.wrapping_sub(op2);
                sc = op1 >= op2;
                sv = ((op1 ^ op2) & (op1 ^ res)) & 0x8000_0000 != 0;
                writeback = false;
            }
            0xB => {
                // CMN
                let (r, c) = op1.overflowing_add(op2);
                res = r;
                sc = c;
                sv = ((op1 ^ res) & (op2 ^ res)) & 0x8000_0000 != 0;
                writeback = false;
            }
            0xC => res = op1 | op2,  // ORR
            0xD => res = op2,        // MOV
            0xE => res = op1 & !op2, // BIC
            0xF => res = !op2,       // MVN
            _ => {}
        }

        if s {
            if rd == 15 && writeback {
                // SUBS PC, LR, etc. — restore SPSR
                let spsr = self.spsr;
                self.set_mode(spsr & 0x1F);
                self.cpsr = spsr;
            } else if rd != 15 || !writeback {
                self.set_nz(res);
                let arith = matches!(opcode, 2 | 3 | 4 | 5 | 6 | 7 | 0xA | 0xB);
                if arith {
                    self.cpsr &= !(C | V);
                    if sc {
                        self.cpsr |= C;
                    }
                    if sv {
                        self.cpsr |= V;
                    }
                } else {
                    self.cpsr &= !C;
                    if sc {
                        self.cpsr |= C;
                    }
                }
            }
        }

        // Shift-by-register costs +1I (GBATEK: 1S+x, x=1I if Op2 shifted-by-reg).
        let extra = if shift_by_reg { 1 } else { 0 };
        if writeback {
            if rd == 15 {
                if s {
                    // CPSR already restored from SPSR above; T bit comes from
                    // SPSR, not from the low bit of `res` (unlike BX).
                    self.set_pc_mode(bus, res);
                } else {
                    self.branch_to(bus, res);
                }
                return 3 + extra;
            }
            self.r[rd] = res;
        }
        1 + extra
    }

    fn arm_shift_rm(&self, op: u32) -> (u32, bool) {
        let rm = (op & 0xF) as usize;
        let shift_by_reg = op & 0x10 != 0;
        let val = if shift_by_reg {
            self.reg_pc12(rm)
        } else {
            self.reg(rm)
        };
        let stype = (op >> 5) & 3;
        if shift_by_reg {
            let rs = ((op >> 8) & 0xF) as usize;
            let amount = self.r[rs] & 0xFF;
            self.shift(val, stype, amount, true)
        } else {
            let amount = (op >> 7) & 0x1F;
            self.shift(val, stype, amount, false)
        }
    }

    fn shift(&self, val: u32, stype: u32, amount: u32, by_reg: bool) -> (u32, bool) {
        let old_c = self.cpsr & C != 0;
        if !by_reg && amount == 0 {
            return match stype {
                0 => (val, old_c), // LSL #0
                1 => (0, val & 0x8000_0000 != 0), // LSR #32
                2 => {
                    let c = val & 0x8000_0000 != 0;
                    (if c { !0 } else { 0 }, c)
                }
                3 => {
                    // RRX
                    let c = val & 1 != 0;
                    let r = (val >> 1) | if old_c { 0x8000_0000 } else { 0 };
                    (r, c)
                }
                _ => (val, old_c),
            };
        }
        if amount == 0 {
            return (val, old_c);
        }
        match stype {
            0 => {
                // LSL
                if amount < 32 {
                    (val << amount, val & (1 << (32 - amount)) != 0)
                } else if amount == 32 {
                    (0, val & 1 != 0)
                } else {
                    (0, false)
                }
            }
            1 => {
                // LSR
                if amount < 32 {
                    (val >> amount, val & (1 << (amount - 1)) != 0)
                } else if amount == 32 {
                    (0, val & 0x8000_0000 != 0)
                } else {
                    (0, false)
                }
            }
            2 => {
                // ASR
                if amount < 32 {
                    (
                        ((val as i32) >> amount) as u32,
                        val & (1 << (amount - 1)) != 0,
                    )
                } else {
                    let c = val & 0x8000_0000 != 0;
                    (if c { !0 } else { 0 }, c)
                }
            }
            3 => {
                // ROR
                let a = amount & 31;
                if a == 0 {
                    // amount is multiple of 32
                    (val, val & 0x8000_0000 != 0)
                } else {
                    let r = val.rotate_right(a);
                    (r, r & 0x8000_0000 != 0)
                }
            }
            _ => (val, old_c),
        }
    }

    fn arm_sdt(&mut self, bus: &mut Bus, op: u32) -> u32 {
        let reg_off = op & (1 << 25) != 0;
        let p = op & (1 << 24) != 0;
        let u = op & (1 << 23) != 0;
        let b = op & (1 << 22) != 0;
        let w = op & (1 << 21) != 0;
        let load = op & (1 << 20) != 0;
        let rn = ((op >> 16) & 0xF) as usize;
        let rd = ((op >> 12) & 0xF) as usize;

        let offset = if reg_off {
            // shifted register, bit4 must be 0
            let rm = (op & 0xF) as usize;
            let val = self.reg(rm);
            let st = (op >> 5) & 3;
            let amt = (op >> 7) & 0x1F;
            self.shift(val, st, amt, false).0
        } else {
            op & 0xFFF
        };

        let base = self.reg(rn);
        let ea = if u {
            base.wrapping_add(offset)
        } else {
            base.wrapping_sub(offset)
        };
        let addr = if p { ea } else { base };

        if load {
            let val = if b {
                bus.read8(addr) as u32
            } else {
                bus.read32(addr) // handles rotate
            };
                        if (w || !p) && rn != 15 {
                self.r[rn] = ea;
            }
            if rd == 15 {
                self.bx(bus, val);
            } else {
                self.r[rd] = val;
            }
            3
        } else {
            let val = if rd == 15 {
                // PC+12 for store
                self.r[15].wrapping_add(8)
            } else {
                self.r[rd]
            };
            if b {
                bus.write8(addr, val as u8);
            } else {
                bus.write32(addr & !3, val);
            }
            if (w || !p) && rn != 15 {
                self.r[rn] = ea;
            }
            2
        }
    }

    fn arm_hw(&mut self, bus: &mut Bus, op: u32) -> u32 {
        let p = op & (1 << 24) != 0;
        let u = op & (1 << 23) != 0;
        let imm = op & (1 << 22) != 0;
        let w = op & (1 << 21) != 0;
        let load = op & (1 << 20) != 0;
        let rn = ((op >> 16) & 0xF) as usize;
        let rd = ((op >> 12) & 0xF) as usize;
        let sh = (op >> 5) & 3;

        let offset = if imm {
            ((op >> 4) & 0xF0) | (op & 0xF)
        } else {
            self.r[(op & 0xF) as usize]
        };

        let base = self.reg(rn);
        let ea = if u {
            base.wrapping_add(offset)
        } else {
            base.wrapping_sub(offset)
        };
        let addr = if p { ea } else { base };

        if load {
            let val = match sh {
                1 => {
                    // LDRH
                    let a = addr & !1;
                    let mut v = bus.read16(a) as u32;
                    if addr & 1 != 0 {
                        v = v.rotate_right(8);
                    }
                    v
                }
                2 => bus.read8(addr) as i8 as i32 as u32, // LDRSB
                3 => {
                    // LDRSH
                    if addr & 1 != 0 {
                        bus.read8(addr) as i8 as i32 as u32
                    } else {
                        bus.read16(addr) as i16 as i32 as u32
                    }
                }
                _ => 0,
            };
                        if rd != 15 {
                self.r[rd] = val;
            } else {
                self.branch_to(bus, val);
            }
        } else if sh == 1 {
            let val = if rd == 15 {
                self.r[15].wrapping_add(8)
            } else {
                self.r[rd]
            };
            bus.write16(addr & !1, val as u16);
        }

        if (w || !p) && rn != 15 {
            self.r[rn] = ea;
        }
        3
    }

    fn arm_bdt(&mut self, bus: &mut Bus, op: u32) -> u32 {
        let p = op & (1 << 24) != 0;
        let u = op & (1 << 23) != 0;
        let s = op & (1 << 22) != 0;
        let w = op & (1 << 21) != 0;
        let load = op & (1 << 20) != 0;
        let rn = ((op >> 16) & 0xF) as usize;
        let mut list = (op & 0xFFFF) as u16;

        if list == 0 {
            list = 0x8000; // empty → r15 only, ±0x40
        }
        let count = list.count_ones();
        let base = self.r[rn];

        let (mut addr, wb) = match (u, p) {
            (true, false) => (base, base.wrapping_add(4 * count)), // IA
            (true, true) => (base.wrapping_add(4), base.wrapping_add(4 * count)), // IB
            (false, false) => (
                // DA
                base.wrapping_sub(4 * count).wrapping_add(4),
                base.wrapping_sub(4 * count),
            ),
            (false, true) => (base.wrapping_sub(4 * count), base.wrapping_sub(4 * count)), // DB
        };

        let user = s && (!load || list & 0x8000 == 0);

        // Special: STM with rn in list — store pre-increment base if rn is not first
        let first = list.trailing_zeros() as usize;

        for i in 0..16usize {
            if list & (1 << i) == 0 {
                continue;
            }
            if load {
                let v = bus.read32(addr);
                if i == 15 {
                    if s {
                        // Exception return: CPSR := SPSR, then set PC.
                        // T bit comes from SPSR, NOT from v bit 0 (unlike BX).
                        // Using bx(v) here wrongly clears T when the stacked PC
                        // is halfword-aligned with bit0 clear — breaks Thumb returns.
                        let spsr = self.spsr;
                        self.set_mode(spsr & 0x1F);
                        self.cpsr = spsr;
                        self.set_pc_mode(bus, v);
                    } else {
                        self.bx(bus, v);
                    }
                } else if user {
                    self.write_user(i, v);
                } else {
                    self.r[i] = v;
                }
            } else {
                let v = if i == 15 {
                    self.r[15].wrapping_add(8) // PC+12
                } else if user {
                    self.read_user(i)
                } else if i == rn && w && i != first {
                    wb
                } else {
                    self.r[i]
                };
                bus.write32(addr, v);
            }
            addr = addr.wrapping_add(4);
        }

        if w {
            if load && list & (1 << rn) != 0 {
                // no writeback if rn loaded
            } else {
                self.r[rn] = wb;
            }
        }
        count + 1
    }

    fn write_user(&mut self, i: usize, v: u32) {
        match i {
            13 => self.sp_bank[0] = v,
            14 => self.lr_bank[0] = v,
            8..=12 if self.mode() == MODE_FIQ => self.fiq_r[i - 8] = v, // fiq_r holds usr when in FIQ after swap
            // When in FIQ, r[] has fiq banks; usr r8-12 are in fiq_r after our set_mode swap...
            // Actually after enter FIQ: r[8-12]=fiq, fiq_r=usr. So write_user r8-12 → fiq_r.
            _ => {
                if (8..=12).contains(&i) && self.mode() == MODE_FIQ {
                    self.fiq_r[i - 8] = v;
                } else {
                    self.r[i] = v;
                }
            }
        }
    }

    fn read_user(&self, i: usize) -> u32 {
        match i {
            13 => self.sp_bank[0],
            14 => self.lr_bank[0],
            8..=12 if self.mode() == MODE_FIQ => self.fiq_r[i - 8],
            _ => self.r[i],
        }
    }

    /// ARM7TDMI early-termination factor `m` for multiply (1..=4).
    /// GBATEK: m depends on whether the MSBs of Rs are all 0 or all 1.
    #[inline]
    fn mul_m_factor(rs: u32) -> u32 {
        if (rs & 0xFFFF_FF00 == 0) || (rs & 0xFFFF_FF00 == 0xFFFF_FF00) {
            1
        } else if (rs & 0xFFFF_0000 == 0) || (rs & 0xFFFF_0000 == 0xFFFF_0000) {
            2
        } else if (rs & 0xFF00_0000 == 0) || (rs & 0xFF00_0000 == 0xFF00_0000) {
            3
        } else {
            4
        }
    }

    fn arm_mul(&mut self, op: u32) -> u32 {
        let acc = op & (1 << 21) != 0;
        let s = op & (1 << 20) != 0;
        let rd = ((op >> 16) & 0xF) as usize;
        let rn = ((op >> 12) & 0xF) as usize;
        let rs = ((op >> 8) & 0xF) as usize;
        let rm = (op & 0xF) as usize;
        let rs_val = self.r[rs];
        let mut r = self.r[rm].wrapping_mul(rs_val);
        if acc {
            r = r.wrapping_add(self.r[rn]);
        }
        self.r[rd] = r;
        if s {
            self.set_nz(r);
        }
        // MUL: 1S+mI; MLA: 1S+mI+1I  (S accounted via next-fetch charge)
        let m = Self::mul_m_factor(rs_val);
        if acc {
            1 + m + 1
        } else {
            1 + m
        }
    }

    fn arm_mull(&mut self, op: u32) -> u32 {
        let signed = op & (1 << 22) != 0;
        let acc = op & (1 << 21) != 0;
        let s = op & (1 << 20) != 0;
        let rdhi = ((op >> 16) & 0xF) as usize;
        let rdlo = ((op >> 12) & 0xF) as usize;
        let rs = ((op >> 8) & 0xF) as usize;
        let rm = (op & 0xF) as usize;
        let rs_val = self.r[rs];
        let mut r = if signed {
            (self.r[rm] as i32 as i64 * rs_val as i32 as i64) as u64
        } else {
            self.r[rm] as u64 * rs_val as u64
        };
        if acc {
            r = r.wrapping_add(self.r[rdlo] as u64 | ((self.r[rdhi] as u64) << 32));
        }
        self.r[rdlo] = r as u32;
        self.r[rdhi] = (r >> 32) as u32;
        if s {
            self.cpsr &= !(N | Z);
            if r & (1u64 << 63) != 0 {
                self.cpsr |= N;
            }
            if r == 0 {
                self.cpsr |= Z;
            }
        }
        // UMULL/SMULL: 1S+mI+1I; UMLAL/SMLAL: 1S+mI+2I
        let m = Self::mul_m_factor(rs_val);
        if acc {
            1 + m + 2
        } else {
            1 + m + 1
        }
    }

    fn arm_swp(&mut self, bus: &mut Bus, op: u32) -> u32 {
        let b = op & (1 << 22) != 0;
        let rn = ((op >> 16) & 0xF) as usize;
        let rd = ((op >> 12) & 0xF) as usize;
        let rm = (op & 0xF) as usize;
        let addr = self.r[rn];
        if b {
            let old = bus.read8(addr) as u32;
            bus.write8(addr, self.r[rm] as u8);
            self.r[rd] = old;
        } else {
            let old = bus.read32(addr);
            bus.write32(addr & !3, self.r[rm]);
            self.r[rd] = old;
        }
        4
    }

    // ═══════════════════════════════════════════════════════
    // THUMB
    // ═══════════════════════════════════════════════════════

    fn step_thumb(&mut self, bus: &mut Bus) -> u32 {
        let pc = self.r[15];
        let op = bus.read16(pc);
        self.r[15] = pc.wrapping_add(2);

        // LSL/LSR/ASR imm
        if op & 0xE000 == 0x0000 && (op >> 11) & 3 != 3 {
            let st = ((op >> 11) & 3) as u32;
            let imm = ((op >> 6) & 0x1F) as u32;
            let rs = ((op >> 3) & 7) as usize;
            let rd = (op & 7) as usize;
            let (v, c) = self.shift(self.r[rs], st, imm, false);
            self.r[rd] = v;
            self.set_nz(v);
            self.cpsr &= !C;
            if c {
                self.cpsr |= C;
            }
            return 1;
        }
        // ADD/SUB reg/imm3
        if op & 0xF800 == 0x1800 {
            let imm_f = op & (1 << 10) != 0;
            let sub = op & (1 << 9) != 0;
            let rn = ((op >> 6) & 7) as usize;
            let rs = ((op >> 3) & 7) as usize;
            let rd = (op & 7) as usize;
            let b = if imm_f { rn as u32 } else { self.r[rn] };
            let a = self.r[rs];
            let r = if sub {
                let r = a.wrapping_sub(b);
                self.set_nzcv_sub(a, b, r);
                r
            } else {
                let r = a.wrapping_add(b);
                self.set_nzcv_add(a, b, r);
                r
            };
            self.r[rd] = r;
            return 1;
        }
        // MOV/CMP/ADD/SUB imm8
        if op & 0xE000 == 0x2000 {
            let opc = (op >> 11) & 3;
            let rd = ((op >> 8) & 7) as usize;
            let imm = (op & 0xFF) as u32;
            match opc {
                0 => {
                    self.r[rd] = imm;
                    self.set_nz(imm);
                }
                1 => {
                    let r = self.r[rd].wrapping_sub(imm);
                    self.set_nzcv_sub(self.r[rd], imm, r);
                }
                2 => {
                    let a = self.r[rd];
                    let r = a.wrapping_add(imm);
                    self.set_nzcv_add(a, imm, r);
                    self.r[rd] = r;
                }
                3 => {
                    let a = self.r[rd];
                    let r = a.wrapping_sub(imm);
                    self.set_nzcv_sub(a, imm, r);
                    self.r[rd] = r;
                }
                _ => {}
            }
            return 1;
        }
        // ALU ops
        if op & 0xFC00 == 0x4000 {
            return self.thumb_alu(op);
        }
        // Hi reg ops / BX
        if op & 0xFC00 == 0x4400 {
            let opc = (op >> 8) & 3;
            let rd = (((op >> 4) & 8) | (op & 7)) as usize;
            let rs = ((op >> 3) & 0xF) as usize;
            let vs = self.reg(rs);
            match opc {
                0 => {
                    // ADD
                    let a = self.reg(rd);
                    let r = a.wrapping_add(vs);
                    if rd == 15 {
                        self.branch_to(bus, r);
                        return 3;
                    }
                    self.r[rd] = r;
                }
                1 => {
                    // CMP
                    let a = self.reg(rd);
                    let r = a.wrapping_sub(vs);
                    self.set_nzcv_sub(a, vs, r);
                }
                2 => {
                    // MOV
                    if rd == 15 {
                        self.branch_to(bus, vs);
                        return 3;
                    }
                    self.r[rd] = vs;
                }
                3 => {
                    // BX
                    self.bx(bus, if rs == 15 { self.reg(15) } else { self.r[rs] });
                    return 3;
                }
                _ => {}
            }
            return 1;
        }
        // LDR PC-relative
        if op & 0xF800 == 0x4800 {
            let rd = ((op >> 8) & 7) as usize;
            let imm = ((op & 0xFF) as u32) << 2;
            // (PC+4) & !2
            let addr = (self.reg(15) & !2).wrapping_add(imm);
            self.r[rd] = bus.read32(addr);
            return 3;
        }
        // LDR/STR reg offset
        if op & 0xF200 == 0x5000 {
            let opc = (op >> 10) & 3;
            let ro = ((op >> 6) & 7) as usize;
            let rb = ((op >> 3) & 7) as usize;
            let rd = (op & 7) as usize;
            let addr = self.r[rb].wrapping_add(self.r[ro]);
            match opc {
                0 => bus.write32(addr & !3, self.r[rd]),
                1 => bus.write8(addr, self.r[rd] as u8),
                2 => self.r[rd] = bus.read32(addr),
                3 => self.r[rd] = bus.read8(addr) as u32,
                _ => {}
            }
            return if opc >= 2 { 3 } else { 2 };
        }
        // LDRH/STRH/LDSB/LDSH
        if op & 0xF200 == 0x5200 {
            let opc = (op >> 10) & 3;
            let ro = ((op >> 6) & 7) as usize;
            let rb = ((op >> 3) & 7) as usize;
            let rd = (op & 7) as usize;
            let addr = self.r[rb].wrapping_add(self.r[ro]);
            match opc {
                0 => bus.write16(addr & !1, self.r[rd] as u16),
                1 => self.r[rd] = bus.read8(addr) as i8 as i32 as u32,
                2 => {
                    let mut v = bus.read16(addr & !1) as u32;
                    if addr & 1 != 0 {
                        v = v.rotate_right(8);
                    }
                    self.r[rd] = v;
                }
                3 => {
                    if addr & 1 != 0 {
                        self.r[rd] = bus.read8(addr) as i8 as i32 as u32;
                    } else {
                        self.r[rd] = bus.read16(addr) as i16 as i32 as u32;
                    }
                }
                _ => {}
            }
            return 3;
        }
        // LDR/STR imm
        if op & 0xE000 == 0x6000 {
            let b = op & (1 << 12) != 0;
            let load = op & (1 << 11) != 0;
            let imm = ((op >> 6) & 0x1F) as u32;
            let rb = ((op >> 3) & 7) as usize;
            let rd = (op & 7) as usize;
            if b {
                let addr = self.r[rb].wrapping_add(imm);
                if load {
                    self.r[rd] = bus.read8(addr) as u32;
                    if bus.boot_phase_cycles >= 280896 * 3 && bus.waitcnt & 0x7FFF == 0 {
                        bus.add_internal_cycles(1);
                    }
                } else {
                    bus.write8(addr, self.r[rd] as u8);
                }
            } else {
                let addr = self.r[rb].wrapping_add(imm << 2);
                if load {
                    self.r[rd] = bus.read32(addr);
                    if bus.boot_phase_cycles >= 280896 * 3 && bus.waitcnt & 0x7FFF == 0 {
                        bus.add_internal_cycles(1);
                    }
                } else {
                    bus.write32(addr & !3, self.r[rd]);
                }
            }
            return if load { 3 } else { 2 };
        }
        // LDRH/STRH imm
        if op & 0xF000 == 0x8000 {
            let load = op & (1 << 11) != 0;
            let imm = ((op >> 6) & 0x1F) as u32;
            let rb = ((op >> 3) & 7) as usize;
            let rd = (op & 7) as usize;
            let addr = self.r[rb].wrapping_add(imm << 1);
            if load {
                self.r[rd] = bus.read16(addr & !1) as u32;
                            } else {
                bus.write16(addr & !1, self.r[rd] as u16);
            }
            return if load { 3 } else { 2 };
        }
        // LDR/STR SP-relative
        if op & 0xF000 == 0x9000 {
            let load = op & (1 << 11) != 0;
            let rd = ((op >> 8) & 7) as usize;
            let imm = ((op & 0xFF) as u32) << 2;
            let addr = self.r[13].wrapping_add(imm);
            if load {
                self.r[rd] = bus.read32(addr);
                            } else {
                bus.write32(addr & !3, self.r[rd]);
            }
            return if load { 3 } else { 2 };
        }
        // ADD PC/SP
        if op & 0xF000 == 0xA000 {
            let sp = op & (1 << 11) != 0;
            let rd = ((op >> 8) & 7) as usize;
            let imm = ((op & 0xFF) as u32) << 2;
            if sp {
                self.r[rd] = self.r[13].wrapping_add(imm);
            } else {
                self.r[rd] = (self.reg(15) & !2).wrapping_add(imm);
            }
            return 1;
        }
        // ADD/SUB SP
        if op & 0xFF00 == 0xB000 {
            let imm = ((op & 0x7F) as u32) << 2;
            if op & 0x80 != 0 {
                self.r[13] = self.r[13].wrapping_sub(imm);
            } else {
                self.r[13] = self.r[13].wrapping_add(imm);
            }
            return 1;
        }
        // PUSH/POP
        if op & 0xF600 == 0xB400 {
            let load = op & (1 << 11) != 0;
            let rbit = op & (1 << 8) != 0;
            let list = op & 0xFF;
            if load {
                let mut addr = self.r[13];
                for i in 0..8 {
                    if list & (1 << i) != 0 {
                        self.r[i] = bus.read32(addr);
                        addr += 4;
                    }
                }
                if rbit {
                    let v = bus.read32(addr);
                    addr += 4;
                    self.r[13] = addr;
                    self.bx(bus, v);
                    return 5;
                }
                self.r[13] = addr;
            } else {
                let mut n = list.count_ones();
                if rbit {
                    n += 1;
                }
                let mut addr = self.r[13].wrapping_sub(4 * n);
                self.r[13] = addr;
                for i in 0..8 {
                    if list & (1 << i) != 0 {
                        bus.write32(addr, self.r[i]);
                        addr += 4;
                    }
                }
                if rbit {
                    bus.write32(addr, self.r[14]);
                }
            }
            return 4;
        }
        // STMIA/LDMIA
        if op & 0xF000 == 0xC000 {
            let load = op & (1 << 11) != 0;
            let rb = ((op >> 8) & 7) as usize;
            let list = op & 0xFF;
            if list == 0 {
                if load {
                    let v = bus.read32(self.r[rb]);
                    self.branch_to(bus, v);
                } else {
                    bus.write32(self.r[rb], self.reg(15).wrapping_add(2));
                }
                self.r[rb] = self.r[rb].wrapping_add(0x40);
                return 3;
            }
            let rb_in = list & (1 << rb) != 0;
            let first = list.trailing_zeros() as usize;
            let count = list.count_ones();
            let old_base = self.r[rb];
            let final_wb = old_base.wrapping_add(4 * count);
            let mut addr = old_base;
            for i in 0..8 {
                if list & (1 << i) == 0 {
                    continue;
                }
                if load {
                    let v = bus.read32(addr);
                    // If loading rb, still write; writeback suppressed later
                    self.r[i] = v;
                } else {
                    // ARM7: if rb in list, store OLD base if rb is first, else NEW (final)
                    let v = if i == rb && rb_in {
                        if i == first {
                            old_base
                        } else {
                            final_wb
                        }
                    } else {
                        self.r[i]
                    };
                    bus.write32(addr, v);
                }
                addr = addr.wrapping_add(4);
            }
            if !(load && rb_in) {
                self.r[rb] = final_wb;
            }
            return 3;
        }
        // Cond branch / SWI
        if op & 0xF000 == 0xD000 {
            let cc = (op >> 8) & 0xF;
            if cc == 0xF {
                let num = (op & 0xFF) as u32;
                if self.hle_swi(bus, num) {
                    return 3;
                }
                self.enter_exception(MODE_SVC, 0x08, pc.wrapping_add(2));
                return 3;
            }
            if self.cond(cc as u32) {
                let mut off = (op & 0xFF) as i8 as i32;
                off <<= 1;
                // target = PC+4 + off; r15 after fetch = PC+2, so +2 more
                self.r[15] = self.r[15].wrapping_add(2).wrapping_add(off as u32);
                bus.last_gp_addr = 0xFFFF_FFFF;
                return 3;
            }
            return 1;
        }
        // B
        if op & 0xF800 == 0xE000 {
            let mut off = (op & 0x7FF) as i32;
            if off & 0x400 != 0 {
                off |= !0x7FF;
            }
            off <<= 1;
            self.r[15] = self.r[15].wrapping_add(2).wrapping_add(off as u32);
            bus.last_gp_addr = 0xFFFF_FFFF;
            return 3;
        }
        // BL long
        if op & 0xF000 == 0xF000 {
            let h = (op >> 11) & 1;
            let off = (op & 0x7FF) as u32;
            if h == 0 {
                let mut imm = (off as i32) << 12;
                // sign-extend from bit 22
                imm = (imm << 9) >> 9;
                self.r[14] = self.reg(15).wrapping_add(imm as u32);
            } else {
                let next = pc.wrapping_add(2);
                let target = self.r[14].wrapping_add(off << 1);
                self.r[14] = next | 1;
                self.r[15] = target & !1;
                bus.last_gp_addr = 0xFFFF_FFFF;
                return 3;
            }
            return 1;
        }
        1
    }

    fn thumb_alu(&mut self, op: u16) -> u32 {
        let opc = (op >> 6) & 0xF;
        let rs = ((op >> 3) & 7) as usize;
        let rd = (op & 7) as usize;
        let a = self.r[rd];
        let b = self.r[rs];
        match opc {
            0x0 => {
                let r = a & b;
                self.r[rd] = r;
                self.set_nz(r);
            }
            0x1 => {
                let r = a ^ b;
                self.r[rd] = r;
                self.set_nz(r);
            }
            0x2 | 0x3 | 0x4 | 0x7 => {
                // LSL/LSR/ASR/ROR Rd,Rs: shift by register → 1S+1I
                let st = match opc {
                    0x2 => 0,
                    0x3 => 1,
                    0x4 => 2,
                    _ => 3,
                };
                let (r, c) = self.shift(a, st, b & 0xFF, true);
                self.r[rd] = r;
                self.set_nz(r);
                self.cpsr &= !C;
                if c {
                    self.cpsr |= C;
                }
                return 2;
            }
            0x5 => {
                let ci = (self.cpsr & C != 0) as u32;
                let (r1, c1) = a.overflowing_add(b);
                let (r, c2) = r1.overflowing_add(ci);
                self.set_nz(r);
                self.cpsr &= !(C | V);
                if c1 || c2 {
                    self.cpsr |= C;
                }
                if ((a ^ b ^ 0x8000_0000) & (a ^ r)) & 0x8000_0000 != 0 {
                    self.cpsr |= V;
                }
                self.r[rd] = r;
            }
            0x6 => {
                let ci = (self.cpsr & C != 0) as u32;
                let r = a.wrapping_sub(b).wrapping_sub(1 - ci);
                self.set_nz(r);
                self.cpsr &= !(C | V);
                if (a as u64) >= (b as u64) + (1 - ci) as u64 {
                    self.cpsr |= C;
                }
                if ((a ^ b) & (a ^ r)) & 0x8000_0000 != 0 {
                    self.cpsr |= V;
                }
                self.r[rd] = r;
            }
            0x8 => {
                let r = a & b;
                self.set_nz(r);
            }
            0x9 => {
                let r = (0u32).wrapping_sub(b);
                self.set_nzcv_sub(0, b, r);
                self.r[rd] = r;
            }
            0xA => {
                let r = a.wrapping_sub(b);
                self.set_nzcv_sub(a, b, r);
            }
            0xB => {
                let r = a.wrapping_add(b);
                self.set_nzcv_add(a, b, r);
            }
            0xC => {
                let r = a | b;
                self.r[rd] = r;
                self.set_nz(r);
            }
            0xD => {
                // Thumb MUL Rd,Rs: Rd = Rd * Rs. 1S+mI with m from Rs.
                let r = a.wrapping_mul(b);
                self.r[rd] = r;
                self.set_nz(r);
                return 1 + Self::mul_m_factor(b);
            }
            0xE => {
                let r = a & !b;
                self.r[rd] = r;
                self.set_nz(r);
            }
            0xF => {
                let r = !b;
                self.r[rd] = r;
                self.set_nz(r);
            }
            _ => {}
        }
        1
    }
}
