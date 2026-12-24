//! Navegação por linhas compartilhada pelas listas, tabelas e árvores.

use std::collections::BTreeSet;

use crate::{Event, Key, KeyState, Modifiers, PointerAction, PointerButton};

/// Como as linhas podem ser selecionadas.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SelectionMode {
    /// Só o cursor; nenhuma linha fica selecionada.
    None,
    /// No máximo uma linha selecionada.
    #[default]
    Single,
    /// Várias linhas, com Shift para intervalos, Ctrl para alternar e Ctrl+A.
    Multiple,
}

/// Resultado da navegação por linhas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum RowOutcome {
    /// O evento foi consumido sem mudar cursor nem seleção.
    Consumed,
    /// O cursor mudou de linha.
    Moved(usize),
    /// A seleção mudou. O cursor pode ter mudado junto.
    Selection,
    /// Enter na linha do cursor.
    Activated(usize),
    /// Clique no cabeçalho, na coordenada horizontal local.
    HeaderClicked(f64),
}

/// Cursor, deslocamento e seleção de linhas, com virtualização: só a janela
/// `offset..offset + viewport` precisa ser desenhada.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Rows {
    pub len: usize,
    pub cursor: usize,
    pub offset: usize,
    /// Linhas visíveis. Zero quando o hospedeiro ainda não informou o tamanho.
    pub viewport: usize,
    pub mode: SelectionMode,
    pub selected: BTreeSet<usize>,
    anchor: Option<usize>,
    pub row_height: f64,
    /// Linhas lógicas antes da primeira linha de dados, como um cabeçalho.
    pub header: usize,
}

impl Rows {
    pub fn new(len: usize) -> Self {
        Self {
            len,
            cursor: 0,
            offset: 0,
            viewport: 0,
            mode: SelectionMode::Single,
            selected: BTreeSet::new(),
            anchor: None,
            row_height: 1.0,
            header: 0,
        }
    }

    pub fn set_len(&mut self, len: usize) {
        self.len = len;
        self.cursor = self.cursor.min(len.saturating_sub(1));
        self.selected.retain(|&index| index < len);
        if self.anchor.is_some_and(|anchor| anchor >= len) {
            self.anchor = None;
        }
        self.clamp_offset();
    }

    pub fn set_mode(&mut self, mode: SelectionMode) {
        self.mode = mode;
        match mode {
            SelectionMode::None => self.selected.clear(),
            SelectionMode::Single => {
                let first = self.selected.iter().next().copied();
                self.selected.clear();
                self.selected.extend(first);
            }
            SelectionMode::Multiple => {}
        }
    }

    pub fn set_row_height(&mut self, height: f64) {
        if height.is_finite() && height > 0.0 {
            self.row_height = height;
        }
    }

    /// Calcula as linhas visíveis a partir da altura lógica total.
    pub fn set_height(&mut self, height: f64) {
        let rows = if height.is_finite() && height > 0.0 {
            (height / self.row_height).floor() as usize
        } else {
            0
        };
        self.viewport = rows.saturating_sub(self.header);
        self.clamp_offset();
        self.reveal();
    }

    fn max_offset(&self) -> usize {
        if self.viewport == 0 {
            0
        } else {
            self.len.saturating_sub(self.viewport)
        }
    }

    fn clamp_offset(&mut self) {
        self.offset = self.offset.min(self.max_offset());
    }

    /// Ajusta o deslocamento para o cursor ficar visível.
    pub fn reveal(&mut self) {
        if self.viewport == 0 || self.len == 0 {
            self.offset = 0;
            return;
        }
        if self.cursor < self.offset {
            self.offset = self.cursor;
        } else if self.cursor >= self.offset + self.viewport {
            self.offset = self.cursor + 1 - self.viewport;
        }
        self.clamp_offset();
    }

    pub fn set_cursor(&mut self, cursor: usize) {
        if self.len > 0 {
            self.cursor = cursor.min(self.len - 1);
            self.reveal();
        }
    }

    pub fn set_selected(&mut self, rows: impl IntoIterator<Item = usize>) {
        self.selected.clear();
        let rows = rows.into_iter().filter(|&row| row < self.len);
        match self.mode {
            SelectionMode::None => {}
            SelectionMode::Single => self.selected.extend(rows.take(1)),
            SelectionMode::Multiple => self.selected.extend(rows),
        }
    }

    fn page(&self) -> usize {
        self.viewport.max(1)
    }

    /// Move o cursor. Com `extend` no modo múltiplo, seleciona o intervalo a partir da âncora.
    fn go(&mut self, target: usize, extend: bool) -> RowOutcome {
        let previous = self.cursor;
        self.cursor = target.min(self.len - 1);
        self.reveal();
        if extend && self.mode == SelectionMode::Multiple {
            let anchor = *self.anchor.get_or_insert(previous);
            let (start, end) = (anchor.min(self.cursor), anchor.max(self.cursor));
            self.selected = (start..=end).collect();
            return RowOutcome::Selection;
        }
        self.anchor = None;
        if self.cursor == previous {
            RowOutcome::Consumed
        } else {
            RowOutcome::Moved(self.cursor)
        }
    }

    /// Seleciona a linha do cursor (modo único) ou a alterna (modo múltiplo).
    pub fn toggle(&mut self) -> RowOutcome {
        let row = self.cursor;
        self.anchor = Some(row);
        match self.mode {
            SelectionMode::None => RowOutcome::Consumed,
            SelectionMode::Single => {
                if self.selected.len() == 1 && self.selected.contains(&row) {
                    return RowOutcome::Consumed;
                }
                self.selected.clear();
                self.selected.insert(row);
                RowOutcome::Selection
            }
            SelectionMode::Multiple => {
                if !self.selected.remove(&row) {
                    self.selected.insert(row);
                }
                RowOutcome::Selection
            }
        }
    }

    fn select_only(&mut self, row: usize) -> RowOutcome {
        let moved = self.cursor != row;
        self.cursor = row;
        self.anchor = Some(row);
        self.reveal();
        if self.mode == SelectionMode::None {
            return if moved {
                RowOutcome::Moved(row)
            } else {
                RowOutcome::Consumed
            };
        }
        if self.selected.len() == 1 && self.selected.contains(&row) {
            return if moved {
                RowOutcome::Moved(row)
            } else {
                RowOutcome::Consumed
            };
        }
        self.selected.clear();
        self.selected.insert(row);
        RowOutcome::Selection
    }

    /// Trata teclas de navegação, cliques e rolagem. Retorna `None` para
    /// eventos que não pertencem às linhas.
    pub fn handle(&mut self, event: &Event<'_>) -> Option<RowOutcome> {
        if self.len == 0 {
            return None;
        }
        match *event {
            Event::Key {
                chord,
                state: KeyState::Press | KeyState::Repeat,
            } => self.key(chord.key, chord.modifiers),
            Event::Pointer(pointer) => match pointer.action {
                PointerAction::Press(PointerButton::Left) => {
                    let line = (pointer.y / self.row_height).floor();
                    if line < self.header as f64 {
                        return Some(RowOutcome::HeaderClicked(pointer.x));
                    }
                    let row = self.offset + (line as usize - self.header);
                    if row >= self.len || (self.viewport > 0 && row >= self.offset + self.viewport)
                    {
                        return Some(RowOutcome::Consumed);
                    }
                    let modifiers = pointer.modifiers;
                    Some(match self.mode {
                        SelectionMode::Multiple if modifiers.shift => self.go(row, true),
                        SelectionMode::Multiple if modifiers.control => {
                            self.cursor = row;
                            self.toggle()
                        }
                        _ => self.select_only(row),
                    })
                }
                PointerAction::Scroll { vertical, .. } if vertical != 0.0 => {
                    let lines = (vertical / self.row_height).round() as isize;
                    let lines = if lines == 0 {
                        vertical.signum() as isize
                    } else {
                        lines
                    };
                    let target = self
                        .offset
                        .saturating_add_signed(lines)
                        .min(self.max_offset());
                    if target == self.offset {
                        return None;
                    }
                    self.offset = target;
                    Some(RowOutcome::Consumed)
                }
                _ => None,
            },
            _ => None,
        }
    }

    fn key(&mut self, key: Key, modifiers: Modifiers) -> Option<RowOutcome> {
        if modifiers.alt || modifiers.super_key {
            return None;
        }
        let extend = modifiers.shift;
        if modifiers.control {
            return match key {
                Key::Char('a') | Key::Char('A') if self.mode == SelectionMode::Multiple => {
                    self.selected = (0..self.len).collect();
                    Some(RowOutcome::Selection)
                }
                _ => None,
            };
        }
        let last = self.len - 1;
        let target = match key {
            Key::Up => self.cursor.saturating_sub(1),
            Key::Down => (self.cursor + 1).min(last),
            Key::PageUp => self.cursor.saturating_sub(self.page()),
            Key::PageDown => (self.cursor + self.page()).min(last),
            Key::Home => 0,
            Key::End => last,
            Key::Char(' ') if !extend => return Some(self.toggle()),
            Key::Enter if !extend => return Some(RowOutcome::Activated(self.cursor)),
            _ => return None,
        };
        Some(self.go(target, extend))
    }
}

/// Janela visível e seleção, entregue aos renderizadores.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RowsView<'a> {
    pub len: usize,
    pub cursor: usize,
    /// Primeira linha visível.
    pub offset: usize,
    /// Linhas visíveis informadas pelo hospedeiro; zero quando desconhecido.
    pub viewport: usize,
    pub selected: &'a BTreeSet<usize>,
}

impl RowsView<'_> {
    pub fn is_selected(&self, row: usize) -> bool {
        self.selected.contains(&row)
    }

    /// Linhas a desenhar em uma área com `rows` linhas.
    pub fn visible(&self, rows: usize) -> std::ops::Range<usize> {
        let start = self.offset.min(self.len);
        start..(start + rows).min(self.len)
    }
}

impl Rows {
    pub fn view(&self) -> RowsView<'_> {
        RowsView {
            len: self.len,
            cursor: self.cursor.min(self.len.saturating_sub(1)),
            offset: self.offset,
            viewport: self.viewport,
            selected: &self.selected,
        }
    }
}
