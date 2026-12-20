use ratatui::{buffer::Buffer, layout::Rect, style::Color, widgets::Widget};

/// Renders an RGBA image with two vertical samples per terminal cell.
/// Works in both backends through the same Ratatui buffer.
pub struct Raster<'a> {
    rgba: &'a [u8],
    width: usize,
    height: usize,
    background: [u8; 3],
}

impl<'a> Raster<'a> {
    /// Returns `None` for empty images or a buffer that does not match its dimensions.
    pub fn new(rgba: &'a [u8], width: usize, height: usize, background: [u8; 3]) -> Option<Self> {
        if width == 0 || height == 0 || width.checked_mul(height)?.checked_mul(4)? != rgba.len() {
            return None;
        }
        Some(Self {
            rgba,
            width,
            height,
            background,
        })
    }

    fn sample(&self, x: usize, y: usize, width: usize, height: usize) -> Color {
        let source_x = ((x as u128 * self.width as u128) / width as u128) as usize;
        let source_y = ((y as u128 * self.height as u128) / height as u128) as usize;
        let i = (source_y * self.width + source_x) * 4;
        let alpha = u32::from(self.rgba[i + 3]);
        let channel = |c| {
            let foreground = u32::from(self.rgba[i + c]);
            let background = u32::from(self.background[c]);
            ((foreground * alpha + background * (255 - alpha) + 127) / 255) as u8
        };
        Color::Rgb(channel(0), channel(1), channel(2))
    }
}

impl Widget for Raster<'_> {
    fn render(self, area: Rect, buffer: &mut Buffer) {
        if area.is_empty() {
            return;
        }
        let max_w = usize::from(area.width);
        let max_h = usize::from(area.height) * 2;
        let scale = (max_w as f64 / self.width as f64).min(max_h as f64 / self.height as f64);
        let w = ((self.width as f64 * scale).round() as usize).clamp(1, max_w);
        let h = ((self.height as f64 * scale).round() as usize).clamp(1, max_h);
        let x0 = area.x + ((max_w - w) / 2) as u16;
        let y0 = area.y + ((max_h - h) / 4) as u16;
        let [r, g, b] = self.background;
        for row in 0..h.div_ceil(2) {
            for x in 0..w {
                let y = row * 2;
                let fg = self.sample(x, y, w, h);
                let bg = if y + 1 < h {
                    self.sample(x, y + 1, w, h)
                } else {
                    Color::Rgb(r, g, b)
                };
                if let Some(cell) = buffer.cell_mut((x0 + x as u16, y0 + row as u16)) {
                    cell.reset();
                    cell.set_symbol("▀").set_fg(fg).set_bg(bg);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_both_halves_and_composites_transparency() {
        let area = Rect::new(0, 0, 1, 1);
        let mut buffer = Buffer::empty(area);
        Raster::new(&[200, 0, 0, 255, 0, 0, 200, 0], 1, 2, [40, 35, 30])
            .unwrap()
            .render(area, &mut buffer);
        assert_eq!(buffer[(0, 0)].symbol(), "▀");
        assert_eq!(buffer[(0, 0)].fg, Color::Rgb(200, 0, 0));
        assert_eq!(buffer[(0, 0)].bg, Color::Rgb(40, 35, 30));
        assert!(Raster::new(&[], usize::MAX, 2, [0; 3]).is_none());
    }
}
