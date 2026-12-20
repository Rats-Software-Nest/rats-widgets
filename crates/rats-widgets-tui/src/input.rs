//! Tradução da entrada de terminal para os eventos do núcleo.
//!
//! O rats-input entrega o ponteiro em colunas e linhas. O núcleo recebe
//! coordenadas lógicas. [`CellInput`] usa as métricas de célula do layout para
//! converter posições e deslocamentos.

use rats_input::{Event as InputEvent, Mouse};
use rats_widgets_core::{Event, PointerAction, PointerEvent};
use rats_widgets_layout::{CellMetrics, CellPoint, Point, Size};

/// Converte eventos do terminal em eventos do roteador do núcleo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellInput {
    metrics: CellMetrics,
}

impl Default for CellInput {
    /// Uma célula por unidade lógica, com a célula (0, 0) na origem.
    fn default() -> Self {
        Self {
            metrics: unit_metrics(),
        }
    }
}

pub(crate) fn unit_metrics() -> CellMetrics {
    CellMetrics::new(
        Point::new(0.0, 0.0).expect("origem finita"),
        Size::new(1.0, 1.0).expect("célula unitária"),
    )
    .expect("métricas unitárias válidas")
}

impl CellInput {
    /// Usa as métricas fornecidas pelo hospedeiro.
    pub fn new(metrics: CellMetrics) -> Self {
        Self { metrics }
    }

    pub fn metrics(&self) -> CellMetrics {
        self.metrics
    }

    /// Centro lógico de uma célula do terminal.
    ///
    /// O centro evita ambiguidade nas bordas ao comparar com retângulos.
    pub fn cell_center(&self, column: u16, row: u16) -> Option<(f64, f64)> {
        let cell = |column: u16, row: u16| {
            self.metrics.cell_origin(CellPoint {
                column: i32::from(column),
                row: i32::from(row),
            })
        };
        let start = cell(column, row).ok()?;
        let end = cell(column.saturating_add(1), row.saturating_add(1)).ok()?;
        let x = (start.x() + end.x()) / 2.0;
        let y = (start.y() + end.y()) / 2.0;
        (x.is_finite() && y.is_finite()).then_some((x, y))
    }

    /// Traduz um evento. Retorna `None` para eventos tratados pelo hospedeiro,
    /// como redimensionamento, fechamento, arquivos soltos, erros de clipboard
    /// e foco da janela do terminal.
    ///
    /// O foco do terminal não é o foco de um widget. O hospedeiro decide se
    /// deve repassá-lo com [`Event::FocusChanged`].
    pub fn translate<'a>(&self, event: &'a InputEvent) -> Option<Event<'a>> {
        match event {
            InputEvent::Key(chord, state) => Some(Event::Key {
                chord: *chord,
                state: *state,
            }),
            InputEvent::Text(text) => Some(Event::Text(text)),
            InputEvent::Paste(text) => Some(Event::Paste(text)),
            InputEvent::Composition { text, cursor } => Some(Event::Composition {
                text,
                cursor: *cursor,
            }),
            InputEvent::Mouse {
                action,
                column,
                row,
                modifiers,
            } => {
                let (x, y) = self.cell_center(*column, *row)?;
                let action = match *action {
                    Mouse::Press(button) => PointerAction::Press(button),
                    Mouse::Release(button) => PointerAction::Release(button),
                    Mouse::Drag(_) | Mouse::Move => PointerAction::Move,
                    Mouse::Scroll {
                        horizontal,
                        vertical,
                    } => {
                        let (width, height) = self.cell_size()?;
                        PointerAction::Scroll {
                            horizontal: f64::from(horizontal) * width,
                            vertical: f64::from(vertical) * height,
                        }
                    }
                };
                Some(Event::Pointer(PointerEvent {
                    x,
                    y,
                    action,
                    modifiers: *modifiers,
                }))
            }
            InputEvent::Resize { .. }
            | InputEvent::ClipboardError(_)
            | InputEvent::DroppedFile(_)
            | InputEvent::Focus(_)
            | InputEvent::Close => None,
        }
    }

    fn cell_size(&self) -> Option<(f64, f64)> {
        let origin = self.metrics.cell_origin(CellPoint::default()).ok()?;
        let next = self
            .metrics
            .cell_origin(CellPoint { column: 1, row: 1 })
            .ok()?;
        Some((next.x() - origin.x(), next.y() - origin.y()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rats_input::{Button, Chord, Key, KeyState, Modifiers};

    #[test]
    fn keys_and_text_keep_their_payload() {
        let input = CellInput::default();
        let chord = Chord {
            key: Key::Enter,
            modifiers: Modifiers::default(),
        };
        assert_eq!(
            input.translate(&InputEvent::Key(chord, KeyState::Repeat)),
            Some(Event::Key {
                chord,
                state: KeyState::Repeat
            })
        );
        let text = InputEvent::Text("olá".into());
        assert_eq!(input.translate(&text), Some(Event::Text("olá")));
        let paste = InputEvent::Paste("a\nb".into());
        assert_eq!(input.translate(&paste), Some(Event::Paste("a\nb")));
        let composition = InputEvent::Composition {
            text: "ka".into(),
            cursor: Some((0, 2)),
        };
        assert_eq!(
            input.translate(&composition),
            Some(Event::Composition {
                text: "ka",
                cursor: Some((0, 2))
            })
        );
    }

    #[test]
    fn mouse_positions_use_the_cell_center() {
        let metrics = CellMetrics::new(
            Point::new(10.0, 20.0).unwrap(),
            Size::new(8.0, 16.0).unwrap(),
        )
        .unwrap();
        let input = CellInput::new(metrics);
        let shift = Modifiers {
            shift: true,
            ..Modifiers::default()
        };
        let event = InputEvent::Mouse {
            action: Mouse::Press(Button::Left),
            column: 2,
            row: 1,
            modifiers: shift,
        };
        assert_eq!(
            input.translate(&event),
            Some(Event::Pointer(PointerEvent {
                x: 30.0,
                y: 44.0,
                action: PointerAction::Press(Button::Left),
                modifiers: shift,
            }))
        );
        let scroll = InputEvent::Mouse {
            action: Mouse::Scroll {
                horizontal: -1,
                vertical: 3,
            },
            column: 0,
            row: 0,
            modifiers: Modifiers::default(),
        };
        let Some(Event::Pointer(pointer)) = input.translate(&scroll) else {
            panic!("rolagem deveria virar evento de ponteiro");
        };
        assert_eq!(
            pointer.action,
            PointerAction::Scroll {
                horizontal: -8.0,
                vertical: 48.0
            }
        );
    }

    #[test]
    fn drag_becomes_a_move_for_the_captured_widget() {
        let event = InputEvent::Mouse {
            action: Mouse::Drag(Button::Left),
            column: 0,
            row: 0,
            modifiers: Modifiers::default(),
        };
        let Some(Event::Pointer(pointer)) = CellInput::default().translate(&event) else {
            panic!("arraste deveria virar evento de ponteiro");
        };
        assert_eq!(pointer.action, PointerAction::Move);
        assert_eq!((pointer.x, pointer.y), (0.5, 0.5));
    }

    #[test]
    fn host_events_are_not_translated() {
        let input = CellInput::default();
        for event in [
            InputEvent::Resize {
                columns: 80,
                rows: 24,
            },
            InputEvent::Focus(true),
            InputEvent::Close,
            InputEvent::ClipboardError("falha".into()),
            InputEvent::DroppedFile("/tmp/a".into()),
        ] {
            assert_eq!(input.translate(&event), None);
        }
    }
}
