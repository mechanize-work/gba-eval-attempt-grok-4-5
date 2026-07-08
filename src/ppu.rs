//! GBA PPU — backgrounds (modes 0–5), sprites, windows, blending.

pub const WIDTH: usize = 240;
pub const HEIGHT: usize = 160;

#[derive(Clone, Copy)]
struct Pixel {
    color: u16, // 15-bit BGR
    prio: u8,
    layer: u8, // 0-3 bg, 4 obj, 5 bd
    is_obj: bool,
    obj_mode: u8, // 0 normal, 1 semi-trans, 2 win, 3 forbidden
}

impl Pixel {
    fn backdrop() -> Self {
        Self {
            color: 0,
            prio: 4,
            layer: 5,
            is_obj: false,
            obj_mode: 0,
        }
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

    pub framebuffer: Vec<u32>, // 240*160 AABBGGRR

    // scanline state
    in_hblank: bool,
    in_vblank: bool,
}

impl Ppu {
    pub fn new() -> Self {
        Self {
            dispcnt: 0x0080, // forced blank at boot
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
        self.dispstat_w = val & 0xFFB8; // writable bits
    }

    pub fn dispstat(&self) -> u16 {
        let mut s = self.dispstat_w & 0xFFB8;
        if self.in_vblank {
            s |= 1;
        }
        if self.in_hblank {
            s |= 2;
        }
        let lyc = (self.dispstat_w >> 8) as u16;
        if self.vcount == lyc {
            s |= 4;
        }
        s
    }

    pub fn set_hblank(&mut self, v: bool) {
        self.in_hblank = v;
    }
    pub fn set_vblank(&mut self, v: bool) {
        self.in_vblank = v;
    }

    pub fn render_scanline(&mut self, line: u16, vram: &[u8], palette: &[u8], oam: &[u8]) {
        if line >= HEIGHT as u16 {
            return;
        }
        if self.dispcnt & 0x80 != 0 {
            // Forced blank → white
            let base = line as usize * WIDTH;
            for x in 0..WIDTH {
                self.framebuffer[base + x] = 0xFFFFFFFF;
            }
            return;
        }

        let mode = self.dispcnt & 7;
        let mut line_px = [Pixel::backdrop(); WIDTH];
        // backdrop color
        let bd = read_pal(palette, 0);
        for p in line_px.iter_mut() {
            p.color = bd;
            p.layer = 5;
            p.prio = 4;
        }

        match mode {
            0 => {
                for bg in (0..4).rev() {
                    if self.dispcnt & (1 << (8 + bg)) != 0 {
                        self.render_bg_text(bg, line, vram, palette, &mut line_px);
                    }
                }
            }
            1 => {
                if self.dispcnt & (1 << 10) != 0 {
                    self.render_bg_affine(2, line, vram, palette, &mut line_px);
                }
                for bg in (0..2).rev() {
                    if self.dispcnt & (1 << (8 + bg)) != 0 {
                        self.render_bg_text(bg, line, vram, palette, &mut line_px);
                    }
                }
            }
            2 => {
                for bg in [3usize, 2] {
                    if self.dispcnt & (1 << (8 + bg)) != 0 {
                        self.render_bg_affine(bg, line, vram, palette, &mut line_px);
                    }
                }
            }
            3 => self.render_mode3(line, vram, &mut line_px),
            4 => self.render_mode4(line, vram, palette, &mut line_px),
            5 => self.render_mode5(line, vram, &mut line_px),
            _ => {}
        }

        if self.dispcnt & (1 << 12) != 0 {
            self.render_sprites(line, vram, palette, oam, &mut line_px);
        }

        // Windows + blend + output
        let base = line as usize * WIDTH;
        for x in 0..WIDTH {
            let win_mask = self.window_mask(x as u16, line, &line_px);
            let col = self.compose_pixel(x, &line_px, win_mask, palette);
            self.framebuffer[base + x] = bgr555_to_abgr(col);
        }

        // Advance affine reference for next line
        if mode == 1 || mode == 2 || mode >= 3 {
            for i in 0..2 {
                self.bg_x_latch[i] = self.bg_x_latch[i].wrapping_add(self.bg_pb[i] as i32);
                self.bg_y_latch[i] = self.bg_y_latch[i].wrapping_add(self.bg_pd[i] as i32);
            }
        }
    }

    pub fn latch_affine_at_vblank_end(&mut self) {
        // reload latches from registers at start of frame (line 0)
        for i in 0..2 {
            self.bg_x_latch[i] = sign_ext_28(self.bg_x[i]);
            self.bg_y_latch[i] = sign_ext_28(self.bg_y[i]);
        }
    }

    fn window_mask(&self, x: u16, y: u16, line: &[Pixel; WIDTH]) -> u8 {
        let win0 = self.dispcnt & (1 << 13) != 0;
        let win1 = self.dispcnt & (1 << 14) != 0;
        let winobj = self.dispcnt & (1 << 15) != 0;
        if !win0 && !win1 && !winobj {
            return 0xFF; // all layers enabled
        }
        if win0 && in_win(x, y, self.winh[0], self.winv[0]) {
            return (self.winin & 0xFF) as u8;
        }
        if win1 && in_win(x, y, self.winh[1], self.winv[1]) {
            return ((self.winin >> 8) & 0xFF) as u8;
        }
        if winobj && line[x as usize].is_obj && line[x as usize].obj_mode == 2 {
            return ((self.winout >> 8) & 0xFF) as u8;
        }
        (self.winout & 0xFF) as u8
    }

    fn compose_pixel(
        &self,
        x: usize,
        line: &[Pixel; WIDTH],
        win_mask: u8,
        _palette: &[u8],
    ) -> u16 {
        // Collect top two layers that pass window
        let mut top = Pixel::backdrop();
        top.color = line[x].color; // will rebuild
        // Re-evaluate from scratch with window
        // We stored only the final winner in line_px — for proper blend we need
        // first and second targets. Re-scan is hard without layer buffers.
        // Simpler approach: store layered result during render into two buffers.
        // For now, apply brightness/blend using bldcnt on the single top pixel
        // when effects apply.

        let p = line[x];
        let layer_bit = match p.layer {
            0 => 1u8,
            1 => 2,
            2 => 4,
            3 => 8,
            4 => 16,
            _ => 32, // backdrop
        };
        if win_mask != 0xFF && (win_mask & layer_bit) == 0 && p.layer != 5 {
            // layer disabled by window — show backdrop (approx)
            let bd = line.iter().find(|q| q.layer == 5).map(|q| q.color).unwrap_or(0);
            // actually backdrop always under; use p if it's bd
            return if p.layer == 5 {
                p.color
            } else {
                // Without full layer buffers, fall back to pixel color
                p.color
            };
        }

        let effect = (self.bldcnt >> 6) & 3;
        let is_1st = match p.layer {
            0 => self.bldcnt & 1 != 0,
            1 => self.bldcnt & 2 != 0,
            2 => self.bldcnt & 4 != 0,
            3 => self.bldcnt & 8 != 0,
            4 => self.bldcnt & 16 != 0,
            5 => self.bldcnt & 32 != 0,
            _ => false,
        };
        // OBJ semi-transparent forces alpha blend
        if p.is_obj && p.obj_mode == 1 {
            return p.color; // without 2nd target, skip
        }
        if !is_1st || effect == 0 {
            return p.color;
        }
        match effect {
            2 => {
                // brightness increase
                let evy = (self.bldy & 0x1F).min(16) as u32;
                brighten(p.color, evy)
            }
            3 => {
                let evy = (self.bldy & 0x1F).min(16) as u32;
                darken(p.color, evy)
            }
            _ => p.color, // alpha needs 2nd target
        }
    }

    fn render_bg_text(
        &self,
        bg: usize,
        line: u16,
        vram: &[u8],
        palette: &[u8],
        out: &mut [Pixel; WIDTH],
    ) {
        let cnt = self.bgcnt[bg];
        let prio = (cnt & 3) as u8;
        let char_base = ((cnt >> 2) & 3) as u32 * 0x4000;
        let mosaic = (cnt & 0x40) != 0;
        let colors256 = (cnt & 0x80) != 0;
        let screen_base = ((cnt >> 8) & 0x1F) as u32 * 0x800;
        let size = (cnt >> 14) & 3;
        let (map_w, map_h) = match size {
            0 => (32u32, 32u32),
            1 => (64, 32),
            2 => (32, 64),
            _ => (64, 64),
        };

        let mos_h = if mosaic {
            ((self.mosaic & 0xF) + 1) as u16
        } else {
            1
        };
        let mos_v = if mosaic {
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
        let ty = scroll_y & 255; // within 256; for 512 maps use full
        let map_y = scroll_y % (map_h * 8);

        for x in 0..WIDTH as u16 {
            let xx = if mos_h > 1 { x / mos_h * mos_h } else { x };
            let scroll_x = (xx as u32).wrapping_add(self.bghofs[bg] as u32);
            let map_x = scroll_x % (map_w * 8);
            let tile_x = map_x / 8;
            let tile_y = map_y / 8;
            let fine_x = map_x % 8;
            let fine_y = map_y % 8;

            // which 32x32 screen block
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
                let n = if fx & 1 != 0 { b >> 4 } else { b & 0xF };
                n
            };

            if color_idx == 0 {
                continue; // transparent
            }
            let col = if colors256 {
                read_pal(palette, color_idx as usize)
            } else {
                read_pal(palette, (pal_bank * 16 + color_idx as u32) as usize)
            };

            let px = &mut out[x as usize];
            if prio <= px.prio {
                // lower prio number = higher priority; equal: lower bg index wins
                // already rendering high bg index first then low, so equal prio replace
                if prio < px.prio || (prio == px.prio && (bg as u8) < px.layer) {
                    *px = Pixel {
                        color: col,
                        prio,
                        layer: bg as u8,
                        is_obj: false,
                        obj_mode: 0,
                    };
                } else if prio < px.prio {
                    *px = Pixel {
                        color: col,
                        prio,
                        layer: bg as u8,
                        is_obj: false,
                        obj_mode: 0,
                    };
                }
            }
            // Always allow if current is backdrop
            if px.layer == 5 {
                *px = Pixel {
                    color: col,
                    prio,
                    layer: bg as u8,
                    is_obj: false,
                    obj_mode: 0,
                };
            } else if prio < px.prio {
                *px = Pixel {
                    color: col,
                    prio,
                    layer: bg as u8,
                    is_obj: false,
                    obj_mode: 0,
                };
            }
            let _ = ty; // silence
        }
    }

    fn render_bg_affine(
        &self,
        bg: usize,
        _line: u16,
        vram: &[u8],
        palette: &[u8],
        out: &mut [Pixel; WIDTH],
    ) {
        let idx = bg - 2; // 0 for BG2, 1 for BG3
        let cnt = self.bgcnt[bg];
        let prio = (cnt & 3) as u8;
        let char_base = ((cnt >> 2) & 3) as u32 * 0x4000;
        let screen_base = ((cnt >> 8) & 0x1F) as u32 * 0x800;
        let wrap = (cnt & 0x2000) != 0;
        let size = (cnt >> 14) & 3;
        let map_size = 128u32 << size; // pixels
        let map_tiles = map_size / 8;

        let mut rx = self.bg_x_latch[idx];
        let mut ry = self.bg_y_latch[idx];
        let pa = self.bg_pa[idx] as i32;
        let pc = self.bg_pc[idx] as i32;

        for x in 0..WIDTH {
            let mut ix = rx >> 8;
            let mut iy = ry >> 8;
            rx = rx.wrapping_add(pa);
            ry = ry.wrapping_add(pc);

            if wrap {
                ix = ix.rem_euclid(map_size as i32);
                iy = iy.rem_euclid(map_size as i32);
            } else if ix < 0 || iy < 0 || ix >= map_size as i32 || iy >= map_size as i32 {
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
                continue;
            }
            let col = read_pal(palette, color_idx as usize);
            let px = &mut out[x];
            if px.layer == 5 || prio < px.prio {
                *px = Pixel {
                    color: col,
                    prio,
                    layer: bg as u8,
                    is_obj: false,
                    obj_mode: 0,
                };
            }
        }
    }

    fn render_mode3(&self, line: u16, vram: &[u8], out: &mut [Pixel; WIDTH]) {
        let y = line as usize;
        for x in 0..WIDTH {
            let off = (y * WIDTH + x) * 2;
            let col = read16(vram, off);
            out[x] = Pixel {
                color: col & 0x7FFF,
                prio: 0,
                layer: 2,
                is_obj: false,
                obj_mode: 0,
            };
        }
    }

    fn render_mode4(&self, line: u16, vram: &[u8], palette: &[u8], out: &mut [Pixel; WIDTH]) {
        let frame = if self.dispcnt & 0x10 != 0 { 0xA000usize } else { 0 };
        let y = line as usize;
        for x in 0..WIDTH {
            let idx = vram.get(frame + y * WIDTH + x).copied().unwrap_or(0);
            if idx == 0 {
                continue;
            }
            out[x] = Pixel {
                color: read_pal(palette, idx as usize),
                prio: 0,
                layer: 2,
                is_obj: false,
                obj_mode: 0,
            };
        }
    }

    fn render_mode5(&self, line: u16, vram: &[u8], out: &mut [Pixel; WIDTH]) {
        if line >= 128 {
            return;
        }
        let frame = if self.dispcnt & 0x10 != 0 {
            0xA000usize
        } else {
            0
        };
        let y = line as usize;
        for x in 0..160 {
            let off = frame + (y * 160 + x) * 2;
            let col = read16(vram, off);
            out[x] = Pixel {
                color: col & 0x7FFF,
                prio: 0,
                layer: 2,
                is_obj: false,
                obj_mode: 0,
            };
        }
    }

    fn render_sprites(
        &self,
        line: u16,
        vram: &[u8],
        palette: &[u8],
        oam: &[u8],
        out: &mut [Pixel; WIDTH],
    ) {
        let one_d = self.dispcnt & (1 << 6) != 0;
        // OAM is 128 sprites, process high index first so low wins on equal prio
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
            let disabled = attr0 & 0x200 != 0;
            if !affine && disabled {
                continue;
            }
            let double = affine && disabled; // bit9 with affine = double size
            let mode = ((attr0 >> 10) & 3) as u8;
            if mode == 3 {
                continue;
            }
            let mosaic = attr0 & 0x1000 != 0;
            let colors256 = attr0 & 0x2000 != 0;
            let mut y = (attr0 & 0xFF) as i32;
            if y >= 160 {
                y -= 256;
            }
            let mut x = (attr1 & 0x1FF) as i32;
            if x >= 240 {
                x -= 512;
            }
            let prio = ((attr2 >> 10) & 3) as u8;
            let pal_bank = ((attr2 >> 12) & 0xF) as u32;
            let tile_base = (attr2 & 0x3FF) as u32;

            let aw = if double { sw * 2 } else { sw };
            let ah = if double { sh * 2 } else { sh };

            if (line as i32) < y || (line as i32) >= y + ah {
                continue;
            }
            let row = (line as i32) - y;

            // affine params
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
                let sx = x + xi;
                if sx < 0 || sx >= WIDTH as i32 {
                    continue;
                }
                let (tx, ty) = if affine {
                    let half_w = aw / 2;
                    let half_h = ah / 2;
                    let dx = xi - half_w;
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
                    let mut ttx = xi;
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
                    let stride = if colors256 {
                        (sw as u32) / 4
                    } else {
                        (sw as u32) / 8
                    };
                    // actually for 1D: width in tiles
                    let tiles_per_row = (sw as u32) / 8;
                    let mul = if colors256 { 2 } else { 1 };
                    tile_base + (tile_y * tiles_per_row + tile_x) * mul
                } else {
                    let mul = if colors256 { 2 } else { 1 };
                    tile_base + tile_y * 32 + tile_x * mul
                };

                // OBJ tiles start at 0x10000 in VRAM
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
                let col = if colors256 {
                    read_pal(palette, 256 + color_idx as usize)
                } else {
                    read_pal(
                        palette,
                        256 + (pal_bank * 16 + color_idx as u32) as usize,
                    )
                };

                let px = &mut out[sx as usize];
                // OBJ window mode: mark but don't draw
                if mode == 2 {
                    if px.layer == 5 || true {
                        // mark obj window for this pixel if nothing better
                        if !px.is_obj {
                            px.obj_mode = 2;
                            px.is_obj = true;
                        }
                    }
                    continue;
                }
                if px.layer == 5 || prio < px.prio || (prio == px.prio && !px.is_obj) {
                    // OBJ draws over BG of same priority
                    if !(px.is_obj && prio >= px.prio && px.layer != 5) || px.layer == 5 {
                        *px = Pixel {
                            color: col,
                            prio,
                            layer: 4,
                            is_obj: true,
                            obj_mode: mode,
                        };
                    } else if prio < px.prio {
                        *px = Pixel {
                            color: col,
                            prio,
                            layer: 4,
                            is_obj: true,
                            obj_mode: mode,
                        };
                    }
                }
                if !px.is_obj && prio <= px.prio {
                    *px = Pixel {
                        color: col,
                        prio,
                        layer: 4,
                        is_obj: true,
                        obj_mode: mode,
                    };
                }
                let _ = mosaic;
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
    // Mesen/oracle: expand 5→8 via bit replication: (c<<3)|(c>>2)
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
