use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::interact::Control;
use super::mix;
use crate::inspect::Role;
use crate::labels::{Labels, fill};
use crate::{IconName, Kosmos, icon};

type OnSelect = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Passi di una procedura (wizard) in riga: fatti (spunta), corrente e da fare. I passi fatti si riaprono con clic o
/// Invio; quelli successivi sono spenti. Frecce ←/→ chiedono il passo vicino a quello corrente.
#[derive(IntoElement)]
pub struct Stepper {
    id: SharedString,
    steps: Vec<SharedString>,
    current: usize,
    on_select: Option<OnSelect>,
}

impl Stepper {
    pub fn new(id: impl Into<SharedString>, steps: impl IntoIterator<Item = impl Into<SharedString>>, current: usize) -> Self {
        Self { id: id.into(), steps: steps.into_iter().map(Into::into).collect(), current, on_select: None }
    }

    /// Chiamata con l'indice (da 0) del passo richiesto, mai col corrente.
    pub fn on_select(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}

/// Passo verso cui porta un tasto, `None` agli estremi o per un tasto estraneo.
pub(crate) fn key_target(key: &str, current: usize, count: usize) -> Option<usize> {
    match key {
        "left" => current.checked_sub(1),
        "right" => Some(current + 1).filter(|n| *n < count),
        _ => None,
    }
}

impl RenderOnce for Stepper {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, sp) = (*k.palette(), k.theme.shape, k.theme.space);
        let step_label = Labels::get(cx).navigation.step.clone();
        let want = window.use_keyed_state(ElementId::NamedChild(ElementId::from(self.id.clone()).into(), "focus-req".into()), cx, |_, _| None::<usize>);
        let focus_to = want.update(cx, |w, _| w.take());
        let on_select = self.on_select.clone().map(|f| -> OnSelect {
            let want = want.clone();
            Rc::new(move |to, w, cx| {
                want.update(cx, |x, _| *x = Some(to));
                f(to, w, cx)
            })
        });
        let (count, current) = (self.steps.len(), self.current.min(self.steps.len().saturating_sub(1)));
        let dot = s.icon * 1.5;
        let radius = s.control_radius();
        let mut row = div().flex().items_center().gap(sp.s2);
        for (i, name) in self.steps.iter().enumerate() {
            if i > 0 {
                row = row.child(div().flex_1().min_w(sp.s4).border_t_1().border_color(if i <= current { p.primary } else { p.line }));
            }
            let (done, on) = (i < current, i == current);
            let go: Option<super::OnClick> = match (&on_select, done) {
                (Some(f), true) => {
                    let f = f.clone();
                    Some(Box::new(move |_, w, cx| f(i, w, cx)))
                }
                _ => None,
            };
            let label = fill(&fill(&step_label, "n", i + 1), "label", name);
            let name = name.clone();
            row = row.child(
                Control::new(ElementId::NamedInteger(self.id.clone(), i as u64), label.into(), Role::Button)
                    .selected(on)
                    .take_focus(focus_to == Some(i))
                    .disabled(i > current)
                    .activate(go)
                    .build(radius, window, cx, move |lv, d| {
                        let (fill_bg, fg) = if on { (p.primary, p.on_primary) } else if done { (p.soft_of(p.primary, p.surface), p.primary) } else { (p.surface, p.fg3) };
                        d.flex()
                            .flex_none()
                            .items_center()
                            .gap(sp.s2)
                            .px(sp.s1)
                            .py(sp.s1)
                            .rounded(radius)
                            .bg(mix(gpui_kit::transparent_black(), p.hover, if done { lv.hover } else { 0. }))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .size(dot)
                                    .rounded_full()
                                    .bg(fill_bg)
                                    .when(!done && !on, |d| d.border_1().border_color(p.line_strong))
                                    .type_style(k.theme.type_scale.small, None)
                                    .text_color(fg)
                                    .child(if done { icon(IconName::Check).size(s.icon).color(fg).into_any_element() } else { (i + 1).to_string().into_any_element() }),
                            )
                            .child(div().type_style(k.theme.type_scale.body, None).text_color(
                                if on || (done && lv.hover > 0.) { p.fg } else if done { p.fg2 } else { p.fg3 },
                            ).when(on, |d| d.font_weight(FontWeight::SEMIBOLD)).child(name))
                    }),
            );
        }
        let on_select = on_select;
        div()
            .id(ElementId::NamedInteger(self.id, u64::MAX))
            .when_some(on_select, |d, f| {
                d.on_key_down(move |e, w, cx| {
                    if let Some(to) = key_target(e.keystroke.key.as_str(), current, count) {
                        f(to, w, cx);
                        cx.stop_propagation();
                    }
                })
            })
            .child(row)
    }
}

#[cfg(test)]
mod tests {
    use super::key_target;

    #[test]
    fn arrows_stop_at_the_ends() {
        assert_eq!(key_target("left", 0, 3), None);
        assert_eq!(key_target("left", 2, 3), Some(1));
        assert_eq!(key_target("right", 2, 3), None);
        assert_eq!(key_target("right", 0, 3), Some(1));
        assert_eq!(key_target("enter", 1, 3), None);
    }
}
