//! Fachada do toolkit de interfaces do ecossistema rats.
//!
//! A feature padrão `tui` expõe os componentes Ratatui também na raiz.
//! Desative as features padrão para selecionar apenas os módulos necessários.

#[cfg(feature = "accessibility")]
pub use rats_widgets_accessibility as accessibility;
pub use rats_widgets_core as core;
#[cfg(feature = "gui")]
pub use rats_widgets_gui as gui;
#[cfg(feature = "layout")]
pub use rats_widgets_layout as layout;
#[cfg(feature = "tui")]
pub use rats_widgets_tui as tui;
#[cfg(feature = "tui")]
pub use rats_widgets_tui::*;
