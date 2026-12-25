use std::rc::Rc;

use gpui_kit::base::RadioGroup as Base;
use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::interact::Control;
use super::mix;
use crate::inspect::Role;
use crate::Kosmos;

type OnChange = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Gruppo di opzioni mutuamente esclusive: un cerchio col punto in `primary` sulla scelta, bordo `line_strong` sulle altre.
/// Lo stato lo possiede la vista (`selected` a ogni render, `on_change` lo aggiorna). Le frecce spostano la scelta
/// all'opzione vicina (in cerchio, saltando le spente) e il fuoco la segue; clic o Invio su un'opzione la sceglie.
#[derive(IntoElement)]
pub struct RadioGroup {
    id: SharedString,
    options: Vec<SharedString>,
    selected: Option<usize>,
    horizontal: bool,
    disabled: bool,
    off: Vec<usize>,
    on_change: Option<OnChange>,
}

impl RadioGroup {
    pub fn new(id: impl Into<SharedString>, options: impl IntoIterator<Item = impl Into<SharedString>>, selected: Option<usize>) -> Self {
        Self { id: id.into(), options: options.into_iter().map(Into::into).collect(), selected, horizontal: false, disabled: false, off: Vec::new(), on_change: None }
    }

    /// Opzioni in riga (default: in colonna).
    pub fn horizontal(mut self, h: bool) -> Self {
        self.horizontal = h;
        self
    }

    pub fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self
    }

    /// Opzione non scegliibile (la sua etichetta resta annunciata).
    pub fn disabled_at(mut self, i: usize) -> Self {
        self.off.push(i);
        self
    }

    /// Chiamata con l'indice (da 0) dell'opzione scelta, mai con quella già scelta.
    pub fn on_change(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

/// Opzione verso cui porta un tasto: la vicina scegliibile, in cerchio; `None` per un tasto estraneo o se non c'è altra opzione.
pub(crate) fn key_target(key: &str, current: Option<usize>, count: usize, off: &[usize]) -> Option<usize> {
    let forward = match key {
        "down" | "right" => true,
        "up" | "left" => false,
        _ => return None,
    };
    let start = current.unwrap_or(if forward { count.checked_sub(1)? } else { 0 });
    (1..=count).map(|n| if forward { (start + n) % count } else { (start + count - n % count) % count }).find(|i| !off.contains(i) && Some(*i) != current)
}

impl RenderOnce for RadioGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, sp) = (*k.palette(), k.theme.shape, k.theme.space);
        let want = window.use_keyed_state(ElementId::NamedChild(ElementId::from(self.id.clone()).into(), "focus-req".into()), cx, |_, _| None::<usize>);
        let focus_to = want.update(cx, |w, _| w.take());
        let (count, current, off, disabled) = (self.options.len(), self.selected, self.off.clone(), self.disabled);
        let change = self.on_change.clone().map(|f| -> OnChange {
            Rc::new(move |to, w, cx| {
                want.update(cx, |x, _| *x = Some(to));
                f(to, w, cx)
            })
        });
        let size = s.icon;
        let items = self.options.into_iter().enumerate().map(|(i, label)| {
            let on = current == Some(i);
            let off_i = disabled || off.contains(&i);
            let go: Option<super::OnClick> = change.clone().filter(|_| !on).map(|f| -> super::OnClick { Box::new(move |_, w, cx| f(i, w, cx)) });
            Control::new(ElementId::NamedInteger(self.id.clone(), i as u64), label.clone(), Role::Radio)
                .disabled(off_i)
                .selected(on)
                .checked(on)
                .take_focus(focus_to == Some(i))
                .activate(go)
                .build(s.r_xs, window, cx, move |lv, d| {
                    let tone = |c: Hsla| if lv.disabled { p.disabled_of(c, p.surface) } else { c };
                    let edge = tone(if on { p.primary } else { p.line_strong });
                    let fill = tone(mix(p.raised, p.hover, lv.hover));
                    d.flex()
                        .flex_none()
                        .items_center()
                        .gap(sp.s2_5)
                        .when(k.theme.controls.for_finger(), |d| d.min_w(k.theme.controls.min_target).min_h(k.theme.controls.min_target))
                        .type_style(k.theme.type_scale.body, None)
                        .text_color(tone(p.fg))
                        .child(
                            div()
                                .flex()
                                .flex_none()
                                .items_center()
                                .justify_center()
                                .size(size)
                                .rounded_full()
                                .border_1()
                                .border_color(edge)
                                .bg(fill)
                                .when(on, |d| d.child(div().size(size * 0.5).rounded_full().bg(edge))),
                        )
                        .child(crate::inspect::text(label.clone()))
                })
                .into_any_element()
        }).collect::<Vec<_>>();
        let group = Base::new(ElementId::NamedInteger(self.id, u64::MAX))
            .axis(if self.horizontal { Axis::Horizontal } else { Axis::Vertical })
            .flex()
            .items_start()
            .gap(sp.s2_5)
            .when(self.horizontal, |d| d.flex_row().items_center().gap(sp.s4))
            .when(!self.horizontal, |d| d.flex_col());
        group
            .when_some(change.filter(|_| !disabled), |d, f| {
                d.on_key_down(move |e, w, cx| {
                    if let Some(to) = key_target(e.keystroke.key.as_str(), current, count, &off) {
                        f(to, w, cx);
                        cx.stop_propagation();
                    }
                })
            })
            .children(items)
    }
}

#[cfg(test)]
mod tests {
    use super::key_target;

    #[test]
    fn arrows_wrap_and_skip_disabled_options() {
        assert_eq!(key_target("down", Some(0), 3, &[]), Some(1));
        assert_eq!(key_target("right", Some(2), 3, &[]), Some(0));
        assert_eq!(key_target("up", Some(0), 3, &[]), Some(2));
        assert_eq!(key_target("down", Some(0), 3, &[1]), Some(2));
        assert_eq!(key_target("down", None, 3, &[]), Some(0));
        assert_eq!(key_target("up", None, 3, &[]), Some(2));
        assert_eq!(key_target("down", Some(0), 1, &[]), None);
        assert_eq!(key_target("x", Some(0), 3, &[]), None);
    }
}
