use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::checkbox::glyph;
use super::interact::Control;
use super::{Checkbox, IconName, OnClick, mix};
use crate::inspect::Role;
use crate::panels::{MenuBuilder, PopupMenu, menu_button};
use crate::{Kosmos, Labels};

/// Stato della casella «tutti» di una lista di caselle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckState {
    None,
    Some,
    All,
}

/// Nessuna, alcune o tutte le righe spuntate (una lista vuota è `None`).
pub fn check_state(checked: &[bool]) -> CheckState {
    let n = checked.iter().filter(|c| **c).count();
    match n {
        0 => CheckState::None,
        n if n == checked.len() => CheckState::All,
        _ => CheckState::Some,
    }
}

impl CheckState {
    /// Valore che la casella «tutti» imposta al clic: da tutte spuntate si svuota, altrimenti si spunta tutto.
    pub fn toggled(self) -> bool {
        self != CheckState::All
    }
}

/// Riga di una `CheckList`: icona o tessera iniziale, titolo (due righe al massimo), riga secondaria, menu opzionale.
pub struct CheckRow {
    title: SharedString,
    leading: Option<AnyElement>,
    subtitle: Option<AnyElement>,
    checked: bool,
    dimmed: bool,
    menu: Option<Rc<MenuBuilder>>,
}

impl CheckRow {
    pub fn new(title: impl Into<SharedString>, checked: bool) -> Self {
        Self { title: title.into(), leading: None, subtitle: None, checked, dimmed: false, menu: None }
    }

    /// Slot iniziale, di norma un `IconTile` piccolo.
    pub fn leading(mut self, el: impl IntoElement) -> Self {
        self.leading = Some(el.into_any_element());
        self
    }

    /// Riga secondaria (`fg3`): testo, o un elemento composto (pallino di stato, `Pill`).
    pub fn subtitle(mut self, el: impl IntoElement) -> Self {
        self.subtitle = Some(el.into_any_element());
        self
    }

    /// Riga attenuata (es. fonte esclusa); la casella resta attiva.
    pub fn dimmed(mut self, d: bool) -> Self {
        self.dimmed = d;
        self
    }

    /// Menu «⋯» della riga, visibile col mouse sopra: `|menu, _, _| menu.item(menu_item(…))`.
    pub fn menu(mut self, build: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static) -> Self {
        self.menu = Some(Rc::new(build));
        self
    }
}

type OnToggleAll = Box<dyn Fn(bool, &mut Window, &mut App) + 'static>;
type OnToggleRow = Rc<dyn Fn(usize, bool, &mut Window, &mut App) + 'static>;

/// Lista con una casella per riga e la riga «tutti» in testa (stato misto) con il conteggio dei selezionati.
/// Lo stato lo possiede la vista: `on_toggle` riceve l'indice e il nuovo valore, `on_toggle_all` il nuovo valore di tutte.
/// Le scritte («Seleziona tutto», «3 di 4 attive») le dà l'app.
#[derive(IntoElement)]
pub struct CheckList {
    id: SharedString,
    select_all: SharedString,
    count: Option<SharedString>,
    rows: Vec<CheckRow>,
    on_toggle_all: Option<OnToggleAll>,
    on_toggle: Option<OnToggleRow>,
}

impl CheckList {
    pub fn new(id: impl Into<SharedString>, select_all: impl Into<SharedString>) -> Self {
        Self { id: id.into(), select_all: select_all.into(), count: None, rows: Vec::new(), on_toggle_all: None, on_toggle: None }
    }

    /// Conteggio mostrato a sinistra della riga «tutti» (es. «3 di 4 attive»).
    pub fn count(mut self, c: impl Into<SharedString>) -> Self {
        self.count = Some(c.into());
        self
    }

    pub fn row(mut self, r: CheckRow) -> Self {
        self.rows.push(r);
        self
    }

    pub fn rows(mut self, rs: impl IntoIterator<Item = CheckRow>) -> Self {
        self.rows.extend(rs);
        self
    }

    pub fn on_toggle(mut self, f: impl Fn(usize, bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(f));
        self
    }

    pub fn on_toggle_all(mut self, f: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle_all = Some(Box::new(f));
        self
    }
}

impl RenderOnce for CheckList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let flags: Vec<bool> = self.rows.iter().map(|r| r.checked).collect();
        let state = check_state(&flags);
        let id = self.id;
        let mut all = Checkbox::new(SharedString::from(format!("{id}-all")), state == CheckState::All, self.select_all.clone()).hide_label().mixed(state == CheckState::Some);
        if let Some(f) = self.on_toggle_all {
            let next = state.toggled();
            all = all.on_click(move |_, w, cx| f(next, w, cx)); // componente: Checkbox
        }
        let head = div()
            .flex()
            .items_center()
            .gap(sp.s2)
            .h(s.row_h - sp.s1)
            .px(sp.s2)
            .type_style(k.theme.type_scale.small, None)
            .text_color(p.fg2)
            .child(div().flex_1().min_w_0().truncate().children(self.count.map(crate::inspect::text)))
            .child(self.select_all)
            .child(all);
        let on_toggle = self.on_toggle;
        let more_label = Labels::get(cx).object_list.more.clone();
        let no_hover = super::hover_off(window);
        let rows: Vec<AnyElement> = self
            .rows
            .into_iter()
            .enumerate()
            .map(|(i, r)| {
                let group = SharedString::from(format!("{id}-row-{i}"));
                let next = !r.checked;
                let act: Option<OnClick> = on_toggle.clone().map(|f| Box::new(move |_: &ClickEvent, w: &mut Window, cx: &mut App| f(i, next, w, cx)) as OnClick);
                let title = r.title.clone();
                Control::new(ElementId::from(group.clone()), title, Role::Checkbox)
                    .checked(r.checked)
                    .activate(act)
                    .build(s.r_sm, window, cx, |lv, d| {
                        let (filled, fill, edge) = if r.checked {
                            (true, mix(p.primary, p.hover_of(p.primary, p.surface), lv.hover), transparent_black())
                        } else {
                            (false, mix(p.raised, p.hover, lv.hover), p.line_strong)
                        };
                        d.group(group.clone())
                            .flex()
                            .items_center()
                            .gap(sp.s2_5)
                            .min_h(s.row_h + sp.s2)
                            .py(sp.s1_5)
                            .px(sp.s2)
                            .rounded(s.r_sm)
                            .bg(mix(transparent_black(), p.hover, lv.hover))
                            .children(r.leading)
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .flex_1()
                                    .min_w_0()
                                    .gap(sp.s0_5)
                                    .child(div().type_style(k.theme.type_scale.body, None).font_weight(FontWeight::MEDIUM).text_color(if r.dimmed { p.fg2 } else { p.fg }).text_ellipsis().line_clamp(2).child(crate::inspect::text(r.title)))
                                    .children(r.subtitle.map(|e| div().type_style(k.theme.type_scale.small, None).text_color(p.fg3).truncate().child(e))),
                            )
                            .children(r.menu.map(|b| {
                                div()
                                    .flex_none()
                                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                    .opacity(0.)
                                    .group_hover(group, |d| if !no_hover { d.opacity(1.) } else { d })
                                    .child(menu_button(SharedString::from(format!("{id}-menu-{i}")), (IconName::Ellipsis, more_label.clone()), move |m, w, cx| b(m, w, cx)))
                            }))
                            .child(glyph(&k, filled, r.checked, fill, edge, p.on_primary))
                    })
                    .into_any_element()
            })
            .collect();
        div().flex().flex_col().child(head).children(rows)
    }
}

#[cfg(test)]
mod tests {
    use super::{CheckList, CheckRow, CheckState, check_state};

    #[test]
    fn check_state_none_some_all() {
        assert_eq!(check_state(&[]), CheckState::None);
        assert_eq!(check_state(&[false, false]), CheckState::None);
        assert_eq!(check_state(&[true, false, true]), CheckState::Some);
        assert_eq!(check_state(&[true, true]), CheckState::All);
    }

    #[test]
    fn select_all_toggle_goes_to_checked_unless_already_all() {
        assert!(CheckState::None.toggled());
        assert!(CheckState::Some.toggled());
        assert!(!CheckState::All.toggled());
    }

    #[test]
    fn list_counts_rows() {
        let l = CheckList::new("f", "tutti").row(CheckRow::new("a", true)).rows([CheckRow::new("b", false).dimmed(true)]);
        assert_eq!(l.rows.len(), 2);
        assert!(l.rows[1].dimmed);
    }
}
