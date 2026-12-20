use ratatui::{buffer::Buffer, layout::Rect, style::Color, widgets::Widget};
use rats_widgets_core::components::ImageFit;

/// Renders an RGBA image with two vertical samples per terminal cell.
/// Works in both backends through the same Ratatui buffer.
pub struct Raster<'a> {
    rgba: &'a [u8],
    width: usize,
    height: usize,
    background: [u8; 3],
    fit: ImageFit,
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
            fit: ImageFit::Contain,
        })
    }

    /// Define como a imagem ocupa a área. O padrão é [`ImageFit::Contain`].
    pub fn with_fit(mut self, fit: ImageFit) -> Self {
        self.fit = fit;
        self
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
        let scale_x = max_w as f64 / self.width as f64;
        let scale_y = max_h as f64 / self.height as f64;
        let scaled = |scale: f64| {
            (
                ((self.width as f64 * scale).round() as usize).max(1),
                ((self.height as f64 * scale).round() as usize).max(1),
            )
        };
        let (w, h) = match self.fit {
            ImageFit::Fill => (max_w, max_h),
            ImageFit::Contain => {
                let (w, h) = scaled(scale_x.min(scale_y));
                (w.min(max_w), h.min(max_h))
            }
            ImageFit::Cover => {
                let (w, h) = scaled(scale_x.max(scale_y));
                (w.max(max_w), h.max(max_h))
            }
        };
        // Janela visível da imagem escalada; só Cover a recorta.
        let (visible_w, visible_h) = (w.min(max_w), h.min(max_h));
        let (offset_x, offset_y) = ((w - visible_w) / 2, (h - visible_h) / 2);
        let x0 = area.x + ((max_w - visible_w) / 2) as u16;
        let y0 = area.y + ((max_h - visible_h) / 4) as u16;
        let [r, g, b] = self.background;
        for row in 0..visible_h.div_ceil(2) {
            for x in 0..visible_w {
                let y = row * 2;
                let fg = self.sample(offset_x + x, offset_y + y, w, h);
                let bg = if y + 1 < visible_h {
                    self.sample(offset_x + x, offset_y + y + 1, w, h)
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

    /// Imagem 2x1: metade esquerda vermelha, direita azul.
    const HALVES: [u8; 8] = [255, 0, 0, 255, 0, 0, 255, 255];

    fn colors(fit: ImageFit, area: Rect) -> Vec<(Color, Color)> {
        let mut buffer = Buffer::empty(area);
        Raster::new(&HALVES, 2, 1, [0; 3])
            .unwrap()
            .with_fit(fit)
            .render(area, &mut buffer);
        buffer
            .content
            .iter()
            .map(|cell| (cell.fg, cell.bg))
            .collect()
    }

    #[test]
    fn fill_stretches_and_cover_crops() {
        let red = Color::Rgb(255, 0, 0);
        let blue = Color::Rgb(0, 0, 255);
        let area = Rect::new(0, 0, 2, 2);
        // Fill: 2x4 meias-linhas, metade esquerda vermelha.
        assert_eq!(
            colors(ImageFit::Fill, area),
            [(red, red), (blue, blue), (red, red), (blue, blue)]
        );
        // Cover num quadrado 1x2 meias-linhas: só o centro (fronteira) aparece.
        let narrow = Rect::new(0, 0, 1, 1);
        let cover = colors(ImageFit::Cover, narrow);
        assert_eq!(cover.len(), 1);
        assert_eq!(cover[0].0, cover[0].1);
        // Contain no mesmo quadrado deixa a imagem inteira com margem.
        let contain = colors(ImageFit::Contain, narrow);
        assert_eq!(contain[0].1, Color::Rgb(0, 0, 0));
    }
}
