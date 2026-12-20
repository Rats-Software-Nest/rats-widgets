//! Layout em coordenadas lógicas, com conversão explícita para células.
//!
//! Use [`LinearLayout`] e [`GridLayout`] para posicionar componentes e
//! [`Viewport`] para calcular suas regiões visíveis após a rolagem.

mod flow;
mod geometry;
mod viewport;

use std::fmt;

pub use flow::{
    Alignment, Axis, Constraints, Grid, GridLayout, Justify, Limits, LinearItem, LinearLayout,
    Positioned, Track, align_in,
};
pub use geometry::{CellMetrics, CellPoint, CellRect, Point, Rect, Size};
pub use viewport::{Placement, Viewport};

/// Erro ao definir ou calcular um layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayoutError {
    /// Posição não finita, tamanho negativo ou métrica de célula inválida.
    InvalidGeometry,
    /// Faixa de tamanho, peso de expansão ou espaçamento inválido.
    InvalidConstraint,
    /// A geometria calculada excede a representação das coordenadas.
    Overflow,
}

impl fmt::Display for LayoutError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidGeometry => "geometria inválida",
            Self::InvalidConstraint => "restrição de layout inválida",
            Self::Overflow => "coordenadas de layout fora da representação",
        })
    }
}

impl std::error::Error for LayoutError {}
