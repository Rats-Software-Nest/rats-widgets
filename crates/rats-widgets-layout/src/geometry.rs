use crate::LayoutError;

/// Posição em unidades gráficas lógicas, com eixos para a direita e para baixo.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    x: f64,
    y: f64,
}

impl Point {
    pub fn new(x: f64, y: f64) -> Result<Self, LayoutError> {
        if x.is_finite() && y.is_finite() {
            Ok(Self { x, y })
        } else {
            Err(LayoutError::InvalidGeometry)
        }
    }

    pub fn x(self) -> f64 {
        self.x
    }

    pub fn y(self) -> f64 {
        self.y
    }
}

/// Dimensões finitas e não negativas em unidades gráficas lógicas.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size {
    width: f64,
    height: f64,
}

impl Size {
    pub fn new(width: f64, height: f64) -> Result<Self, LayoutError> {
        if nonnegative(width) && nonnegative(height) {
            Ok(Self { width, height })
        } else {
            Err(LayoutError::InvalidGeometry)
        }
    }

    pub fn width(self) -> f64 {
        self.width
    }

    pub fn height(self) -> f64 {
        self.height
    }
}

pub(crate) fn nonnegative(value: f64) -> bool {
    value.is_finite() && value >= 0.0
}

/// Retângulo lógico que inclui as bordas superior e esquerda e exclui as opostas.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    min: Point,
    max: Point,
}

impl Rect {
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Result<Self, LayoutError> {
        Self::from_parts(Point::new(x, y)?, Size::new(width, height)?)
    }

    pub fn from_parts(origin: Point, size: Size) -> Result<Self, LayoutError> {
        let right = origin.x + size.width;
        let bottom = origin.y + size.height;
        if (size.width > 0.0 && right == origin.x) || (size.height > 0.0 && bottom == origin.y) {
            return Err(LayoutError::Overflow);
        }
        let end = Point::new(right, bottom).map_err(|_| LayoutError::Overflow)?;
        Self::from_edges(origin, end)
    }

    /// Constrói o retângulo a partir de dois cantos, mantendo as bordas exatas.
    pub fn from_edges(min: Point, max: Point) -> Result<Self, LayoutError> {
        if max.x < min.x || max.y < min.y {
            return Err(LayoutError::InvalidGeometry);
        }
        if !(max.x - min.x).is_finite() || !(max.y - min.y).is_finite() {
            return Err(LayoutError::Overflow);
        }
        Ok(Self { min, max })
    }

    pub fn origin(self) -> Point {
        self.min
    }

    pub fn end(self) -> Point {
        self.max
    }

    pub fn size(self) -> Size {
        Size {
            width: self.max.x - self.min.x,
            height: self.max.y - self.min.y,
        }
    }

    pub fn contains(self, point: Point) -> bool {
        self.min.x <= point.x
            && point.x < self.max.x
            && self.min.y <= point.y
            && point.y < self.max.y
    }

    /// Retorna a área comum. Bordas em contato e áreas vazias não se sobrepõem.
    pub fn intersection(self, other: Self) -> Option<Self> {
        let min = Point {
            x: self.min.x.max(other.min.x),
            y: self.min.y.max(other.min.y),
        };
        let max = Point {
            x: self.max.x.min(other.max.x),
            y: self.max.y.min(other.max.y),
        };
        (max.x > min.x && max.y > min.y).then_some(Self { min, max })
    }
}

/// Índices de coluna e linha. Valores negativos representam posições fora da origem.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CellPoint {
    pub column: i32,
    pub row: i32,
}

/// Faixas semiabertas de colunas e linhas, com cantos em índices assinados.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CellRect {
    min: CellPoint,
    max: CellPoint,
}

impl CellRect {
    pub fn from_edges(min: CellPoint, max: CellPoint) -> Result<Self, LayoutError> {
        if min.column > max.column || min.row > max.row {
            return Err(LayoutError::InvalidGeometry);
        }
        Ok(Self { min, max })
    }

    pub fn origin(self) -> CellPoint {
        self.min
    }

    pub fn end(self) -> CellPoint {
        self.max
    }

    pub fn columns(self) -> u32 {
        self.max.column.abs_diff(self.min.column)
    }

    pub fn rows(self) -> u32 {
        self.max.row.abs_diff(self.min.row)
    }
}

/// Conversão entre coordenadas lógicas e células com dimensões positivas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellMetrics {
    origin: Point,
    cell_size: Size,
}

impl CellMetrics {
    /// `origin` corresponde ao canto superior esquerdo da célula (0, 0).
    pub fn new(origin: Point, cell_size: Size) -> Result<Self, LayoutError> {
        if cell_size.width > 0.0 && cell_size.height > 0.0 {
            Ok(Self { origin, cell_size })
        } else {
            Err(LayoutError::InvalidGeometry)
        }
    }

    pub fn cell_origin(self, cell: CellPoint) -> Result<Point, LayoutError> {
        Point::new(
            self.cell_size
                .width
                .mul_add(f64::from(cell.column), self.origin.x),
            self.cell_size
                .height
                .mul_add(f64::from(cell.row), self.origin.y),
        )
        .map_err(|_| LayoutError::Overflow)
    }

    pub fn graphics_rect(self, cells: CellRect) -> Result<Rect, LayoutError> {
        let start = self.cell_origin(cells.min)?;
        let end = self.cell_origin(cells.max)?;
        if (cells.columns() > 0 && start.x == end.x) || (cells.rows() > 0 && start.y == end.y) {
            return Err(LayoutError::Overflow);
        }
        Rect::from_edges(start, end)
    }

    /// Identifica a célula que contém o ponto, arredondando em direção a menos infinito.
    pub fn cell_at(self, point: Point) -> Result<CellPoint, LayoutError> {
        Ok(CellPoint {
            column: cell_index(point.x, self.origin.x, self.cell_size.width, false)?,
            row: cell_index(point.y, self.origin.y, self.cell_size.height, false)?,
        })
    }

    /// Cobre o retângulo lógico com células, arredondando cada borda para fora.
    /// Uma dimensão vazia continua vazia. A conversão usa aritmética `f64`.
    pub fn covering_cells(self, rect: Rect) -> Result<CellRect, LayoutError> {
        let start = self.cell_at(rect.min)?;
        let end = CellPoint {
            column: if rect.min.x == rect.max.x {
                start.column
            } else {
                cell_index(rect.max.x, self.origin.x, self.cell_size.width, true)?
            },
            row: if rect.min.y == rect.max.y {
                start.row
            } else {
                cell_index(rect.max.y, self.origin.y, self.cell_size.height, true)?
            },
        };
        CellRect::from_edges(start, end)
    }
}

fn cell_index(point: f64, origin: f64, step: f64, upper_edge: bool) -> Result<i32, LayoutError> {
    // Compare com as mesmas bordas da conversão direta para resolver sem ambiguidades
    // pontos sobre divisões fracionárias, como os múltiplos de 0,1.
    let edge = |index: i64| step.mul_add(index as f64, origin);
    let mut low = i64::from(i32::MIN);
    let mut high = i64::from(i32::MAX) + 1;
    if point < edge(low) || point >= edge(high) {
        return Err(LayoutError::Overflow);
    }
    while low < high {
        let middle = low + (high - low) / 2;
        let position = edge(middle);
        if position < point || (!upper_edge && position == point) {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    let index = if upper_edge { low } else { low - 1 };
    i32::try_from(index).map_err(|_| LayoutError::Overflow)
}
