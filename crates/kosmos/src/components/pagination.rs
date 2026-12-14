use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::interact::Control;
use super::{IconButton, mix};
use crate::inspect::Role;
use crate::labels::{Labels, fill};
use crate::{IconName, Kosmos};

type OnChange = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Cosa si disegna in una posizione della riga di pagine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageSlot {
    Page(usize),
    Gap,
}

/// Le pagine (da 0) mostrate: prima, ultima e la corrente con un vicino per lato; i salti diventano `Gap`. Con poche
/// pagine le mostra tutte.
pub fn page_slots(page: usize, total: usize) -> Vec<PageSlot> {
    if total <= 7 {
        return (0..total).map(PageSlot::Page).collect();
    }
    let last = total - 1;
    let (lo, hi) = (page.saturating_sub(1).max(1), (page + 1).min(last - 1));
    let (lo, hi) = if page < 3 { (1, 3) } else if page + 3 > last { (last - 3, last - 1) } else { (lo, hi) };
    let mut v = vec![PageSlot::Page(0)];
    if lo > 1 {
        v.push(PageSlot::Gap);
    }
    v.extend((lo..=hi).map(PageSlot::Page));
    if hi < last - 1 {
        v.push(PageSlot::Gap);
    }
    v.push(PageSlot::Page(last));
    v
}

/// Pagina verso cui porta un tasto, `None` se non ne cambia (estremi o tasto estraneo): così l'evento parte una volta sola.
pub(crate) fn key_target(key: &str, page: usize, total: usize) -> Option<usize> {
    let to = match key {
        "left" => page.checked_sub(1)?,
        "right" => page + 1,
        "home" => 0,
        "end" => total.checked_sub(1)?,
        _ => return None,
    };
    (to != page && to < total).then_some(to)
}

/// Navigazione fra pagine di dati: precedente, numeri (con salti «…») e successiva. Frecce ←/→, Home e Fine cambiano
/// pagina da qualunque controllo del gruppo; agli estremi i bottoni sono spenti.
#[derive(IntoElement)]
pub struct Pagination {
    id: SharedString,
    page: usize,
    total: usize,
    on_change: Option<OnChange>,
}

impl Pagination {
    /// `page` è l'indice (da 0) della pagina corrente, `total` il numero di pagine.
    pub fn new(id: impl Into<SharedString>, page: usize, total: usize) -> Self {
        Self { id: id.into(), page: page.min(total.saturating_sub(1)), total, on_change: None }
    }

    /// Chiamata con l'indice (da 0) della pagina scelta, mai con la corrente.
    pub fn on_change(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Pagination {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, sp) = (*k.palette(), k.theme.shape, k.theme.space);
        let l = Labels::get(cx).navigation.clone();
        let (page, total) = (self.page, self.total);
        // Un cambio che porta a un estremo spegne il bottone a fuoco: il fuoco passa alla pagina corrente.
        let want = window.use_keyed_state(ElementId::NamedChild(ElementId::from(self.id.clone()).into(), "focus-req".into()), cx, |_, _| None::<usize>);
        let focus_to = want.update(cx, |w, _| w.take());
        let change = self.on_change.clone().map(|f| -> OnChange {
            let want = want.clone();
            Rc::new(move |to, w, cx| {
                if to == 0 || to + 1 == total {
                    want.update(cx, |x, _| *x = Some(to));
                }
                f(to, w, cx)
            })
        });
        let go = |cb: &Option<OnChange>, to: usize| -> Option<super::OnClick> {
            cb.clone().map(|f| -> super::OnClick { Box::new(move |_, w, cx| f(to, w, cx)) })
        };
        let nav = |slot: u64, icon: IconName, label: SharedString, to: Option<usize>| {
            let b = IconButton::new(ElementId::NamedInteger(self.id.clone(), u64::MAX - slot), icon, label).side(Some(s.control_h_sm)).disabled(to.is_none());
            match (to, change.clone()) {
                (Some(to), Some(f)) => b.on_click(move |_, w, cx| f(to, w, cx)), // componente: IconButton
                _ => b,
            }
        };
        let radius = s.control_radius();
        let numbers = page_slots(page, total).into_iter().map(|slot| match slot {
            PageSlot::Gap => div().flex().flex_none().items_center().justify_center().h(s.control_h_sm).px(sp.s1).type_style(k.theme.type_scale.small, None).text_color(p.fg3).child("…").into_any_element(),
            PageSlot::Page(i) => {
                let on = i == page;
                let label = fill(&l.page, "n", i + 1);
                Control::new(ElementId::NamedInteger(self.id.clone(), i as u64), label.into(), Role::Button)
                    .selected(on)
                    .take_focus(focus_to == Some(i))
                    .activate(if on { None } else { go(&change, i) })
                    .build(radius, window, cx, move |lv, d| {
                        let bg = if on { p.primary } else { mix(gpui_kit::transparent_black(), p.hover, lv.hover) };
                        d.flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .min_w(s.control_h_sm)
                            .h(s.control_h_sm)
                            .px(sp.s1_5)
                            .rounded(radius)
                            .bg(bg)
                            .type_style(k.theme.type_scale.small, None)
                            .text_color(if on { p.on_primary } else { mix(p.fg2, p.fg, lv.hover) })
                            .when(on, |d| d.font_weight(FontWeight::SEMIBOLD))
                            .child((i + 1).to_string())
                    })
                    .into_any_element()
            }
        });
        let (id, on_change) = (self.id.clone(), change.clone());
        div()
            .id(ElementId::NamedInteger(id, u64::MAX))
            .flex()
            .items_center()
            .gap(sp.s1)
            .when_some(on_change, |d, f| {
                d.on_key_down(move |e, w, cx| {
                    if let Some(to) = key_target(e.keystroke.key.as_str(), page, total) {
                        f(to, w, cx);
                        cx.stop_propagation();
                    }
                })
            })
            .child(nav(1, IconName::ChevronLeft, l.prev_page.clone(), page.checked_sub(1)))
            .children(numbers)
            .child(nav(2, IconName::ChevronRight, l.next_page.clone(), (page + 1 < total).then_some(page + 1)))
    }
}

#[cfg(test)]
mod tests {
    use super::{PageSlot::*, key_target, page_slots};

    #[test]
    fn few_pages_are_all_shown() {
        assert_eq!(page_slots(0, 0), []);
        assert_eq!(page_slots(2, 5), [Page(0), Page(1), Page(2), Page(3), Page(4)]);
    }

    #[test]
    fn many_pages_collapse_with_gaps() {
        assert_eq!(page_slots(0, 20), [Page(0), Page(1), Page(2), Page(3), Gap, Page(19)]);
        assert_eq!(page_slots(10, 20), [Page(0), Gap, Page(9), Page(10), Page(11), Gap, Page(19)]);
        assert_eq!(page_slots(19, 20), [Page(0), Gap, Page(16), Page(17), Page(18), Page(19)]);
    }

    #[test]
    fn keys_move_within_the_range_only() {
        assert_eq!(key_target("right", 2, 5), Some(3));
        assert_eq!(key_target("left", 0, 5), None);
        assert_eq!(key_target("right", 4, 5), None);
        assert_eq!(key_target("home", 3, 5), Some(0));
        assert_eq!(key_target("end", 4, 5), None);
        assert_eq!(key_target("x", 1, 5), None);
    }
}
