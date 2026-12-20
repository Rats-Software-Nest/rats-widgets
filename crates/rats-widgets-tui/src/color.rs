//! Compatibilidade de cores com terminais sem TrueColor.
//!
//! Os temas definem cores RGB. Em terminais com 256 ou 16 cores, o backend
//! aproxima cada cor da paleta disponível depois do desenho, sem alterar os
//! componentes.

use ratatui::{buffer::Buffer, style::Color};

/// Quantidade de cores aceita pelo terminal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ColorDepth {
    /// 16 cores ANSI, cujos valores dependem do esquema do emulador.
    Ansi16,
    /// Paleta xterm de 256 cores.
    Ansi256,
    /// Cores RGB de 24 bits.
    #[default]
    TrueColor,
}

impl ColorDepth {
    /// Estima a profundidade a partir de `COLORTERM` e `TERM`.
    ///
    /// Recebe os valores já lidos para não impor acesso ao ambiente. Sem
    /// indicação, assume 256 cores, suportadas pelos emuladores atuais.
    pub fn detect(colorterm: Option<&str>, term: Option<&str>) -> Self {
        let colorterm = colorterm.unwrap_or_default().to_ascii_lowercase();
        if colorterm.contains("truecolor") || colorterm.contains("24bit") {
            return Self::TrueColor;
        }
        let term = term.unwrap_or_default().to_ascii_lowercase();
        if term.contains("direct") || term.contains("truecolor") {
            Self::TrueColor
        } else if term.contains("256color") || term.is_empty() {
            Self::Ansi256
        } else if term == "dumb" || term == "linux" || term == "vt100" || term == "ansi" {
            Self::Ansi16
        } else {
            Self::Ansi256
        }
    }

    /// Aproxima uma cor para esta profundidade. Cores não RGB são mantidas.
    pub fn adapt(self, color: Color) -> Color {
        let Color::Rgb(r, g, b) = color else {
            return color;
        };
        match self {
            Self::TrueColor => color,
            Self::Ansi256 => Color::Indexed(nearest_256(r, g, b)),
            Self::Ansi16 => nearest_16(r, g, b),
        }
    }

    /// Aproxima as cores de todas as células do buffer.
    ///
    /// Use depois do desenho e antes de enviar o quadro ao terminal.
    pub fn adapt_buffer(self, buffer: &mut Buffer) {
        if self == Self::TrueColor {
            return;
        }
        for cell in &mut buffer.content {
            cell.fg = self.adapt(cell.fg);
            cell.bg = self.adapt(cell.bg);
        }
    }
}

const CUBE: [u8; 6] = [0, 95, 135, 175, 215, 255];

fn distance(a: (u8, u8, u8), b: (u8, u8, u8)) -> u32 {
    let channel = |x: u8, y: u8| u32::from(x.abs_diff(y)).pow(2);
    channel(a.0, b.0) + channel(a.1, b.1) + channel(a.2, b.2)
}

fn nearest_cube_level(value: u8) -> usize {
    (0..CUBE.len())
        .min_by_key(|&index| CUBE[index].abs_diff(value))
        .unwrap_or(0)
}

/// Índice xterm mais próximo entre o cubo 6x6x6 e a rampa de cinzas.
fn nearest_256(r: u8, g: u8, b: u8) -> u8 {
    let target = (r, g, b);
    let (ri, gi, bi) = (
        nearest_cube_level(r),
        nearest_cube_level(g),
        nearest_cube_level(b),
    );
    let cube = (CUBE[ri], CUBE[gi], CUBE[bi]);
    let cube_index = 16 + 36 * ri + 6 * gi + bi;
    let average = (u32::from(r) + u32::from(g) + u32::from(b)) / 3;
    let gray_step = ((average.saturating_sub(8) + 5) / 10).min(23);
    let gray_value = u8::try_from(8 + 10 * gray_step).unwrap_or(238);
    let gray = (gray_value, gray_value, gray_value);
    let index = if distance(target, gray) < distance(target, cube) {
        232 + gray_step as usize
    } else {
        cube_index
    };
    u8::try_from(index).unwrap_or(15)
}

/// Cores ANSI básicas com os valores de referência do xterm.
const ANSI16: [(Color, (u8, u8, u8)); 16] = [
    (Color::Black, (0, 0, 0)),
    (Color::Red, (205, 0, 0)),
    (Color::Green, (0, 205, 0)),
    (Color::Yellow, (205, 205, 0)),
    (Color::Blue, (0, 0, 238)),
    (Color::Magenta, (205, 0, 205)),
    (Color::Cyan, (0, 205, 205)),
    (Color::Gray, (229, 229, 229)),
    (Color::DarkGray, (127, 127, 127)),
    (Color::LightRed, (255, 0, 0)),
    (Color::LightGreen, (0, 255, 0)),
    (Color::LightYellow, (255, 255, 0)),
    (Color::LightBlue, (92, 92, 255)),
    (Color::LightMagenta, (255, 0, 255)),
    (Color::LightCyan, (0, 255, 255)),
    (Color::White, (255, 255, 255)),
];

fn nearest_16(r: u8, g: u8, b: u8) -> Color {
    ANSI16
        .iter()
        .min_by_key(|(_, rgb)| distance((r, g, b), *rgb))
        .map(|(color, _)| *color)
        .unwrap_or(Color::Reset)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::layout::Rect;

    #[test]
    fn detects_common_terminals() {
        assert_eq!(
            ColorDepth::detect(Some("truecolor"), Some("xterm")),
            ColorDepth::TrueColor
        );
        assert_eq!(
            ColorDepth::detect(Some("24bit"), None),
            ColorDepth::TrueColor
        );
        assert_eq!(
            ColorDepth::detect(None, Some("xterm-direct")),
            ColorDepth::TrueColor
        );
        assert_eq!(
            ColorDepth::detect(None, Some("xterm-256color")),
            ColorDepth::Ansi256
        );
        assert_eq!(ColorDepth::detect(None, Some("linux")), ColorDepth::Ansi16);
        assert_eq!(ColorDepth::detect(None, None), ColorDepth::Ansi256);
        assert_eq!(
            ColorDepth::detect(Some(""), Some("screen")),
            ColorDepth::Ansi256
        );
    }

    #[test]
    fn approximates_xterm_indexes() {
        let depth = ColorDepth::Ansi256;
        assert_eq!(depth.adapt(Color::Rgb(0, 0, 0)), Color::Indexed(16));
        assert_eq!(depth.adapt(Color::Rgb(255, 255, 255)), Color::Indexed(231));
        assert_eq!(depth.adapt(Color::Rgb(255, 0, 0)), Color::Indexed(196));
        assert_eq!(depth.adapt(Color::Rgb(128, 128, 128)), Color::Indexed(244));
        // Charcoal do rats Original fica na rampa de cinzas escuros.
        assert_eq!(
            depth.adapt(Color::Rgb(0x28, 0x21, 0x1C)),
            Color::Indexed(235)
        );
        assert_eq!(depth.adapt(Color::Reset), Color::Reset);
        assert_eq!(depth.adapt(Color::Indexed(3)), Color::Indexed(3));
    }

    #[test]
    fn approximates_basic_ansi_colors() {
        let depth = ColorDepth::Ansi16;
        assert_eq!(depth.adapt(Color::Rgb(0x28, 0x21, 0x1C)), Color::Black);
        assert_eq!(depth.adapt(Color::Rgb(0xEB, 0xDB, 0xB2)), Color::Gray);
        assert_eq!(depth.adapt(Color::Rgb(250, 10, 10)), Color::LightRed);
        assert_eq!(
            ColorDepth::TrueColor.adapt(Color::Rgb(1, 2, 3)),
            Color::Rgb(1, 2, 3)
        );
    }

    #[test]
    fn adapts_every_cell_after_drawing() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 2, 1));
        buffer[(0, 0)].set_fg(Color::Rgb(255, 0, 0));
        buffer[(1, 0)].set_bg(Color::Rgb(0, 0, 0));
        ColorDepth::Ansi256.adapt_buffer(&mut buffer);
        assert_eq!(buffer[(0, 0)].fg, Color::Indexed(196));
        assert_eq!(buffer[(1, 0)].bg, Color::Indexed(16));
        assert_eq!(buffer[(1, 0)].fg, Color::Reset);
    }
}
