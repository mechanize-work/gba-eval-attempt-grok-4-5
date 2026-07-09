//! GBA PPU — backgrounds (modes 0–5), sprites, windows, blending.

pub const WIDTH: usize = 240;
pub const HEIGHT: usize = 160;

#[derive(Clone, Copy)]
struct Pix {
    color: u16,
    prio: u8,
    layer: u8, // 0-3 bg, 4 obj, 5 bd
    semi: bool, // OBJ semi-transparent
}

impl Pix {
    fn bd(color: u16) -> Self {
        Self {
            color,
            prio: 4,
            layer: 5,
            semi: false,
        }
    }
    fn none() -> Self {
        Self {
            color: 0,
            prio: 0xFF,
            layer: 0xFF,
            semi: false,
        }
    }
}

/// Per-dot: top and bottom (second) targets for blending.
#[derive(Clone, Copy)]
struct Dot {
    top: Pix,
    bot: Pix,
    bd: u16,
    obj_win: bool,
}

impl Dot {
    fn new(bd: u16) -> Self {
        Self {
            top: Pix::bd(bd),
            bot: Pix::none(),
            bd,
            obj_win: false,
        }
    }

    fn put(&mut self, p: Pix) {
        if p.layer == 0xFF {
            return;
        }
        let tops_bd = self.top.layer == 5;

        // Priority: lower prio number wins. At equal prio, OBJ beats BG.
        // Equal-prio BG: lower BG index wins. Equal-prio OBJ: later put wins
        // (sprites are drawn high-OAM→low-OAM so lower OAM index ends on top).
        let beats_top = tops_bd
            || p.prio < self.top.prio
            || (p.prio == self.top.prio && p.layer == 4 && self.top.layer != 4)
            || (p.prio == self.top.prio && p.layer == 4 && self.top.layer == 4)
            || (p.prio == self.top.prio
                && p.layer < 4
                && self.top.layer < 4
                && p.layer < self.top.layer);

        if beats_top {
            // Push old top to bot unless replacing OBJ with OBJ (lower OAM
            // simply hides the previous sprite; BG underneath stays bot).
            if !tops_bd && !(p.layer == 4 && self.top.layer == 4) {
                self.bot = self.top;
            }
            self.top = p;
            return;
        }

        // Candidate for second target (behind top).
        let beats_bot = self.bot.layer == 0xFF
            || p.prio < self.bot.prio
            || (p.prio == self.bot.prio && p.layer == 4 && self.bot.layer != 4)
            || (p.prio == self.bot.prio && p.layer == 4 && self.bot.layer == 4)
            || (p.prio == self.bot.prio
                && p.layer < 4
                && self.bot.layer < 4
                && p.layer < self.bot.layer);

        if !beats_bot {
            return;
        }

        // Same non-OBJ layer as top is not a distinct second target.
        if p.layer == self.top.layer && p.layer != 4 {
            return;
        }
        self.bot = p;
    }
}

pub struct Ppu {
    pub dispcnt: u16,
    pub dispstat_w: u16,
    pub vcount: u16,
    pub bgcnt: [u16; 4],
    pub bghofs: [u16; 4],
    pub bgvofs: [u16; 4],
    pub bg_pa: [i16; 2],
    pub bg_pb: [i16; 2],
    pub bg_pc: [i16; 2],
    pub bg_pd: [i16; 2],
    pub bg_x: [u32; 2],
    pub bg_y: [u32; 2],
    pub bg_x_latch: [i32; 2],
    pub bg_y_latch: [i32; 2],
    pub winh: [u16; 2],
    pub winv: [u16; 2],
    pub winin: u16,
    pub winout: u16,
    pub mosaic: u16,
    pub bldcnt: u16,
    pub bldalpha: u16,
    pub bldy: u16,

    pub framebuffer: Vec<u32>,

    in_hblank: bool,
    in_vblank: bool,
}

impl Ppu {
    pub fn new() -> Self {
        Self {
            dispcnt: 0x0080,
            dispstat_w: 0,
            vcount: 0,
            bgcnt: [0; 4],
            bghofs: [0; 4],
            bgvofs: [0; 4],
            bg_pa: [0x100, 0x100],
            bg_pb: [0; 2],
            bg_pc: [0; 2],
            bg_pd: [0x100, 0x100],
            bg_x: [0; 2],
            bg_y: [0; 2],
            bg_x_latch: [0; 2],
            bg_y_latch: [0; 2],
            winh: [0; 2],
            winv: [0; 2],
            winin: 0,
            winout: 0,
            mosaic: 0,
            bldcnt: 0,
            bldalpha: 0,
            bldy: 0,
            framebuffer: vec![0xFF000000; WIDTH * HEIGHT],
            in_hblank: false,
            in_vblank: false,
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }

    pub fn write_dispstat(&mut self, val: u16) {
        self.dispstat_w = val & 0xFFB8;
    }

    pub fn dispstat(&self) -> u16 {
        let mut s = self.dispstat_w & 0xFFB8;
        if self.in_vblank {
            s |= 1;
        }
        if self.in_hblank {
            s |= 2;
        }
        let lyc = self.dispstat_w >> 8;
        if self.vcount == lyc {
            s |= 4;
        }
        s
    }

    pub fn hblank(&self) -> bool {
        self.in_hblank
    }

    pub fn set_hblank(&mut self, v: bool) {
        self.in_hblank = v;
    }
    pub fn set_vblank(&mut self, v: bool) {
        self.in_vblank = v;
    }

    pub fn latch_affine_at_vblank_end(&mut self) {
        for i in 0..2 {
            self.bg_x_latch[i] = sign_ext_28(self.bg_x[i]);
            self.bg_y_latch[i] = sign_ext_28(self.bg_y[i]);
        }
    }

    pub fn render_scanline(&mut self, line: u16, vram: &[u8], palette: &[u8], oam: &[u8]) {
        if line >= HEIGHT as u16 {
            return;
        }
        let base = line as usize * WIDTH;
        if self.dispcnt & 0x80 != 0 {
            for x in 0..WIDTH {
                self.framebuffer[base + x] = 0xFFFFFFFF;
            }
            return;
        }

        let bd = read_pal(palette, 0);
        let mut dots = [Dot::new(bd); WIDTH];
        let mode = self.dispcnt & 7;

        match mode {
            0 => {
                for bg in (0..4).rev() {
                    if self.dispcnt & (1 << (8 + bg)) != 0 {
                        self.render_bg_text(bg, line, vram, palette, &mut dots);
                    }
                }
            }
            1 => {
                if self.dispcnt & (1 << 10) != 0 {
                    self.render_bg_affine(2, line, vram, palette, &mut dots);
                }
                for bg in (0..2).rev() {
                    if self.dispcnt & (1 << (8 + bg)) != 0 {
                        self.render_bg_text(bg, line, vram, palette, &mut dots);
                    }
                }
            }
            2 => {
                for bg in [3usize, 2] {
                    if self.dispcnt & (1 << (8 + bg)) != 0 {
                        self.render_bg_affine(bg, line, vram, palette, &mut dots);
                    }
                }
            }
            3 => self.render_mode3(line, vram, &mut dots),
            4 => self.render_mode4(line, vram, palette, &mut dots),
            5 => self.render_mode5(line, vram, &mut dots),
            _ => {}
        }

        if self.dispcnt & (1 << 12) != 0 {
            self.render_sprites(line, vram, palette, oam, &mut dots);
        }

        // DISPCNT bit 4 is frame-select in modes 4/5; green-swap only otherwise.
        let green_swap = mode < 4 && self.dispcnt & 0x10 != 0;
        for x in 0..WIDTH {
            let mask = self.window_mask(x as u16, line, &dots);
            let col = self.compose(&dots[x], mask);
            self.framebuffer[base + x] = bgr555_to_abgr(col);
            if green_swap && (x & 1) == 1 {
                let a = self.framebuffer[base + x - 1];
                let b = self.framebuffer[base + x];
                let ga = (a >> 8) & 0xFF;
                let gb = (b >> 8) & 0xFF;
                self.framebuffer[base + x - 1] = (a & !0xFF00) | (gb << 8);
                self.framebuffer[base + x] = (b & !0xFF00) | (ga << 8);
            }
        }

        if mode == 1 || mode == 2 || mode >= 3 {
            for i in 0..2 {
                self.bg_x_latch[i] = self.bg_x_latch[i].wrapping_add(self.bg_pb[i] as i32);
                self.bg_y_latch[i] = self.bg_y_latch[i].wrapping_add(self.bg_pd[i] as i32);
            }
        }
    }

    fn window_mask(&self, x: u16, y: u16, dots: &[Dot; WIDTH]) -> u8 {
        let win0 = self.dispcnt & (1 << 13) != 0;
        let win1 = self.dispcnt & (1 << 14) != 0;
        let winobj = self.dispcnt & (1 << 15) != 0;
        if !win0 && !win1 && !winobj {
            return 0xFF;
        }
        if win0 && in_win(x, y, self.winh[0], self.winv[0]) {
            return (self.winin & 0xFF) as u8;
        }
        if win1 && in_win(x, y, self.winh[1], self.winv[1]) {
            return ((self.winin >> 8) & 0xFF) as u8;
        }
        if winobj && dots[x as usize].obj_win {
            return ((self.winout >> 8) & 0xFF) as u8;
        }
        (self.winout & 0xFF) as u8
    }

    fn layer_bit(layer: u8) -> u8 {
        match layer {
            0 => 1,
            1 => 2,
            2 => 4,
            3 => 8,
            4 => 16,
            5 => 32,
            _ => 0,
        }
    }

    fn is_1st_target(&self, layer: u8) -> bool {
        let bit = Self::layer_bit(layer) as u16;
        self.bldcnt & bit != 0
    }

    fn is_2nd_target(&self, layer: u8) -> bool {
        let bit = (Self::layer_bit(layer) as u16) << 8;
        self.bldcnt & bit != 0
    }

    fn compose(&self, dot: &Dot, win_mask: u8) -> u16 {
        let bd_color = dot.bd;
        let mut top = dot.top;
        // Bot may share layer id with top only for OBJ-over-OBJ blending.
        let bot_ok = dot.bot.layer != 0xFF
            && (dot.bot.layer != top.layer || (top.layer == 4 && dot.bot.layer == 4));
        let mut bot = if bot_ok {
            dot.bot
        } else if top.layer != 5 {
            Pix::bd(bd_color)
        } else {
            Pix::none()
        };
        if bot.layer == 0xFF && top.layer != 5 {
            bot = Pix::bd(bd_color);
        }

        let mut fx_en = true;
        if win_mask != 0xFF {
            let top_ok = top.layer == 5 || (win_mask & Self::layer_bit(top.layer)) != 0;
            if !top_ok {
                if bot.layer != 0xFF
                    && bot.layer != 5
                    && (win_mask & Self::layer_bit(bot.layer)) != 0
                {
                    top = bot;
                    bot = Pix::bd(bd_color);
                } else {
                    return bd_color;
                }
            }
            let bot_ok = bot.layer == 5
                || (bot.layer != 0xFF && (win_mask & Self::layer_bit(bot.layer)) != 0);
            if !bot_ok {
                bot = Pix::bd(bd_color);
            }
            fx_en = win_mask & 0x20 != 0;
        }

        if !fx_en {
            return top.color;
        }

        let effect = (self.bldcnt >> 6) & 3;
        let force_alpha = top.semi && top.layer == 4;

        if force_alpha || (effect == 1 && self.is_1st_target(top.layer)) {
            if bot.layer != 0xFF && self.is_2nd_target(bot.layer) {
                let eva = (self.bldalpha & 0x1F).min(16) as u32;
                let evb = ((self.bldalpha >> 8) & 0x1F).min(16) as u32;
                return alpha_blend(top.color, bot.color, eva, evb);
            }
            if force_alpha {
                return top.color;
            }
        }

        if effect == 2 && self.is_1st_target(top.layer) {
            let evy = (self.bldy & 0x1F).min(16) as u32;
            return brighten(top.color, evy);
        }
        if effect == 3 && self.is_1st_target(top.layer) {
            let evy = (self.bldy & 0x1F).min(16) as u32;
            return darken(top.color, evy);
        }
        top.color
    }

    fn render_bg_text(
        &self,
        bg: usize,
        line: u16,
        vram: &[u8],
        palette: &[u8],
        dots: &mut [Dot; WIDTH],
    ) {
        let cnt = self.bgcnt[bg];
        let prio = (cnt & 3) as u8;
        let char_base = ((cnt >> 2) & 3) as u32 * 0x4000;
        let mosaic_on = (cnt & 0x40) != 0;
        let colors256 = (cnt & 0x80) != 0;
        let screen_base = ((cnt >> 8) & 0x1F) as u32 * 0x800;
        let size = (cnt >> 14) & 3;
        let (map_w, map_h) = match size {
            0 => (32u32, 32u32),
            1 => (64, 32),
            2 => (32, 64),
            _ => (64, 64),
        };
        let mos_h = if mosaic_on {
            ((self.mosaic & 0xF) + 1) as u16
        } else {
            1
        };
        let mos_v = if mosaic_on {
            (((self.mosaic >> 4) & 0xF) + 1) as u16
        } else {
            1
        };
        let y = if mos_v > 1 {
            line / mos_v * mos_v
        } else {
            line
        };
        let scroll_y = (y as u32).wrapping_add(self.bgvofs[bg] as u32);
        let map_y = scroll_y % (map_h * 8);

        for x in 0..WIDTH as u16 {
            let xx = if mos_h > 1 { x / mos_h * mos_h } else { x };
            let scroll_x = (xx as u32).wrapping_add(self.bghofs[bg] as u32);
            let map_x = scroll_x % (map_w * 8);
            let tile_x = map_x / 8;
            let tile_y = map_y / 8;
            let fine_x = map_x % 8;
            let fine_y = map_y % 8;

            let (sx, sy, local_tx, local_ty) = if map_w == 32 && map_h == 32 {
                (0u32, 0u32, tile_x, tile_y)
            } else if map_w == 64 && map_h == 32 {
                (tile_x / 32, 0, tile_x % 32, tile_y)
            } else if map_w == 32 && map_h == 64 {
                (0, tile_y / 32, tile_x, tile_y % 32)
            } else {
                (tile_x / 32, tile_y / 32, tile_x % 32, tile_y % 32)
            };
            let screen_block = sy * (map_w / 32) + sx;
            let entry_off =
                screen_base + screen_block * 0x800 + (local_ty * 32 + local_tx) * 2;
            let entry = read16(vram, entry_off as usize);
            let tile_id = (entry & 0x3FF) as u32;
            let flip_h = entry & 0x400 != 0;
            let flip_v = entry & 0x800 != 0;
            let pal_bank = ((entry >> 12) & 0xF) as u32;

            let fx = if flip_h { 7 - fine_x } else { fine_x };
            let fy = if flip_v { 7 - fine_y } else { fine_y };

            let color_idx = if colors256 {
                let toff = char_base + tile_id * 64 + fy * 8 + fx;
                *vram.get(toff as usize).unwrap_or(&0)
            } else {
                let toff = char_base + tile_id * 32 + fy * 4 + (fx / 2);
                let b = *vram.get(toff as usize).unwrap_or(&0);
                if fx & 1 != 0 {
                    b >> 4
                } else {
                    b & 0xF
                }
            };
            if color_idx == 0 {
                continue;
            }
            let col = if colors256 {
                read_pal(palette, color_idx as usize)
            } else {
                read_pal(palette, (pal_bank * 16 + color_idx as u32) as usize)
            };
            dots[x as usize].put(Pix {
                color: col,
                prio,
                layer: bg as u8,
                semi: false,
            });
        }
    }

    fn render_bg_affine(
        &self,
        bg: usize,
        line: u16,
        vram: &[u8],
        palette: &[u8],
        dots: &mut [Dot; WIDTH],
    ) {
        let idx = bg - 2;
        let cnt = self.bgcnt[bg];
        let prio = (cnt & 3) as u8;
        let char_base = ((cnt >> 2) & 3) as u32 * 0x4000;
        let screen_base = ((cnt >> 8) & 0x1F) as u32 * 0x800;
        let wrap = (cnt & 0x2000) != 0;
        let size = (cnt >> 14) & 3;
        let map_size = 128u32 << size;
        let map_tiles = map_size / 8;
        let mosaic_on = (cnt & 0x40) != 0;
        let mos_h = if mosaic_on {
            ((self.mosaic & 0xF) + 1) as usize
        } else {
            1
        };
        let mos_v = if mosaic_on {
            (((self.mosaic >> 4) & 0xF) + 1) as u16
        } else {
            1
        };
        // Vertical mosaic: re-use the texture row of the block's top scanline by
        // rolling the latched ref point back by (line % mos_v) * PB/PD steps.
        let (mut rx, mut ry) = if mos_v > 1 {
            let back = (line % mos_v) as i32;
            let pb = self.bg_pb[idx] as i32;
            let pd = self.bg_pd[idx] as i32;
            (
                self.bg_x_latch[idx].wrapping_sub(pb.wrapping_mul(back)),
                self.bg_y_latch[idx].wrapping_sub(pd.wrapping_mul(back)),
            )
        } else {
            (self.bg_x_latch[idx], self.bg_y_latch[idx])
        };
        let pa = self.bg_pa[idx] as i32;
        let pc = self.bg_pc[idx] as i32;

        let mut held = Pix::none();
        for x in 0..WIDTH {
            // Horizontal mosaic: sample only at block starts; copy held pixel.
            if mos_h > 1 && (x % mos_h) != 0 {
                if held.layer != 0xFF {
                    dots[x].put(held);
                }
                rx = rx.wrapping_add(pa);
                ry = ry.wrapping_add(pc);
                continue;
            }
            let mut ix = rx >> 8;
            let mut iy = ry >> 8;
            rx = rx.wrapping_add(pa);
            ry = ry.wrapping_add(pc);

            if wrap {
                ix = ix.rem_euclid(map_size as i32);
                iy = iy.rem_euclid(map_size as i32);
            } else if ix < 0 || iy < 0 || ix >= map_size as i32 || iy >= map_size as i32 {
                held = Pix::none();
                continue;
            }
            let tx = (ix as u32) / 8;
            let ty = (iy as u32) / 8;
            let fx = (ix as u32) % 8;
            let fy = (iy as u32) % 8;
            let entry_off = screen_base + ty * map_tiles + tx;
            let tile_id = *vram.get(entry_off as usize).unwrap_or(&0) as u32;
            let toff = char_base + tile_id * 64 + fy * 8 + fx;
            let color_idx = *vram.get(toff as usize).unwrap_or(&0);
            if color_idx == 0 {
                held = Pix::none();
                continue;
            }
            let col = read_pal(palette, color_idx as usize);
            held = Pix {
                color: col,
                prio,
                layer: bg as u8,
                semi: false,
            };
            dots[x].put(held);
        }
    }

    /// Modes 3–5 are full-screen bitmaps drawn through BG2's affine unit.
    /// Out-of-bounds samples are transparent (backdrop shows through).
    fn render_mode3(&self, _line: u16, vram: &[u8], dots: &mut [Dot; WIDTH]) {
        let prio = (self.bgcnt[2] & 3) as u8;
        let mut rx = self.bg_x_latch[0];
        let mut ry = self.bg_y_latch[0];
        let pa = self.bg_pa[0] as i32;
        let pc = self.bg_pc[0] as i32;
        for x in 0..WIDTH {
            let ix = rx >> 8;
            let iy = ry >> 8;
            rx = rx.wrapping_add(pa);
            ry = ry.wrapping_add(pc);
            if ix < 0 || iy < 0 || ix >= WIDTH as i32 || iy >= HEIGHT as i32 {
                continue;
            }
            let off = (iy as usize * WIDTH + ix as usize) * 2;
            let col = read16(vram, off) & 0x7FFF;
            dots[x].put(Pix {
                color: col,
                prio,
                layer: 2,
                semi: false,
            });
        }
    }

    fn render_mode4(&self, _line: u16, vram: &[u8], palette: &[u8], dots: &mut [Dot; WIDTH]) {
        let frame = if self.dispcnt & 0x10 != 0 {
            0xA000usize
        } else {
            0
        };
        let prio = (self.bgcnt[2] & 3) as u8;
        let mut rx = self.bg_x_latch[0];
        let mut ry = self.bg_y_latch[0];
        let pa = self.bg_pa[0] as i32;
        let pc = self.bg_pc[0] as i32;
        for x in 0..WIDTH {
            let ix = rx >> 8;
            let iy = ry >> 8;
            rx = rx.wrapping_add(pa);
            ry = ry.wrapping_add(pc);
            if ix < 0 || iy < 0 || ix >= WIDTH as i32 || iy >= HEIGHT as i32 {
                continue;
            }
            let idx = vram
                .get(frame + iy as usize * WIDTH + ix as usize)
                .copied()
                .unwrap_or(0);
            if idx == 0 {
                continue;
            }
            dots[x].put(Pix {
                color: read_pal(palette, idx as usize),
                prio,
                layer: 2,
                semi: false,
            });
        }
    }

    fn render_mode5(&self, _line: u16, vram: &[u8], dots: &mut [Dot; WIDTH]) {
        let frame = if self.dispcnt & 0x10 != 0 {
            0xA000usize
        } else {
            0
        };
        let prio = (self.bgcnt[2] & 3) as u8;
        let mut rx = self.bg_x_latch[0];
        let mut ry = self.bg_y_latch[0];
        let pa = self.bg_pa[0] as i32;
        let pc = self.bg_pc[0] as i32;
        const MW: i32 = 160;
        const MH: i32 = 128;
        for x in 0..WIDTH {
            let ix = rx >> 8;
            let iy = ry >> 8;
            rx = rx.wrapping_add(pa);
            ry = ry.wrapping_add(pc);
            if ix < 0 || iy < 0 || ix >= MW || iy >= MH {
                continue;
            }
            let off = frame + (iy as usize * 160 + ix as usize) * 2;
            let col = read16(vram, off) & 0x7FFF;
            dots[x].put(Pix {
                color: col,
                prio,
                layer: 2,
                semi: false,
            });
        }
    }

    fn render_sprites(
        &self,
        line: u16,
        vram: &[u8],
        palette: &[u8],
        oam: &[u8],
        dots: &mut [Dot; WIDTH],
    ) {
        let one_d = self.dispcnt & (1 << 6) != 0;
        // Process low index last so it wins (draw high first)
        for spr in (0..128).rev() {
            let o = spr * 8;
            let attr0 = read16(oam, o);
            let attr1 = read16(oam, o + 2);
            let attr2 = read16(oam, o + 4);

            let shape = (attr0 >> 14) & 3;
            let size = (attr1 >> 14) & 3;
            if shape == 3 {
                continue;
            }
            let (sw, sh) = sprite_dims(shape, size);
            let affine = attr0 & 0x100 != 0;
            let bit9 = attr0 & 0x200 != 0;
            if !affine && bit9 {
                continue; // disabled
            }
            let double = affine && bit9;
            let mode = ((attr0 >> 10) & 3) as u8;
            if mode == 3 {
                continue;
            }
            let colors256 = attr0 & 0x2000 != 0;
            let obj_mosaic = attr0 & 0x1000 != 0;
            let mut y0 = (attr0 & 0xFF) as i32;
            if y0 >= 160 {
                y0 -= 256;
            }
            let mut x0 = (attr1 & 0x1FF) as i32;
            if x0 >= 240 {
                x0 -= 512;
            }
            let prio = ((attr2 >> 10) & 3) as u8;
            let pal_bank = ((attr2 >> 12) & 0xF) as u32;
            let tile_base = (attr2 & 0x3FF) as u32;

            let aw = if double { sw * 2 } else { sw };
            let ah = if double { sh * 2 } else { sh };
            if (line as i32) < y0 || (line as i32) >= y0 + ah {
                continue;
            }
            let mos_v = if obj_mosaic {
                (((self.mosaic >> 12) & 0xF) + 1) as i32
            } else {
                1
            };
            let mos_h = if obj_mosaic {
                (((self.mosaic >> 8) & 0xF) + 1) as i32
            } else {
                1
            };
            let mut row = (line as i32) - y0;
            if mos_v > 1 {
                row = row / mos_v * mos_v;
            }

            let (pa, pb, pc, pd) = if affine {
                let pidx = ((attr1 >> 9) & 0x1F) as usize;
                let base = pidx * 0x20 + 6;
                (
                    read16(oam, base) as i16 as i32,
                    read16(oam, base + 8) as i16 as i32,
                    read16(oam, base + 16) as i16 as i32,
                    read16(oam, base + 24) as i16 as i32,
                )
            } else {
                (0x100, 0, 0, 0x100)
            };
            let flip_h = !affine && attr1 & 0x1000 != 0;
            let flip_v = !affine && attr1 & 0x2000 != 0;

            for xi in 0..aw {
                let sx = x0 + xi;
                if sx < 0 || sx >= WIDTH as i32 {
                    continue;
                }
                let xi_m = if mos_h > 1 { xi / mos_h * mos_h } else { xi };
                let (tx, ty) = if affine {
                    let half_w = aw / 2;
                    let half_h = ah / 2;
                    let dx = xi_m - half_w;
                    let dy = row - half_h;
                    let fx = (pa * dx + pb * dy) >> 8;
                    let fy = (pc * dx + pd * dy) >> 8;
                    let ttx = fx + sw / 2;
                    let tty = fy + sh / 2;
                    if ttx < 0 || tty < 0 || ttx >= sw || tty >= sh {
                        continue;
                    }
                    (ttx, tty)
                } else {
                    let mut ttx = xi_m;
                    let mut tty = row;
                    if flip_h {
                        ttx = sw - 1 - ttx;
                    }
                    if flip_v {
                        tty = sh - 1 - tty;
                    }
                    (ttx, tty)
                };

                let tile_x = (tx / 8) as u32;
                let tile_y = (ty / 8) as u32;
                let fine_x = (tx % 8) as u32;
                let fine_y = (ty % 8) as u32;

                let tile_num = if one_d {
                    let tiles_per_row = (sw as u32) / 8;
                    let mul = if colors256 { 2 } else { 1 };
                    tile_base + (tile_y * tiles_per_row + tile_x) * mul
                } else {
                    let mul = if colors256 { 2 } else { 1 };
                    tile_base + tile_y * 32 + tile_x * mul
                };

                let char_base = 0x10000u32;
                let color_idx = if colors256 {
                    let toff = char_base + (tile_num & !1) * 32 + fine_y * 8 + fine_x;
                    *vram.get(toff as usize).unwrap_or(&0)
                } else {
                    let toff = char_base + tile_num * 32 + fine_y * 4 + fine_x / 2;
                    let b = *vram.get(toff as usize).unwrap_or(&0);
                    if fine_x & 1 != 0 {
                        b >> 4
                    } else {
                        b & 0xF
                    }
                };
                if color_idx == 0 {
                    continue;
                }

                if mode == 2 {
                    // OBJ window
                    dots[sx as usize].obj_win = true;
                    continue;
                }

                let col = if colors256 {
                    read_pal(palette, 256 + color_idx as usize)
                } else {
                    read_pal(
                        palette,
                        256 + (pal_bank * 16 + color_idx as u32) as usize,
                    )
                };
                dots[sx as usize].put(Pix {
                    color: col,
                    prio,
                    layer: 4,
                    semi: mode == 1,
                });
            }
        }
    }
}

fn sprite_dims(shape: u16, size: u16) -> (i32, i32) {
    match (shape, size) {
        (0, 0) => (8, 8),
        (0, 1) => (16, 16),
        (0, 2) => (32, 32),
        (0, 3) => (64, 64),
        (1, 0) => (16, 8),
        (1, 1) => (32, 8),
        (1, 2) => (32, 16),
        (1, 3) => (64, 32),
        (2, 0) => (8, 16),
        (2, 1) => (8, 32),
        (2, 2) => (16, 32),
        (2, 3) => (32, 64),
        _ => (8, 8),
    }
}

fn in_win(x: u16, y: u16, h: u16, v: u16) -> bool {
    let l = h >> 8;
    let r = h & 0xFF;
    let t = v >> 8;
    let b = v & 0xFF;
    let in_h = if l <= r {
        x >= l && x < r
    } else {
        x >= l || x < r
    };
    let in_v = if t <= b {
        y >= t && y < b
    } else {
        y >= t || y < b
    };
    in_h && in_v
}

fn read16(mem: &[u8], off: usize) -> u16 {
    if off + 1 < mem.len() {
        mem[off] as u16 | ((mem[off + 1] as u16) << 8)
    } else {
        0
    }
}

fn read_pal(palette: &[u8], idx: usize) -> u16 {
    read16(palette, idx * 2) & 0x7FFF
}

fn bgr555_to_abgr(c: u16) -> u32 {
    let r5 = (c & 0x1F) as u32;
    let g5 = ((c >> 5) & 0x1F) as u32;
    let b5 = ((c >> 10) & 0x1F) as u32;
    let r = (r5 << 3) | (r5 >> 2);
    let g = (g5 << 3) | (g5 >> 2);
    let b = (b5 << 3) | (b5 >> 2);
    0xFF00_0000 | (b << 16) | (g << 8) | r
}

fn sign_ext_28(v: u32) -> i32 {
    let v = v & 0x0FFF_FFFF;
    if v & 0x0800_0000 != 0 {
        (v | 0xF000_0000) as i32
    } else {
        v as i32
    }
}

fn channel_blend(a: u32, b: u32, eva: u32, evb: u32) -> u32 {
    ((a * eva + b * evb) / 16).min(31)
}

fn alpha_blend(ca: u16, cb: u16, eva: u32, evb: u32) -> u16 {
    let ra = (ca & 0x1F) as u32;
    let ga = ((ca >> 5) & 0x1F) as u32;
    let ba = ((ca >> 10) & 0x1F) as u32;
    let rb = (cb & 0x1F) as u32;
    let gb = ((cb >> 5) & 0x1F) as u32;
    let bb = ((cb >> 10) & 0x1F) as u32;
    let r = channel_blend(ra, rb, eva, evb);
    let g = channel_blend(ga, gb, eva, evb);
    let b = channel_blend(ba, bb, eva, evb);
    (r | (g << 5) | (b << 10)) as u16
}

fn brighten(c: u16, evy: u32) -> u16 {
    let r = (c & 0x1F) as u32;
    let g = ((c >> 5) & 0x1F) as u32;
    let b = ((c >> 10) & 0x1F) as u32;
    let r = r + ((31 - r) * evy) / 16;
    let g = g + ((31 - g) * evy) / 16;
    let b = b + ((31 - b) * evy) / 16;
    ((r.min(31)) | (g.min(31) << 5) | (b.min(31) << 10)) as u16
}

fn darken(c: u16, evy: u32) -> u16 {
    let r = (c & 0x1F) as u32;
    let g = ((c >> 5) & 0x1F) as u32;
    let b = ((c >> 10) & 0x1F) as u32;
    let r = r - (r * evy) / 16;
    let g = g - (g * evy) / 16;
    let b = b - (b * evy) / 16;
    (r | (g << 5) | (b << 10)) as u16
}
