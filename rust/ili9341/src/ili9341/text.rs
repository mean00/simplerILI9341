use super::FontFamily;
use super::Ili9341;
use simpler_gfx::{FontInfo, PFXglyph};
//--

impl<'a> Ili9341<'a> {
    pub fn set_font_size(&mut self, f: FontFamily) {
        self.current_font_index = f;
    }

    ///
    pub fn set_cursor(&mut self, x: usize, y: usize) {
        self.cursor_x = x;
        self.cursor_y = y;
    }
    ///
    ///
    pub fn check_font(&mut self) {
        for _i in 0..3 {
            let info: &mut FontInfo = &mut self.font_infos[_i];
            if info.font.shrinked != 0 {
                if info.font.hs_conf != 0x74 {
                    panic!("HSCONF");
                }
            }
            let mut m_w: usize = 0;
            let mut m_h: isize = 0;

            for i in info.font.glyphs {
                let x: usize = i.x_advance as usize;
                let y: isize = (-(i.y_offset as isize)) as isize;
                if x > m_w {
                    m_w = x;
                }
                if y > m_h {
                    m_h = y;
                }
            }
            info.max_height = (m_h as usize) + 1;
            info.max_width = m_w;
        }
    }
    ///
    ///
    ///
    pub fn string_length(&mut self, text: &str) -> usize {
        let mut width: usize = 0;
        let first = self.current_font().font.first as usize;
        let last = self.current_font().font.last as usize;
        for &b in text.as_bytes() {
            width += match b {
                b'\n' | b'\r' => 0,
                code => {
                    let code = code as usize;
                    if code < first || code > last {
                        0
                    } else {
                        self.current_font().font.glyphs[code - first].x_advance as usize
                    }
                }
            };
        }
        width
    }

    pub fn centered_button(
        &mut self,
        x: usize,
        y: usize,
        w: usize,
        h: usize,
        text: &str,
        font_color: u16,
        button_color: u16,
        bg_color: u16,
    ) {
        let radius = (h / 4).max(2);
        self.fill_round_rect(x, y, w, h, radius, bg_color, button_color);
        let max_text_w = w.saturating_sub(4);
        let mut fit_end = 0;
        let mut text_w = 0;
        for end in 1..=text.len() {
            if !text.is_char_boundary(end) {
                continue;
            }
            let slice = &text[..end];
            let cw = self.string_length(slice) + slice.len().saturating_sub(1);
            if cw <= max_text_w {
                fit_end = end;
                text_w = cw;
            } else {
                break;
            }
        }
        let clipped = &text[..fit_end];
        let left = w.saturating_sub(text_w) / 2;
        self.set_text_color(font_color, button_color);
        self.print(x + left, y + (h * 3) / 4, clipped);
    }
    ///
    ///
    ///
    fn my_square(&mut self, x: usize, y: usize, w: usize, h: usize, filler: u16) {
        let mut w: usize = w;
        let mut h: usize = h;

        if x >= self.width || y >= self.height || w == 0 || h == 0 {
            return;
        }
        if (w + x) >= self.width {
            w = self.width - x;
        }
        if (h + y) >= self.height {
            h = self.height - y;
        }

        self.access.set_address(x, y, w, h);
        self.access.data_begin();
        self.access.flood_words(w * h, filler);
        self.access.data_end();
        return;
    }
    ///
    ///
    ///
    pub fn write_char(&mut self, c: char) -> () {
        if c == '\n' {
            self.cursor_x = 0;
            self.cursor_y += self.current_font().font.y_advance as usize;
            return;
        }
        if c == '\r' {
            return;
        }
        let c: usize = c as usize;
        if (c < self.current_font().font.first as usize)
            || (c > self.current_font().font.last as usize)
        {
            return;
        }
        let first: usize = self.current_font().font.first as usize;
        let glyph: &PFXglyph = &self.current_font().font.glyphs[(c as usize) - first];
        let w = glyph.width as usize;
        let h = glyph.height as usize;

        // also ' ' here
        if (w <= 0) || (h <= 0) {
            //
            if self.cursor_y > self.current_font().max_height {
                let clear_h = ((self.current_font().max_height as isize)
                    + (glyph.y_offset as isize))
                    .max(0) as usize;
                self.my_square(
                    self.cursor_x,
                    self.cursor_y - self.current_font().max_height,
                    self.current_font().font.glyphs[0].x_advance as usize, // advance by the 1st char, not necessarily correct
                    clear_h,
                    self.bg,
                );
            }
            self.cursor_x += glyph.x_advance as usize;
            return;
        }

        let xo = glyph.x_offset as isize;
        if ((self.cursor_x as isize) + xo + (w as isize)) > (self.width as isize) {
            self.cursor_x = 0;
            self.cursor_y += self.current_font().font.y_advance as usize;
        }

        self.cursor_x += self.my_draw_char(self.cursor_x, self.cursor_y, c, self.fg, self.bg);
    }
    ///
    ///
    ///
    pub fn set_text_color(&mut self, f: u16, b: u16) {
        self.fg = f;
        self.bg = b;
    }
    ///
    ///
    ///
    fn my_draw_char(&mut self, x: usize, y: usize, c: usize, fg: u16, bg: u16) -> usize {
        let full_c = c;
        let mut c = c;
        let mut y: usize = y;
        c -= self.current_font().font.first as usize;

        let glyph: &PFXglyph = &(self.current_font().font.glyphs[c]);

        let w: usize = glyph.width as usize;
        let mut h: usize = glyph.height as usize;
        let advv: usize = glyph.x_advance as usize + 1;
        let top: usize =
            (self.current_font().max_height as isize + glyph.y_offset as isize) as usize;
        // Special case
        if full_c == (' ' as usize) {
            if y >= top {
                self.my_square(
                    x,
                    (y - top) as usize,
                    advv, //Fix!
                    self.current_font().max_height + 2,
                    bg,
                );
            }
            return advv;
        }

        // top & bottom
        if y > self.current_font().max_height {
            self.my_square(x, y - self.current_font().max_height, advv, top, bg);
        }
        let bottom: isize = -(glyph.y_offset as isize) - (h as isize);
        if bottom >= -2 {
            self.my_square(
                x,
                ((y as isize) - bottom) as usize,
                advv,
                (bottom + 2) as usize,
                bg,
            );
        }

        let fg = self.access.color_map(fg);
        let bg = self.access.color_map(bg);

        // offset is <0 most of the time
        let mut tmpy: isize = y as isize;
        tmpy += glyph.y_offset as isize;
        if tmpy < 0 {
            return glyph.x_advance as usize;
        }
        y = tmpy as usize;

        let left: usize = (glyph.x_offset as isize).max(0) as usize;
        let mut right: isize = (advv as isize) - (w as isize + (left as isize));
        if right < 0 {
            right = 0;
        }

        self.access.set_address(x, y, advv, h);
        // Pre-fill & left /right
        for i in 0..left {
            self.src_buf[i] = bg;
        }
        let right_border = left + w + right as usize;
        for i in (w + left)..right_border {
            self.src_buf[i] = bg;
        }
        // fill in body

        self.access.data_begin();

        // dont draw out of screen
        if y + h >= self.height {
            h = self.height - y;
        }
        let glyph_data: &[u8] = &(self.current_font().font.bitmap[(glyph.offset as usize)..]);
        match self.current_font().font.bpp {
            1 => {
                #[cfg(feature = "hs")]
                if self.current_font().font.shrinked != 0 {
                    self.inner_loop_1c(w, h, left, advv, fg, bg, glyph_data);
                } else {
                    self.inner_loop_1nc(w, h, left, advv, fg, bg, glyph_data);
                }
                #[cfg(not(feature = "hs"))]
                {
                    self.inner_loop_1nc(w, h, left, advv, fg, bg, glyph_data);
                }
            }
            #[cfg(feature = "font_2bpp")]
            2 => {
                #[cfg(feature = "hs")]
                if self.current_font().font.shrinked != 0 {
                    self.inner_loop_2c(w, h, left, advv, fg, bg, glyph_data);
                } else {
                    self.inner_loop_2nc(w, h, left, advv, fg, bg, glyph_data);
                }
                #[cfg(not(feature = "hs"))]
                {
                    self.inner_loop_2nc(w, h, left, advv, fg, bg, glyph_data);
                }
            }
            _ => {}
        }
        self.access.data_end();
        return glyph.x_advance as usize;
    }
    ///
    ///
    ///
    pub fn print(&mut self, x: usize, y: usize, text: &str) {
        self.cursor_x = x;
        self.cursor_y = y;
        for &b in text.as_bytes() {
            self.write_char(b as char);
            self.cursor_x += 1;
        }
    }
    pub fn print_up_to(&mut self, text: &str, max_width_in_pixels: usize) {
        let last_pos = self.cursor_x + max_width_in_pixels;
        let index = self.current_font_index as usize;
        let s = text.len() as usize;
        for i in 0..s {
            if self.cursor_x >= last_pos {
                return;
            }
            let c: char = text.as_bytes()[i] as char;
            self.write_char(c);
        }

        if last_pos > self.cursor_x
        // fill in
        {
            let w = last_pos - self.cursor_x;
            let max_height = self.font_infos[index].max_height;
            self.my_square(
                self.cursor_x,
                self.cursor_y.saturating_sub(max_height),
                w,
                max_height + 2,
                self.bg,
            );
        }
    }
}
// EOF
