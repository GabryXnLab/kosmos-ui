use std::rc::Rc;

use gpui_kit::component::input::{Input, InputEvent};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::cell_grid_logic::{apply_completion, completions, move_selection, step_pick};
use super::field::InputState;
use super::{OverlayCard, tooltip};
use crate::inspect::{Inspect, Probe, Role};
use crate::{Kosmos, TypeStyled};

/// Suggerimenti di completamento mostrati al più.
const SUGGEST_LIMIT: usize = 6;

type OnCommit = Rc<dyn Fn(usize, usize, SharedString, &mut Window, &mut App)>;

/// Colonna di una [`CellGrid`]: titolo, larghezza fissa opzionale (in unità di 4 px; senza, si divide lo spazio) e
/// allineamento a destra per i numeri.
#[derive(Clone)]
pub struct GridColumn {
    title: SharedString,
    width: Option<f32>,
    numeric: bool,
}

impl GridColumn {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self { title: title.into(), width: None, numeric: false }
    }

    /// Larghezza fissa in unità di 4 px.
    pub fn width(mut self, units: f32) -> Self {
        self.width = Some(units);
        self
    }

    /// Testo a destra, in monospazio con cifre tabulari.
    pub fn numeric(mut self) -> Self {
        self.numeric = true;
        self
    }
}

/// Cella: testo mostrato, testo in modifica (di default lo stesso: una formula si mostra col suo valore e si modifica
/// come formula) ed eventuale errore, il cui suggerimento sta nel tooltip.
#[derive(Clone)]
pub struct GridCell {
    shown: SharedString,
    edit: Option<SharedString>,
    error: Option<SharedString>,
}

impl GridCell {
    pub fn new(shown: impl Into<SharedString>) -> Self {
        Self { shown: shown.into(), edit: None, error: None }
    }

    /// Testo che si trova nel campo quando la cella entra in modifica (es. la formula).
    pub fn edit(mut self, text: impl Into<SharedString>) -> Self {
        self.edit = Some(text.into());
        self
    }

    /// Cella in errore: `shown` è il codice o il testo breve, `hint` il suggerimento nel tooltip.
    pub fn error(mut self, hint: impl Into<SharedString>) -> Self {
        self.error = Some(hint.into());
        self
    }

    fn edit_text(&self) -> SharedString {
        self.edit.clone().unwrap_or_else(|| self.shown.clone())
    }
}

impl From<&str> for GridCell {
    fn from(s: &str) -> Self {
        Self::new(s.to_owned())
    }
}

/// Riga di una [`CellGrid`]: celle modificabili e, sotto, righe derivate in sola lettura (attenuate, senza numero di
/// riga, non selezionabili), ciascuna con un testo per colonna.
#[derive(Clone)]
pub struct GridRow {
    cells: Vec<GridCell>,
    derived: Vec<Vec<SharedString>>,
}

impl GridRow {
    pub fn new(cells: impl IntoIterator<Item = impl Into<GridCell>>) -> Self {
        Self { cells: cells.into_iter().map(Into::into).collect(), derived: Vec::new() }
    }

    /// Riga derivata in sola lettura sotto questa; ripetibile.
    pub fn derived(mut self, texts: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.derived.push(texts.into_iter().map(Into::into).collect());
        self
    }
}

/// Griglia a celle modificabili: intestazione, numero di riga, selezione da tastiera (frecce, Tab, Home/End), modifica con
/// Invio, F2, doppio clic o digitando; Invio conferma e scende, Tab conferma e va a destra, Esc annulla. `on_commit(riga, colonna,
/// testo)` riceve il testo confermato (indici delle sole righe modificabili); la griglia non cambia i dati: l'app li
/// ricalcola e li rida con [`CellGrid::set_rows`]. Con [`CellGrid::set_completions`] il nome di funzione che si sta
/// scrivendo si completa con ↑/↓ e Tab/Invio. Entità con stato: `cx.new(|cx| CellGrid::new(window, cx))`.
pub struct CellGrid {
    columns: Vec<GridColumn>,
    rows: Vec<GridRow>,
    names: Vec<SharedString>,
    sel: (usize, usize),
    editing: bool,
    pick: usize,
    input: Entity<InputState>,
    focus: FocusHandle,
    on_commit: Option<OnCommit>,
    _sub: Subscription,
}

impl CellGrid {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx));
        let _sub = cx.subscribe_in(&input, window, |this, _, ev: &InputEvent, _, cx| {
            if matches!(ev, InputEvent::Change) {
                this.pick = 0;
                cx.notify();
            }
        });
        Self { columns: Vec::new(), rows: Vec::new(), names: Vec::new(), sel: (0, 0), editing: false, pick: 0, input, focus: cx.focus_handle(), on_commit: None, _sub }
    }

    pub fn set_columns(&mut self, columns: impl IntoIterator<Item = GridColumn>, cx: &mut Context<Self>) {
        self.columns = columns.into_iter().collect();
        self.clamp_selection();
        cx.notify();
    }

    /// Dati correnti: la selezione resta se esiste ancora.
    pub fn set_rows(&mut self, rows: impl IntoIterator<Item = GridRow>, cx: &mut Context<Self>) {
        self.rows = rows.into_iter().collect();
        self.clamp_selection();
        cx.notify();
    }

    /// Selezione dentro i dati di adesso; se la cella in modifica non c'è più la modifica si annulla.
    fn clamp_selection(&mut self) {
        let sel = (self.sel.0.min(self.rows.len().saturating_sub(1)), self.sel.1.min(self.columns.len().saturating_sub(1)));
        self.editing &= sel == self.sel && self.cell(sel).is_some();
        self.sel = sel;
    }

    /// `on_commit` a griglia libera: l'app le ridà le righe da lì dentro.
    fn emit_commit(&self, text: SharedString, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(f) = self.on_commit.clone() {
            let (r, c) = self.sel;
            window.defer(cx, move |w, cx| f(r, c, text, w, cx));
        }
    }

    /// Nomi offerti dal completamento (es. funzioni): l'app li dà, la griglia non ne conosce nessuno.
    pub fn set_completions(&mut self, names: impl IntoIterator<Item = impl Into<SharedString>>, cx: &mut Context<Self>) {
        self.names = names.into_iter().map(Into::into).collect();
        cx.notify();
    }

    /// Chiamata quando un testo viene confermato: `(riga, colonna, testo)`.
    pub fn on_commit(&mut self, f: impl Fn(usize, usize, SharedString, &mut Window, &mut App) + 'static) {
        self.on_commit = Some(Rc::new(f));
    }

    /// Cella selezionata `(riga, colonna)`.
    pub fn selected(&self) -> (usize, usize) {
        self.sel
    }

    #[cfg(test)]
    pub(super) fn focus_for_test(&self) -> FocusHandle {
        self.focus.clone()
    }

    pub fn is_editing(&self) -> bool {
        self.editing
    }

    pub fn select(&mut self, row: usize, col: usize, cx: &mut Context<Self>) {
        self.sel = (row.min(self.rows.len().saturating_sub(1)), col.min(self.columns.len().saturating_sub(1)));
        cx.notify();
    }

    fn cell(&self, (r, c): (usize, usize)) -> Option<&GridCell> {
        self.rows.get(r).and_then(|row| row.cells.get(c))
    }

    fn begin_edit(&mut self, typed: Option<&str>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(cell) = self.cell(self.sel) else { return };
        let text = typed.map_or_else(|| cell.edit_text(), |t| t.to_owned().into());
        self.editing = true;
        self.pick = 0;
        self.input.update(cx, |i, cx| {
            i.set_value(text.to_string(), window, cx);
            i.focus(window, cx);
        });
        cx.notify();
    }

    fn end_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.editing = false;
        self.focus.focus(window, cx);
        cx.notify();
    }

    /// Conferma il testo se è cambiato e torna alla selezione; `true` se c'era una modifica in corso.
    fn commit(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.editing {
            return false;
        }
        let text = self.input.read(cx).value();
        let changed = self.cell(self.sel).is_some_and(|c| c.edit_text() != text);
        self.end_edit(window, cx);
        if changed {
            self.emit_commit(text, window, cx);
        }
        true
    }

    fn suggestions(&self, cx: &App) -> Vec<SharedString> {
        if !self.editing {
            return Vec::new();
        }
        completions(&self.names, &self.input.read(cx).value(), SUGGEST_LIMIT).into_iter().cloned().collect()
    }

    fn accept(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        let text = apply_completion(&self.input.read(cx).value(), name);
        self.input.update(cx, |i, cx| i.set_value(text, window, cx));
    }

    fn mv(&mut self, key: &str, shift: bool, cx: &mut Context<Self>) {
        self.sel = move_selection(self.sel, key, shift, self.rows.len(), self.columns.len());
        cx.notify();
    }

    /// Tasti durante la modifica (fase di cattura: prima del campo); `true` se consumati.
    fn edit_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let key = ev.keystroke.key.as_str();
        let shift = ev.keystroke.modifiers.shift;
        let sugg = self.suggestions(cx);
        let chosen = sugg.get(self.pick).cloned();
        match key {
            "escape" => self.end_edit(window, cx),
            "up" | "down" if !sugg.is_empty() => {
                self.pick = step_pick(self.pick, sugg.len(), if key == "down" { 1 } else { -1 });
                cx.notify();
            }
            "enter" | "tab" if chosen.is_some() => self.accept(&chosen.unwrap_or_default(), window, cx),
            "enter" | "tab" => {
                self.commit(window, cx);
                self.mv(key, shift, cx);
            }
            _ => return false,
        }
        true
    }

    /// Tasti con la selezione (griglia con il focus).
    fn select_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let (key, m) = (ev.keystroke.key.as_str(), ev.keystroke.modifiers);
        match key {
            "up" | "down" | "left" | "right" | "tab" | "home" | "end" => self.mv(key, m.shift, cx),
            "enter" | "f2" => self.begin_edit(None, window, cx),
            "delete" | "backspace" => {
                if self.cell(self.sel).is_some() {
                    self.emit_commit(SharedString::default(), window, cx);
                }
            }
            _ => match ev.keystroke.key_char.as_deref() {
                Some(ch) if !m.control && !m.platform && !m.alt && !ch.chars().all(char::is_control) => self.begin_edit(Some(ch), window, cx),
                _ => return,
            },
        }
        cx.stop_propagation();
    }
}

impl Render for CellGrid {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, sp) = (*k.palette(), k.theme.shape, k.theme.space);
        let me = cx.entity();
        // Modifica annullata perché la cella è sparita: la tastiera torna alla griglia.
        if !self.editing && self.input.read(cx).focus_handle(cx).is_focused(window) {
            self.focus.focus(window, cx);
        }
        let focused = self.focus.contains_focused(window, cx);
        let sugg = self.suggestions(cx);
        let table_label = crate::Labels::get(cx).chart.table.clone();
        let row_w = sp.s10;
        let ncols = self.columns.len();
        let slot = |d: Div, col: &GridColumn| match col.width {
            Some(u) => d.flex_none().w(sp.s1 * u),
            None => d.flex_1().min_w(sp.s12 * 2.),
        };
        let cell_base = |col: &GridColumn| {
            slot(div().relative().flex().items_center().min_w_0().h_full().px(sp.s3).border_r_1().border_color(p.line), col)
                .when(col.numeric, |d| d.justify_end())
        };
        let header = div()
            .flex()
            .flex_none()
            .h(s.control_h)
            .bg(p.raised)
            .border_b_1()
            .border_color(p.line_strong)
            .type_style(k.theme.type_scale.eyebrow, None)
            .text_color(p.fg2)
            .child(div().flex_none().w(row_w).border_r_1().border_color(p.line))
            .children(self.columns.iter().map(|c| cell_base(c).truncate().child(crate::inspect::text(c.title.clone()))));
        let mut body = Vec::new();
        for (r, row) in self.rows.iter().enumerate() {
            let cells = (0..ncols).map(|c| {
                let col = &self.columns[c];
                let cell = row.cells.get(c);
                let (is_sel, is_edit) = (self.sel == (r, c), self.sel == (r, c) && self.editing);
                let err = cell.and_then(|x| x.error.clone());
                let this = me.clone();
                let base = cell_base(col)
                    .id(("kosmos-cell", r * ncols + c))
                    .cursor_default()
                    .type_style(k.theme.type_scale.body, None)
                    .text_color(p.fg)
                    .when(col.numeric, |d| d.font_family(k.theme.fonts.mono))
                    .when(err.is_some(), |d| d.bg(p.soft_of(p.err, p.surface)).text_color(p.err).child(div().absolute().left_0().top_0().bottom_0().w(s.stroke * 2.).bg(p.err)))
                    .when(is_sel, |d| d.border_1().border_color(p.accent))
                    .when(is_edit, |d| d.bg(p.bg))
                    .on_mouse_down(MouseButton::Left, move |e, window, cx| {
                        this.update(cx, |g, cx| {
                            if g.sel != (r, c) {
                                g.commit(window, cx);
                            }
                            g.select(r, c, cx);
                            if e.click_count >= 2 {
                                g.begin_edit(None, window, cx);
                            } else if !g.editing {
                                g.focus.focus(window, cx);
                            }
                        });
                    });
                if is_edit {
                    let popup = (!sugg.is_empty()).then(|| {
                        let rows = sugg.iter().enumerate().map(|(i, n)| {
                            div().px(sp.s2).h(s.control_h_sm).flex().items_center().rounded(s.control_radius()).type_style(k.theme.type_scale.small, None).font_family(k.theme.fonts.mono)
                                .text_color(p.fg).when(i == self.pick, |d| d.bg(p.hover)).child(n.clone())
                        });
                        deferred(div().absolute().top_full().left_0().mt(sp.s1).min_w(s.rail_w).child(OverlayCard::new().compact().child(div().flex().flex_col().gap(sp.s0_5).children(rows)))).with_priority(1)
                    });
                    return base.child(div().w_full().child(Input::new(&self.input).appearance(false))).children(popup).into_any_element();
                }
                let shown = cell.map(|x| x.shown.clone()).unwrap_or_default();
                let el = base.child(div().truncate().child(crate::inspect::text(shown)));
                match err {
                    Some(hint) => el.tooltip_show_delay(k.theme.motion.hover_open).tooltip(tooltip(hint, None)).into_any_element(),
                    None => el.into_any_element(),
                }
            });
            body.push(
                div().flex().flex_none().h(s.control_h).border_b_1().border_color(p.line)
                    .child(div().flex().flex_none().items_center().justify_center().w(row_w).bg(p.raised).border_r_1().border_color(p.line).type_style(k.theme.type_scale.small, None).text_color(p.fg3).child((r + 1).to_string()))
                    .children(cells)
                    .into_any_element(),
            );
            for texts in &row.derived {
                body.push(
                    div().flex().flex_none().h(s.control_h_sm).bg(p.raised).border_b_1().border_color(p.line).relative()
                        .child(div().absolute().left_0().top_0().bottom_0().w(s.stroke * 2.).bg(p.info))
                        .child(div().flex_none().w(row_w))
                        .children(self.columns.iter().enumerate().map(|(c, col)| {
                            cell_base(col).type_style(k.theme.type_scale.small, None).text_color(p.fg2).when(col.numeric, |d| d.font_family(k.theme.fonts.mono)).child(div().truncate().child(crate::inspect::text(texts.get(c).cloned().unwrap_or_default())))
                        }))
                        .into_any_element(),
                );
            }
        }
        let this = me.clone();
        div()
            .id("kosmos-cell-grid")
            .track_focus(&self.focus)
            .flex()
            .flex_col()
            .w_full()
            .overflow_hidden()
            .rounded(s.r_lg)
            .border_1()
            .border_color(if focused { p.accent } else { p.line_strong })
            .bg(p.surface)
            .probe(|| Probe::new(Role::Table).text(crate::labels::fill(&table_label, "n", self.rows.len())).interactive(true).focusable(true).focused(focused))
            .capture_key_down(move |e: &KeyDownEvent, window, cx| {
                if this.update(cx, |g, cx| g.editing && g.edit_key(e, window, cx)) {
                    cx.stop_propagation();
                }
            })
            .on_key_down(cx.listener(|g, e: &KeyDownEvent, window, cx| {
                if !g.editing {
                    g.select_key(e, window, cx);
                }
            }))
            .child(header)
            .children(body)
    }
}
