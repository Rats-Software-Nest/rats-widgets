use crate::{LayoutError, Point, Rect, Size};

/// Posição final e recorte resultantes da projeção de um item no viewport.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    /// Retângulo completo. Use sua origem para calcular coordenadas locais.
    pub bounds: Rect,
    /// Área que pode ser desenhada e receber eventos de ponteiro.
    pub visible: Option<Rect>,
}

/// Região visível em coordenadas do hospedeiro, com rolagem em unidades lógicas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    bounds: Rect,
    content: Size,
    offset: Point,
}

impl Viewport {
    pub fn new(bounds: Rect, content: Size, offset: Point) -> Self {
        let mut viewport = Self {
            bounds,
            content,
            offset,
        };
        viewport.scroll_to(offset);
        viewport
    }

    pub fn offset(self) -> Point {
        self.offset
    }

    /// Limita cada eixo da rolagem ao intervalo entre zero e o excesso de conteúdo.
    pub fn scroll_to(&mut self, offset: Point) {
        let visible = self.bounds.size();
        self.offset = Point::new(
            offset
                .x()
                .clamp(0.0, (self.content.width() - visible.width()).max(0.0)),
            offset
                .y()
                .clamp(0.0, (self.content.height() - visible.height()).max(0.0)),
        )
        .expect("o deslocamento limitado é finito");
    }

    /// Projeta um item do espaço do conteúdo para o hospedeiro e calcula o recorte.
    pub fn place(self, item: Rect) -> Result<Placement, LayoutError> {
        let origin = self.bounds.origin();
        let translate = |point: Point| {
            Point::new(
                origin.x() + (point.x() - self.offset.x()),
                origin.y() + (point.y() - self.offset.y()),
            )
            .map_err(|_| LayoutError::Overflow)
        };
        let start = translate(item.origin())?;
        let end = translate(item.end())?;
        if (item.size().width() > 0.0 && start.x() == end.x())
            || (item.size().height() > 0.0 && start.y() == end.y())
        {
            return Err(LayoutError::Overflow);
        }
        let bounds = Rect::from_edges(start, end)?;
        Ok(Placement {
            bounds,
            visible: self.bounds.intersection(bounds),
        })
    }

    /// Traduz um ponto do hospedeiro para o conteúdo se estiver dentro do viewport.
    pub fn content_point(self, point: Point) -> Result<Option<Point>, LayoutError> {
        if !self.bounds.contains(point) {
            return Ok(None);
        }
        let origin = self.bounds.origin();
        Point::new(
            point.x() - origin.x() + self.offset.x(),
            point.y() - origin.y() + self.offset.y(),
        )
        .map(Some)
        .map_err(|_| LayoutError::Overflow)
    }
}
