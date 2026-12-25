//! Colonne dell'elenco di [`MasterDetail`](super::MasterDetail): celle, piano di larghezze (funzione pura) e
//! intestazione allineata alle celle con lo stesso piano.

use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::master_detail::ListItem;
use super::master_detail_tree::TreeRow;
use crate::TypeStyled;
use crate::data::{Cell, Column, ColumnKind, format_number_in};
use crate::labels::Labels;
use crate::{IconName, Kosmos, StatusDot, Tone, icon, tooltip};

type ElementFn = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// Cella di colonna.
#[derive(Clone)]
pub enum ListCell {
    /// Testo, numero, stato o vuoto: lo stesso [`Cell`] delle tabelle.
    Data(Cell),
    /// Contenuto dell'app (icona + nome, barra di carico…), disegnato a ogni fotogramma.
    Element(ElementFn),
    /// Cella dati con un tooltip suo al posto di quello predefinito (vedi [`ListCell::detail`]).
    Described(Cell, SharedString),
}

impl std::fmt::Debug for ListCell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Data(c) => c.fmt(f),
            Self::Element(_) => f.write_str(std::any::type_name::<ElementFn>()),
            Self::Described(c, _) => c.fmt(f),
        }
    }
}

impl ListCell {
    /// Testo: ellissi e, se non ci sta, tooltip col testo intero.
    pub fn text(s: impl Into<SharedString>) -> Self {
        Self::Data(Cell::text(s))
    }

    /// Numero in mono, allineato come la colonna; `None` = valore ignoto, «—» in `fg3`.
    pub fn number(value: impl Into<Option<f64>>) -> Self {
        Self::Data(Cell::Number { value: value.into(), unit: None })
    }

    /// Numero con unità (`«%»`, `«MB»`).
    pub fn number_unit(value: impl Into<Option<f64>>, unit: impl Into<SharedString>) -> Self {
        Self::Data(Cell::Number { value: value.into(), unit: Some(unit.into()) })
    }

    /// Stato con etichetta: punto del tono e testo (`StatusDot`); `Tone::Unknown` resta `fg3`.
    pub fn status(label: impl Into<SharedString>, tone: Tone) -> Self {
        Self::Data(Cell::Status(tone, label.into()))
    }

    /// Tooltip della cella, separato dall'etichetta (per `status`: perché è in quello stato, da quando). Non vale per
    /// `element`, che disegna e annuncia da sé.
    pub fn detail(self, text: impl Into<SharedString>) -> Self {
        match self {
            Self::Data(c) | Self::Described(c, _) => Self::Described(c, text.into()),
            e => e,
        }
    }

    /// Testo del tooltip di una cella dati: quello dato con `detail`, altrimenti l'etichetta o il testo.
    pub(crate) fn tip(&self) -> Option<SharedString> {
        match self {
            Self::Described(_, t) => Some(t.clone()),
            Self::Data(Cell::Text(t)) | Self::Data(Cell::Status(_, t)) => Some(t.clone()),
            _ => None,
        }
    }

    /// Cella vuota.
    pub fn empty() -> Self {
        Self::Data(Cell::Empty)
    }

    /// Contenuto disegnato dall'app.
    pub fn element(f: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        Self::Element(Rc::new(f))
    }
}

/// Testo del tooltip di una cella, nessuno mentre su quella riga è aperto il menu del tasto destro (resterebbe sopra il menu).
fn tip_text(cell: &ListCell, menu_open: bool) -> Option<SharedString> {
    cell.tip().filter(|_| !menu_open)
}

/// Dati di una colonna per il piano, in px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ColSpec {
    pub width: f32,
    pub min: f32,
    pub grow: bool,
    pub priority: u8,
}

impl From<&Column> for ColSpec {
    fn from(c: &Column) -> Self {
        let width = f32::from(c.width);
        Self { width, min: c.min.map_or(width, f32::from), grow: c.grow, priority: c.priority }
    }
}

/// Larghezze delle colonne (`None` = nascosta) in `avail` px con `gap` fra una colonna e l'altra.
///
/// Ogni colonna parte dal suo minimo (`grow`: `min`; le altre: `min` o `width`); se i minimi non ci stanno si
/// nasconde la colonna di priorità più bassa (a parità la più a destra; la prima e quelle a `u8::MAX` mai). Lo spazio
/// che avanza porta le colonne fisse alla loro `width` e il resto si divide fra le `grow`.
pub(crate) fn column_plan(avail: f32, gap: f32, cols: &[ColSpec]) -> Vec<Option<f32>> {
    let base = |c: &ColSpec| if c.grow { c.min } else { c.min.min(c.width) };
    let mut shown = vec![true; cols.len()];
    let need = |shown: &[bool]| {
        let n = shown.iter().filter(|&&s| s).count();
        cols.iter().zip(shown).filter(|(_, s)| **s).map(|(c, _)| base(c)).sum::<f32>() + gap * n.saturating_sub(1) as f32
    };
    while need(&shown) > avail {
        let victim = (1..cols.len()).filter(|&i| shown[i] && cols[i].priority < u8::MAX).min_by_key(|&i| (cols[i].priority, std::cmp::Reverse(i)));
        match victim {
            Some(i) => shown[i] = false,
            None => break,
        }
    }
    let mut extra = (avail - need(&shown)).max(0.);
    let mut out: Vec<Option<f32>> = cols.iter().zip(&shown).map(|(c, s)| s.then(|| base(c))).collect();
    for (c, w) in cols.iter().zip(out.iter_mut()) {
        if let (false, Some(w)) = (c.grow, w) {
            let add = extra.min(c.width - *w).max(0.);
            *w += add;
            extra -= add;
        }
    }
    let grows = cols.iter().zip(&out).filter(|(c, w)| c.grow && w.is_some()).count();
    for (c, w) in cols.iter().zip(out.iter_mut()) {
        if let (true, Some(w)) = (c.grow, w) {
            *w += extra / grows as f32;
        }
    }
    out
}

/// Colonne e larghezze di questo fotogramma, per intestazione e righe.
pub(super) struct ColsCtx {
    pub cols: Vec<Column>,
    pub widths: Vec<Option<Pixels>>,
}

impl ColsCtx {
    /// `avail`: larghezza per le colonne, già tolti i margini della riga e lo slot delle azioni.
    pub fn new(cols: &[Column], avail: Pixels, gap: Pixels, sp: &crate::Space) -> Self {
        let cols: Vec<Column> = cols.iter().cloned().map(|c| c.resolved(sp)).collect();
        let specs: Vec<ColSpec> = cols.iter().map(ColSpec::from).collect();
        let widths = column_plan(f32::from(avail), f32::from(gap), &specs).into_iter().map(|w| w.map(px)).collect();
        Self { cols, widths }
    }

    /// Colonne visibili con la loro larghezza.
    fn visible(&self) -> impl Iterator<Item = (usize, &Column, Pixels)> {
        self.cols.iter().enumerate().filter_map(|(i, c)| self.widths[i].map(|w| (i, c, w)))
    }
}

fn aligned(d: Div, align: TextAlign) -> Div {
    match align {
        TextAlign::Left => d.justify_start(),
        TextAlign::Center => d.justify_center(),
        TextAlign::Right => d.justify_end(),
    }
}

/// Intestazione: stesso margine, stessi vuoti e stesse larghezze delle righe; `actions_w` = spazio dello slot a destra.
pub(super) fn header(ctx: &ColsCtx, actions_w: Pixels, cx: &App) -> Div {
    let k = *Kosmos::get(cx);
    let (sp, p) = (k.theme.space, *k.palette());
    let cells = ctx.visible().map(|(_, c, w)| {
        aligned(div().flex().items_center().flex_none().w(w).min_w_0().overflow_hidden().whitespace_nowrap().text_ellipsis(), c.align).child(crate::inspect::text(c.title.clone()))
    });
    div()
        .flex()
        .items_center()
        .gap(sp.s3)
        .px(sp.s3)
        .py(sp.s1_5)
        .border_b(k.theme.shape.hairline)
        .border_color(p.line)
        .type_style(k.theme.type_scale.eyebrow, None)
        .text_color(p.fg3)
        .children(cells)
        .when(f32::from(actions_w) > 0., |d| d.child(div().flex_none().w(actions_w)))
}

/// Le celle di una riga, nelle colonne visibili. Rientro, chevron e icona stanno solo nella prima colonna.
pub(super) fn row_cells(it: &ListItem, ctx: &ColsCtx, row: &TreeRow, (on, menu_open): (bool, bool), id: &str, window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
    let k = *Kosmos::get(cx);
    let sp = k.theme.space;
    let decimal = Labels::get(cx).decimal;
    let mut out = Vec::new();
    let widths: Vec<(usize, Column, Pixels)> = ctx.visible().map(|(i, c, w)| (i, c.clone(), w)).collect();
    for (i, col, w) in widths {
        let fallback = (i == 0).then(|| ListCell::text(it.title.clone()));
        let cell = it.cells.get(i).cloned().or(fallback).unwrap_or_else(ListCell::empty);
        let body = cell_body(&cell, &col, it.folder && i == 0, menu_open, &k, decimal, (id, i), window, cx);
        let mut d = aligned(div().flex().items_center().flex_none().w(w).min_w_0().overflow_hidden(), col.align);
        if i == 0 {
            let lead = icon_lead(it, row.open, on, &k);
            d = d.gap(sp.s2).pl(sp.s5 * f32::from(row.depth)).children(lead).child(div().flex_1().min_w_0().child(body));
        } else {
            d = d.child(body);
        }
        out.push(d.into_any_element());
    }
    out
}

/// Chevron di cartella e icona della voce.
fn icon_lead(it: &ListItem, open: Option<bool>, on: bool, k: &Kosmos) -> Vec<AnyElement> {
    let (p, s) = (*k.palette(), k.theme.shape);
    let mut v = Vec::new();
    if let Some(o) = open {
        v.push(icon(if o { IconName::ChevronDown } else { IconName::ChevronRight }).size(s.icon_xs).color(p.fg3).into_any_element());
    }
    let name = if it.folder { Some(if open == Some(true) { IconName::FolderOpen } else { IconName::Folder }) } else { it.icon };
    v.extend(name.map(|n| icon(n).color(it.folder_ink(&p, if on && !it.folder { p.accent } else { p.fg3 })).into_any_element()));
    v
}

#[allow(clippy::too_many_arguments)]
fn cell_body(cell: &ListCell, col: &Column, bold: bool, menu_open: bool, k: &Kosmos, decimal: char, id: (&str, usize), window: &mut Window, cx: &mut App) -> AnyElement {
    let p = *k.palette();
    let mono = k.theme.fonts.mono;
    let base = || div().min_w_0().overflow_hidden().whitespace_nowrap().text_ellipsis();
    let id = ElementId::NamedChild(Arc::new(ElementId::Name(SharedString::from(id.0.to_owned()))), SharedString::from(format!("c{}", id.1)));
    let tip_on = |d: gpui_kit::Stateful<Div>, text: SharedString| d.tooltip_show_delay(k.theme.motion.hover_open).tooltip(tooltip(text, None));
    let text = cell.tip();
    let shown = tip_text(cell, menu_open).is_some() || text.is_none();
    let tip = |d: gpui_kit::Stateful<Div>, text: SharedString| if shown { tip_on(d, text) } else { d };
    let cell = match cell {
        ListCell::Described(c, _) => &ListCell::Data(c.clone()),
        c => c,
    };
    match cell {
        ListCell::Element(f) => f(window, cx),
        ListCell::Described(..) => div().into_any_element(),
        ListCell::Data(Cell::Text(t)) => {
            let d = base().id(id).type_style(k.theme.type_scale.body, None).text_color(p.fg).when(bold, |d| d.font_weight(FontWeight::MEDIUM)).child(t.clone());
            tip(d, text.unwrap_or_else(|| t.clone())).into_any_element()
        }
        ListCell::Data(Cell::Number { value: Some(v), unit }) if v.is_finite() => {
            let decimals = if let ColumnKind::Number { decimals } = col.kind { decimals } else { 3 };
            let t = SharedString::from(format_number_in(*v, decimals, unit.as_deref(), decimal));
            base().type_style(k.theme.type_scale.small, None).font_family(mono).text_color(p.fg2).child(t).into_any_element()
        }
        ListCell::Data(Cell::Number { .. }) => base().type_style(k.theme.type_scale.small, None).font_family(mono).text_color(p.fg3).child("—").into_any_element(),
        ListCell::Data(Cell::Status(tone, label)) => tip(base().id(id).child(StatusDot::new(label.clone(), *tone)), text.unwrap_or_else(|| label.clone())).into_any_element(),
        ListCell::Data(Cell::Empty) => div().into_any_element(),
    }
}

/// Larghezza riservata alle azioni di riga: la stessa per tutte le righe, dalla più larga vista nel fotogramma
/// precedente (o fissata dall'app), letta dall'intestazione.
#[derive(Clone, Default)]
pub(super) struct ActionsWidth {
    reserved: Rc<std::cell::Cell<f32>>,
    seen: Rc<std::cell::Cell<f32>>,
}

impl ActionsWidth {
    /// Inizio di un fotogramma: la riserva segue la riga più larga del precedente (anche se si restringe).
    pub fn begin_frame(&self, fixed: Option<Pixels>) -> Pixels {
        let seen = self.seen.replace(0.);
        match fixed {
            Some(w) => self.reserved.set(f32::from(w)),
            None if seen > 0. => self.reserved.set(seen),
            None => {}
        }
        px(self.reserved.get())
    }
}

/// Slot delle azioni di riga: occupa sempre il suo posto, largo quanto la riserva comune (le celle e le azioni di righe
/// diverse restano allineate), si vede al passaggio, sulla riga selezionata e sul fuoco; il clic non arriva alla riga.
/// Il contenuto misura la sua larghezza naturale e la propone alla riserva (`fixed`: l'app l'ha fissata, non si misura).
pub(super) fn actions_slot(content: AnyElement, shown: f32, width: ActionsWidth, fixed: bool, gap: Pixels) -> Div {
    let reserved = px(width.reserved.get());
    let measure = (!fixed).then(|| {
        canvas(
            move |b, window, _| {
                let w = f32::from(b.size.width);
                if w > width.seen.get() {
                    width.seen.set(w);
                }
                if width.seen.get() > width.reserved.get() + 0.5 {
                    width.reserved.set(width.seen.get());
                    window.refresh();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full()
    });
    div()
        .flex_none()
        .when(reserved > Pixels::ZERO, |d| d.w(reserved))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(div().relative().flex().items_center().gap(gap).opacity(shown).children(measure).child(content))
}

#[cfg(test)]
mod tests {
    use super::{ColSpec, ListCell, column_plan};
    use crate::Tone;

    #[test]
    fn the_tooltip_follows_the_cell_text_until_a_menu_is_open() {
        assert_eq!(ListCell::text("Alfa").tip().as_deref(), Some("Alfa"));
        assert_eq!(super::tip_text(&ListCell::text("Alfa"), true), None);
        assert_eq!(super::tip_text(&ListCell::text("Alfa"), false).as_deref(), Some("Alfa"));
    }

    #[test]
    fn the_status_tooltip_is_the_detail_when_given_else_the_label() {
        assert_eq!(ListCell::status("Irraggiungibile", Tone::Err).tip().as_deref(), Some("Irraggiungibile"));
        let c = ListCell::status("Irraggiungibile", Tone::Err).detail("Nessuna risposta da 12 min");
        assert_eq!(c.tip().as_deref(), Some("Nessuna risposta da 12 min"));
        assert_eq!(ListCell::text("Alfa").detail("Nota").detail("Altra").tip().as_deref(), Some("Altra"));
    }

    fn c(width: f32, min: f32, grow: bool, priority: u8) -> ColSpec {
        ColSpec { width, min, grow, priority }
    }

    fn riftgate() -> Vec<ColSpec> {
        let m = u8::MAX;
        vec![c(200., 100., true, m), c(120., 120., false, 5), c(100., 100., false, 3), c(90., 90., false, 1), c(120., 120., false, 2), c(150., 150., false, 4)]
    }

    #[test]
    fn fixed_columns_keep_their_width_and_the_flexible_takes_the_rest() {
        let w = column_plan(1000., 0., &riftgate());
        assert_eq!(w, vec![Some(1000. - 580.), Some(120.), Some(100.), Some(90.), Some(120.), Some(150.)]);
    }

    #[test]
    fn the_flexible_column_shrinks_to_its_min_before_anything_is_hidden() {
        let w = column_plan(680., 0., &riftgate());
        assert_eq!(w[0], Some(100.));
        assert!(w.iter().all(Option::is_some));
    }

    #[test]
    fn lowest_priority_goes_first_then_the_next() {
        let w = column_plan(679., 0., &riftgate());
        assert_eq!(w.iter().map(Option::is_some).collect::<Vec<_>>(), [true, true, true, false, true, true]);
        let w = column_plan(500., 0., &riftgate());
        assert_eq!(w.iter().map(Option::is_some).collect::<Vec<_>>(), [true, true, true, false, false, true]);
    }

    #[test]
    fn gaps_count_between_visible_columns() {
        let w = column_plan(1000., 10., &riftgate());
        assert_eq!(w[0], Some(1000. - 580. - 50.));
    }

    #[test]
    fn the_first_and_max_priority_columns_are_never_hidden() {
        let cols = [c(200., 200., false, 0), c(100., 100., false, u8::MAX), c(100., 100., false, 0)];
        let w = column_plan(150., 0., &cols);
        assert_eq!(w, vec![Some(200.), Some(100.), None]);
    }

    #[test]
    fn same_priority_hides_the_rightmost() {
        let cols = [c(100., 100., false, u8::MAX), c(100., 100., false, 1), c(100., 100., false, 1)];
        assert_eq!(column_plan(250., 0., &cols), vec![Some(100.), Some(100.), None]);
    }

    #[test]
    fn without_a_flexible_column_the_space_is_left_over() {
        let cols = [c(100., 100., false, u8::MAX), c(50., 30., false, u8::MAX)];
        assert_eq!(column_plan(500., 0., &cols), vec![Some(100.), Some(50.)]);
        assert_eq!(column_plan(120., 0., &cols), vec![Some(100.), Some(30.)]);
    }

    #[test]
    fn two_flexible_columns_split_the_rest() {
        let cols = [c(100., 100., true, u8::MAX), c(100., 60., true, u8::MAX)];
        assert_eq!(column_plan(400., 0., &cols), vec![Some(220.), Some(180.)]);
    }

    #[test]
    fn empty_and_non_positive_widths_give_no_negative_column() {
        assert_eq!(column_plan(100., 8., &[]), Vec::<Option<f32>>::new());
        for avail in [0., -500., f32::NAN, f32::NEG_INFINITY] {
            let w = column_plan(avail, 8., &riftgate());
            assert!(w.iter().flatten().all(|w| w.is_finite() && *w >= 0.), "{avail}: {w:?}");
        }
    }
}
