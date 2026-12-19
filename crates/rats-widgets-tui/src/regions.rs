//! Áreas desenhadas por quadro, para teste de acerto e coordenadas locais.
//!
//! O hospedeiro registra as áreas na ordem de desenho. O último registro que
//! contém o ponteiro fica por cima. As consultas servem à implementação de
//! [`rats_widgets_core::EventHost`].

use ratatui::layout::Rect;
use rats_widgets_core::WidgetId;
use rats_widgets_layout::{
    CellMetrics, CellPoint, CellRect, LayoutError, Point, Rect as LayoutRect,
};

use crate::input::unit_metrics;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Region {
    widget: WidgetId,
    area: Rect,
    visible: Rect,
}

/// Registro das áreas de widgets em células de um quadro.
#[derive(Clone, Debug, PartialEq)]
pub struct HitRegions {
    metrics: CellMetrics,
    regions: Vec<Region>,
}

impl Default for HitRegions {
    fn default() -> Self {
        Self::new(unit_metrics())
    }
}

impl HitRegions {
    /// Usa as mesmas métricas de célula da tradução da entrada.
    pub fn new(metrics: CellMetrics) -> Self {
        Self {
            metrics,
            regions: Vec::new(),
        }
    }

    /// Remove os registros do quadro anterior e mantém a capacidade alocada.
    pub fn clear(&mut self) {
        self.regions.clear();
    }

    /// Registra a área desenhada do widget.
    ///
    /// `clip` limita a parte que recebe o ponteiro, como em uma área rolável.
    /// Registrar o mesmo widget de novo substitui a área anterior e o traz para
    /// cima.
    pub fn push(&mut self, widget: WidgetId, area: Rect, clip: Rect) {
        self.regions.retain(|region| region.widget != widget);
        self.regions.push(Region {
            widget,
            area,
            visible: area.intersection(clip),
        });
    }

    /// Área registrada para o widget.
    pub fn area(&self, widget: WidgetId) -> Option<Rect> {
        self.regions
            .iter()
            .find(|region| region.widget == widget)
            .map(|region| region.area)
    }

    /// Widget visível mais acima no ponto lógico.
    pub fn hit_test(&self, x: f64, y: f64) -> Option<WidgetId> {
        let point = Point::new(x, y).ok()?;
        let cell = self.metrics.cell_at(point).ok()?;
        let (column, row) = (
            u16::try_from(cell.column).ok()?,
            u16::try_from(cell.row).ok()?,
        );
        self.regions
            .iter()
            .rev()
            .find(|region| region.visible.contains((column, row).into()))
            .map(|region| region.widget)
    }

    /// Converte um ponto lógico para a origem do widget, mesmo fora da área.
    pub fn to_local(&self, widget: WidgetId, x: f64, y: f64) -> Option<(f64, f64)> {
        let area = self.area(widget)?;
        let origin = self
            .metrics
            .cell_origin(CellPoint {
                column: i32::from(area.x),
                row: i32::from(area.y),
            })
            .ok()?;
        Some((x - origin.x(), y - origin.y()))
    }

    /// Área lógica correspondente às células do widget.
    pub fn logical_area(&self, widget: WidgetId) -> Option<LayoutRect> {
        to_layout_rect(self.area(widget)?, self.metrics).ok()
    }
}

/// Converte uma área de células Ratatui para coordenadas lógicas.
pub fn to_layout_rect(area: Rect, metrics: CellMetrics) -> Result<LayoutRect, LayoutError> {
    let corner = |column: u16, row: u16| CellPoint {
        column: i32::from(column),
        row: i32::from(row),
    };
    let cells = CellRect::from_edges(corner(area.x, area.y), corner(area.right(), area.bottom()))?;
    metrics.graphics_rect(cells)
}

/// Converte uma área lógica nas células que a cobrem, recortada por `bounds`.
///
/// Partes fora de `bounds` ou do intervalo `u16` são descartadas. Sem
/// interseção, devolve uma área vazia na origem de `bounds`.
pub fn to_buffer_rect(
    rect: LayoutRect,
    metrics: CellMetrics,
    bounds: Rect,
) -> Result<Rect, LayoutError> {
    let cells = metrics.covering_cells(rect)?;
    let clamp = |value: i32, min: u16, max: u16| -> u16 {
        u16::try_from(value.clamp(i32::from(min), i32::from(max))).unwrap_or(min)
    };
    let left = clamp(cells.origin().column, bounds.left(), bounds.right());
    let top = clamp(cells.origin().row, bounds.top(), bounds.bottom());
    let right = clamp(cells.end().column, bounds.left(), bounds.right());
    let bottom = clamp(cells.end().row, bounds.top(), bounds.bottom());
    if left >= right || top >= bottom {
        return Ok(Rect::new(bounds.x, bounds.y, 0, 0));
    }
    Ok(Rect::new(left, top, right - left, bottom - top))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rats_widgets_layout::Size;

    fn id(value: u64) -> WidgetId {
        WidgetId::new(value).unwrap()
    }

    #[test]
    fn the_last_region_drawn_is_on_top() {
        let mut regions = HitRegions::default();
        let screen = Rect::new(0, 0, 20, 10);
        regions.push(id(1), Rect::new(0, 0, 10, 5), screen);
        regions.push(id(2), Rect::new(5, 2, 10, 5), screen);
        assert_eq!(regions.hit_test(6.5, 3.5), Some(id(2)));
        assert_eq!(regions.hit_test(1.5, 1.5), Some(id(1)));
        assert_eq!(regions.hit_test(19.5, 9.5), None);
        assert_eq!(regions.hit_test(-0.5, 0.5), None);
        regions.push(id(1), Rect::new(0, 0, 10, 5), screen);
        assert_eq!(regions.hit_test(6.5, 3.5), Some(id(1)));
        regions.clear();
        assert_eq!(regions.hit_test(1.5, 1.5), None);
    }

    #[test]
    fn clipped_parts_do_not_receive_the_pointer() {
        let mut regions = HitRegions::default();
        regions.push(id(1), Rect::new(0, 0, 10, 10), Rect::new(0, 0, 10, 3));
        assert_eq!(regions.hit_test(1.5, 2.5), Some(id(1)));
        assert_eq!(regions.hit_test(1.5, 5.5), None);
        assert_eq!(regions.area(id(1)), Some(Rect::new(0, 0, 10, 10)));
    }

    #[test]
    fn local_positions_follow_the_cell_metrics() {
        let metrics =
            CellMetrics::new(Point::new(0.0, 0.0).unwrap(), Size::new(8.0, 16.0).unwrap()).unwrap();
        let mut regions = HitRegions::new(metrics);
        regions.push(id(3), Rect::new(2, 1, 4, 2), Rect::new(0, 0, 80, 24));
        assert_eq!(regions.hit_test(20.0, 20.0), Some(id(3)));
        assert_eq!(regions.to_local(id(3), 20.0, 20.0), Some((4.0, 4.0)));
        assert_eq!(regions.to_local(id(3), 0.0, 0.0), Some((-16.0, -16.0)));
        assert_eq!(
            regions.logical_area(id(3)),
            Some(LayoutRect::new(16.0, 16.0, 32.0, 32.0).unwrap())
        );
        assert_eq!(regions.to_local(id(9), 0.0, 0.0), None);
    }

    #[test]
    fn logical_rects_round_trip_through_cells() {
        let metrics = unit_metrics();
        let bounds = Rect::new(0, 0, 80, 24);
        let area = Rect::new(3, 4, 10, 2);
        let logical = to_layout_rect(area, metrics).unwrap();
        assert_eq!(to_buffer_rect(logical, metrics, bounds).unwrap(), area);
        let fractional = LayoutRect::new(2.5, 1.2, 3.0, 0.5).unwrap();
        assert_eq!(
            to_buffer_rect(fractional, metrics, bounds).unwrap(),
            Rect::new(2, 1, 4, 1)
        );
        let outside = LayoutRect::new(-5.0, -5.0, 10.0, 10.0).unwrap();
        assert_eq!(
            to_buffer_rect(outside, metrics, bounds).unwrap(),
            Rect::new(0, 0, 5, 5)
        );
        let far = LayoutRect::new(100.0, 100.0, 4.0, 4.0).unwrap();
        assert!(to_buffer_rect(far, metrics, bounds).unwrap().is_empty());
    }
}
