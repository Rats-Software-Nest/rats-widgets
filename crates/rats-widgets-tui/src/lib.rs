//! Componentes e auxiliares para renderização em células Ratatui.

mod button;
pub mod catalog;
pub mod color;
pub mod components;
pub mod data;
mod dialog;
pub mod input;
#[cfg(feature = "raster-layer")]
pub mod layer;
mod markdown;
mod menu;
pub mod navigation;
pub mod overlays;
mod palette;
mod raster;
pub mod regions;
pub mod render;
pub mod specialized;
mod syntax;
mod text;
pub mod theme;

pub use button::Button;
pub use color::ColorDepth;
pub use components::Draw;
pub use dialog::{Confirm, Confirmation};
pub use input::CellInput;
pub use markdown::{Media, markdown, media};
pub use menu::{Menu, MenuAction};
pub use palette::{Command, CommandPalette, PaletteAction};
pub use raster::Raster;
pub use regions::HitRegions;
pub use render::{TextRenderer, write_ansi};
pub use syntax::highlight;
pub use text::{TextArea, TextField};
