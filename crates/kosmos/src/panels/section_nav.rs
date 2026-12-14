use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use crate::components::interact::Control;
use crate::inspect::Role;
use crate::{Elevation, IconSource, Kosmos, OnClick, icon, mix};

/// Larghezza della finestra sotto la quale la navigazione diventa chip che vanno a capo.
pub const COMPACT_BELOW: f32 = 760.;

/// Una voce di [`SectionNav`]: `id` è ciò che l'app riceve alla selezione (di solito l'id della sezione a cui scorrere).
#[derive(Clone)]
pub struct SectionItem {
    id: SharedString,
    label: SharedString,
    icon: Option<IconSource>,
    count: Option<SharedString>,
}

impl SectionItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), icon: None, count: None }
    }

    pub fn icon(mut self, i: impl Into<IconSource>) -> Self {
        self.icon = Some(i.into());
        self
    }

    /// Contatore a destra (es. «3»).
    pub fn count(mut self, c: impl Into<SharedString>) -> Self {
        self.count = Some(c.into());
        self
    }
}

/// Evento: l'utente ha scelto la voce `id`. La navigazione non scorre da sola: lo fa l'app, che poi può richiamare
/// [`SectionNav::set_active`] man mano che lo scorrimento attraversa le sezioni.
#[derive(Clone, Debug, PartialEq)]
pub struct SectionSelected {
    pub id: SharedString,
}

pub(crate) fn is_compact(width: Pixels, below: Pixels) -> bool {
    width < below
}

/// Indice della voce con quell'`id`.
pub(crate) fn position(items: &[SectionItem], id: &str) -> Option<usize> {
    items.iter().position(|i| i.id == id)
}

/// Navigazione di sezioni ad ancora: elenco verticale in una card (icona opzionale, etichetta, contatore) con la voce
/// attiva evidenziata; sotto `compact_below` (default [`COMPACT_BELOW`]) chip che vanno a capo.
pub struct SectionNav {
    id: SharedString,
    items: Vec<SectionItem>,
    active: usize,
    compact_below: Pixels,
}

impl EventEmitter<SectionSelected> for SectionNav {}

impl SectionNav {
    /// La prima voce è l'attiva.
    pub fn new(id: impl Into<SharedString>, items: impl IntoIterator<Item = SectionItem>) -> Self {
        Self { id: id.into(), items: items.into_iter().collect(), active: 0, compact_below: px(COMPACT_BELOW) }
    }

    pub fn compact_below(mut self, w: Pixels) -> Self {
        self.compact_below = w;
        self
    }

    /// Imposta la voce attiva dall'esterno (non emette l'evento). `false`, senza cambiare nulla, se l'id non esiste.
    pub fn set_active(&mut self, id: &str, cx: &mut Context<Self>) -> bool {
        let Some(i) = position(&self.items, id) else { return false };
        if i != self.active {
            self.active = i;
            cx.notify();
        }
        true
    }

    pub fn active_id(&self) -> Option<&SharedString> {
        self.items.get(self.active).map(|i| &i.id)
    }

    /// Aggiorna il contatore di una voce (`None` lo toglie).
    pub fn set_count(&mut self, id: &str, count: Option<SharedString>, cx: &mut Context<Self>) {
        if let Some(i) = position(&self.items, id) {
            self.items[i].count = count;
            cx.notify();
        }
    }

    fn select(&mut self, i: usize, cx: &mut Context<Self>) {
        self.active = i;
        cx.emit(SectionSelected { id: self.items[i].id.clone() });
        cx.notify();
    }
}

impl Render for SectionNav {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let compact = is_compact(window.viewport_size().width, self.compact_below);
        let edge = mix(gpui_kit::transparent_black(), p.accent, 0.28);
        let mut rows = Vec::with_capacity(self.items.len());
        for (i, it) in self.items.iter().enumerate() {
            let on = i == self.active;
            let eid: ElementId = (self.id.clone(), i).into();
            let act: OnClick = Box::new(cx.listener(move |t, _, _, cx| t.select(i, cx)));
            let (label, icon_name, count) = (it.label.clone(), it.icon.clone(), it.count.clone());
            let row = Control::new(eid, label.clone(), Role::Button).selected(on).activate(Some(act)).build(s.r_md, window, cx, |lv, d| {
            let level = if on { 0. } else { lv.hover };
            d
                .flex()
                .items_center()
                .gap(sp.s2_5)
                .px(sp.s2_5)
                .h(if compact { s.control_h * 0.9 } else { s.control_h })
                .rounded(s.r_md)
                .type_style(k.theme.type_scale.body, None)
                .font_weight(FontWeight::MEDIUM)
                .when(compact, |d| d.flex_none().whitespace_nowrap())
                .when(on, |d| d.bg(p.soft(p.accent)).text_color(p.fg).border_1().border_color(edge))
                .when(!on, |d| d.border_1().border_color(gpui_kit::transparent_black()).bg(mix(gpui_kit::transparent_black(), p.hover, level)).text_color(mix(p.fg2, p.fg, level)))
                .when_some(icon_name, |d, ic| d.child(icon(ic).size(s.icon).color(if on { p.accent } else { p.fg3 })))
                .child(div().when(!compact, |d| d.flex_1()).child(label))
                .when_some(count, |d, c| d.child(div().type_style(k.theme.type_scale.small, None).text_color(p.fg3).child(c)))
            }).into_any_element();
            rows.push(row);
        }
        if compact {
            div()
                .id((self.id.clone(), self.items.len()))
                .w_full()
                .flex()
                .flex_wrap()
                .gap(sp.s1_5)
                .children(rows)
        } else {
            div()
                .id((self.id.clone(), self.items.len()))
                .w_full()
                .flex()
                .flex_col()
                .gap(sp.s0_5)
                .p(sp.s2_5)
                .rounded(s.r_xl)
                .bg(p.surface)
                .shadow(p.shadow(Elevation::Card, s.card_shadow))
                .when(!s.card_shadow, |d| d.border_1().border_color(p.line))
                .children(rows)
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::{COMPACT_BELOW, SectionItem, is_compact, position};

    fn items() -> Vec<SectionItem> {
        vec![SectionItem::new("generale", "Generale"), SectionItem::new("aspetto", "Aspetto").count("2")]
    }

    #[test]
    fn compact_only_below_the_breakpoint() {
        assert!(is_compact(px(759.), px(COMPACT_BELOW)));
        assert!(!is_compact(px(760.), px(COMPACT_BELOW)));
    }

    #[test]
    fn position_finds_ids_and_rejects_unknown() {
        let it = items();
        assert_eq!(position(&it, "aspetto"), Some(1));
        assert_eq!(position(&it, "dati"), None);
        assert_eq!(it[1].count.as_deref(), Some("2"));
    }
}
