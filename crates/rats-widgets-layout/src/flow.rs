use std::ops::Range;

use crate::{LayoutError, Point, Rect, Size, geometry::nonnegative};

/// Limites de uma dimensão. O máximo pode ser `f64::INFINITY`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limits {
    min: f64,
    max: f64,
}

impl Limits {
    pub fn new(min: f64, max: f64) -> Result<Self, LayoutError> {
        if nonnegative(min) && max >= min {
            Ok(Self { min, max })
        } else {
            Err(LayoutError::InvalidConstraint)
        }
    }

    pub fn min(self) -> f64 {
        self.min
    }

    pub fn max(self) -> f64 {
        self.max
    }
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            min: 0.0,
            max: f64::INFINITY,
        }
    }
}

/// Limites independentes de largura e altura.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Constraints {
    pub width: Limits,
    pub height: Limits,
}

/// Alinha um item dentro do espaço disponível. O mínimo tem prioridade quando
/// o espaço é menor que o exigido pelo item.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Alignment {
    #[default]
    Start,
    Center,
    End,
    /// Usa o espaço disponível até o máximo do item, a partir do início.
    Stretch,
}

/// Alinhamento do conjunto de itens quando sobra espaço no eixo principal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Justify {
    #[default]
    Start,
    Center,
    End,
}

/// Calcula a posição de um item nos dois eixos, por exemplo dentro de uma célula.
pub fn align_in(
    bounds: Rect,
    preferred: Size,
    constraints: Constraints,
    horizontal: Alignment,
    vertical: Alignment,
) -> Result<Rect, LayoutError> {
    let (x, width) = align_axis(
        bounds.size().width(),
        preferred.width(),
        constraints.width,
        horizontal,
    );
    let (y, height) = align_axis(
        bounds.size().height(),
        preferred.height(),
        constraints.height,
        vertical,
    );
    placed_rect(bounds.origin(), x, y, width, height)
}

fn align_axis(available: f64, preferred: f64, limits: Limits, align: Alignment) -> (f64, f64) {
    let desired = if align == Alignment::Stretch {
        available
    } else {
        preferred.min(available)
    };
    let size = desired.clamp(limits.min, limits.max);
    let free = (available - size).max(0.0);
    let offset = match align {
        Alignment::Start | Alignment::Stretch => 0.0,
        Alignment::Center => free / 2.0,
        Alignment::End => free,
    };
    (offset, size)
}

/// Medida preferida, limites e peso de expansão de uma faixa de grade.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Track {
    preferred: f64,
    limits: Limits,
    grow: f64,
}

impl Track {
    /// Um peso zero mantém o tamanho preferido quando sobra espaço.
    /// Todas as faixas podem encolher até seus mínimos.
    pub fn new(preferred: f64, limits: Limits, grow: f64) -> Result<Self, LayoutError> {
        if nonnegative(preferred) && nonnegative(grow) {
            Ok(Self {
                preferred,
                limits,
                grow,
            })
        } else {
            Err(LayoutError::InvalidConstraint)
        }
    }

    pub fn fixed(size: f64) -> Result<Self, LayoutError> {
        Self::new(size, Limits::new(size, size)?, 0.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    Horizontal,
    Vertical,
}

impl Axis {
    fn order<T>(self, first: T, second: T) -> (T, T) {
        match self {
            Self::Horizontal => (first, second),
            Self::Vertical => (second, first),
        }
    }
}

/// Medida fornecida pelo componente e comportamento dentro de um layout linear.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LinearItem {
    pub preferred: Size,
    pub constraints: Constraints,
    /// Peso de expansão no eixo principal. Deve ser finito e não negativo.
    pub grow: f64,
    pub cross_alignment: Alignment,
}

/// Linha ou coluna ordenada com espaçamento e alinhamento do conjunto.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinearLayout {
    pub axis: Axis,
    pub gap: f64,
    pub justify: Justify,
}

/// Retângulos dos itens e tamanho de conteúdo medido a partir da origem do layout.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Positioned {
    pub items: Vec<Rect>,
    pub content_size: Size,
}

impl LinearLayout {
    /// Posiciona os itens na ordem recebida, deixando extravasar os mínimos
    /// que excederem o espaço disponível.
    pub fn arrange(self, bounds: Rect, items: &[LinearItem]) -> Result<Positioned, LayoutError> {
        let (main_extent, cross_extent) = self
            .axis
            .order(bounds.size().width(), bounds.size().height());
        let tracks = items
            .iter()
            .map(|item| {
                let (preferred, _) = self
                    .axis
                    .order(item.preferred.width(), item.preferred.height());
                let (limits, _) = self
                    .axis
                    .order(item.constraints.width, item.constraints.height);
                Track::new(preferred, limits, item.grow)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let (sizes, used) = track_sizes(&tracks, main_extent, self.gap)?;
        let free = (main_extent - used).max(0.0);
        let start = match self.justify {
            Justify::Start => 0.0,
            Justify::Center => free / 2.0,
            Justify::End => free,
        };
        let origin = bounds.origin();
        let (main_origin, cross_origin) = self.axis.order(origin.x(), origin.y());
        let main_bands = bands(sizes, main_origin, start, self.gap)?;
        let mut content_cross: f64 = 0.0;
        let mut rectangles = Vec::with_capacity(items.len());
        for (item, main_band) in items.iter().zip(main_bands) {
            let (_, preferred) = self
                .axis
                .order(item.preferred.width(), item.preferred.height());
            let (_, limits) = self
                .axis
                .order(item.constraints.width, item.constraints.height);
            let (cross, cross_size) =
                align_axis(cross_extent, preferred, limits, item.cross_alignment);
            let cross_band = Band::new(cross_origin, cross, cross_size)?;
            let (x, y) = self.axis.order(main_band, cross_band);
            rectangles
                .push(band_rect(x.start, y.start, x.end, y.end).ok_or(LayoutError::Overflow)?);
            content_cross = content_cross.max(cross + cross_size);
        }
        let content_main = if items.is_empty() { 0.0 } else { start + used };
        let (width, height) = self.axis.order(content_main, content_cross);
        Ok(Positioned {
            items: rectangles,
            content_size: calculated_size(width, height)?,
        })
    }
}

/// Grade com faixas explícitas de coluna e linha, na ordem visual.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridLayout<'a> {
    pub columns: &'a [Track],
    pub rows: &'a [Track],
    pub column_gap: f64,
    pub row_gap: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Band {
    start: f64,
    end: f64,
}

impl Band {
    fn new(origin: f64, offset: f64, size: f64) -> Result<Self, LayoutError> {
        let start = origin + offset;
        let end = origin + (offset + size);
        if !start.is_finite() || !end.is_finite() || (size > 0.0 && start == end) {
            return Err(LayoutError::Overflow);
        }
        Ok(Self { start, end })
    }
}

/// Geometria resolvida da grade. As células são calculadas conforme o acesso.
#[derive(Clone, Debug, PartialEq)]
pub struct Grid {
    columns: Vec<Band>,
    rows: Vec<Band>,
    content_size: Size,
}

impl GridLayout<'_> {
    pub fn arrange(self, bounds: Rect) -> Result<Grid, LayoutError> {
        let (widths, width) = track_sizes(self.columns, bounds.size().width(), self.column_gap)?;
        let (heights, height) = track_sizes(self.rows, bounds.size().height(), self.row_gap)?;
        Ok(Grid {
            columns: bands(widths, bounds.origin().x(), 0.0, self.column_gap)?,
            rows: bands(heights, bounds.origin().y(), 0.0, self.row_gap)?,
            content_size: calculated_size(width, height)?,
        })
    }
}

impl Grid {
    pub fn content_size(&self) -> Size {
        self.content_size
    }

    pub fn cell(&self, row: usize, column: usize) -> Option<Rect> {
        let row = self.rows.get(row)?;
        let column = self.columns.get(column)?;
        band_rect(column.start, row.start, column.end, row.end)
    }

    /// Cobre faixas não vazias de linhas e colunas, incluindo os espaços internos.
    pub fn region(&self, rows: Range<usize>, columns: Range<usize>) -> Option<Rect> {
        if rows.is_empty() || columns.is_empty() {
            return None;
        }
        band_rect(
            self.columns.get(columns.start)?.start,
            self.rows.get(rows.start)?.start,
            self.columns.get(columns.end - 1)?.end,
            self.rows.get(rows.end - 1)?.end,
        )
    }
}

fn bands(
    sizes: Vec<f64>,
    origin: f64,
    mut offset: f64,
    gap: f64,
) -> Result<Vec<Band>, LayoutError> {
    let mut bands = Vec::with_capacity(sizes.len());
    for size in sizes {
        bands.push(Band::new(origin, offset, size)?);
        offset += size;
        offset += gap;
    }
    Ok(bands)
}

fn band_rect(x: f64, y: f64, right: f64, bottom: f64) -> Option<Rect> {
    Rect::from_edges(Point::new(x, y).ok()?, Point::new(right, bottom).ok()?).ok()
}

fn placed_rect(
    origin: Point,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) -> Result<Rect, LayoutError> {
    Rect::new(origin.x() + x, origin.y() + y, width, height).map_err(|_| LayoutError::Overflow)
}

fn calculated_size(width: f64, height: f64) -> Result<Size, LayoutError> {
    Size::new(width, height).map_err(|_| LayoutError::Overflow)
}

fn track_sizes(tracks: &[Track], extent: f64, gap: f64) -> Result<(Vec<f64>, f64), LayoutError> {
    if !nonnegative(gap) {
        return Err(LayoutError::InvalidConstraint);
    }
    let spacing = gap * tracks.len().saturating_sub(1) as f64;
    let mut sizes: Vec<_> = tracks
        .iter()
        .map(|t| t.preferred.clamp(t.limits.min, t.limits.max))
        .collect();
    let total: f64 = sizes.iter().sum();
    if !spacing.is_finite() || !total.is_finite() {
        return Err(LayoutError::Overflow);
    }
    let available = (extent - spacing).max(0.0);
    if available > total {
        distribute_growth(tracks, &mut sizes, available - total);
    } else if available < total {
        let capacity: f64 = tracks
            .iter()
            .zip(&sizes)
            .map(|(track, size)| size - track.limits.min)
            .sum();
        if capacity > 0.0 {
            let fraction = ((total - available) / capacity).min(1.0);
            for (track, size) in tracks.iter().zip(&mut sizes) {
                *size = if fraction == 1.0 {
                    track.limits.min
                } else {
                    *size - (*size - track.limits.min) * fraction
                };
            }
        }
    }
    let used = sizes.iter().sum::<f64>() + spacing;
    if !used.is_finite() {
        return Err(LayoutError::Overflow);
    }
    Ok((sizes, used))
}

fn distribute_growth(tracks: &[Track], sizes: &mut [f64], mut remaining: f64) {
    let mut active: Vec<_> = tracks
        .iter()
        .zip(sizes.iter())
        .enumerate()
        .filter_map(|(index, (track, &size))| {
            (track.grow > 0.0 && size < track.limits.max).then_some(index)
        })
        .collect();
    while remaining > 0.0 && !active.is_empty() {
        let scale = active
            .iter()
            .map(|&index| tracks[index].grow)
            .fold(0.0, f64::max);
        let weight: f64 = active.iter().map(|&index| tracks[index].grow / scale).sum();
        let mut assigned = 0.0;
        let previous = active.len();
        active.retain(|&index| {
            let track = tracks[index];
            let share = remaining * ((track.grow / scale) / weight);
            let size = &mut sizes[index];
            let next = (*size + share).min(track.limits.max);
            assigned += next - *size;
            *size = next;
            next < track.limits.max
        });
        if active.len() == previous {
            break;
        }
        remaining -= assigned;
    }
}
