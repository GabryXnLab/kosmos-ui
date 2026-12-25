use gpui_kit::component::input::{Input, InputEvent};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::field::InputState;
use super::interact::focus_ring;
use super::tag_logic::{MenuItem, menu, normalize, split_input, step};
use super::{IconButton, IconName, OverlayCard, hover_level, icon};
use crate::inspect::{Inspect, Probe, Role};
use crate::{Kosmos, Labels, TypeStyled};

/// Voci del menu di completamento al massimo (oltre a «crea»).
const MENU_LIMIT: usize = 6;

/// Cosa è cambiato nei tag: l'app salva e ridà i tag con [`TagField::set_tags`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TagEvent {
    Added(SharedString),
    Removed(SharedString),
}

/// Campo dei tag: chip dei tag applicati (con ×) e un campo di testo. Invio o virgola chiudono il tag (Invio sceglie la
/// voce evidenziata del menu), Backspace a campo vuoto toglie l'ultimo, ↑/↓ scorrono il menu di completamento
/// costruito con i tag noti (`set_known`), Esc svuota. Il testo normalizzato è in `tag_logic::normalize`: minuscolo,
/// senza `#`, livelli con `/`. Entità con stato: `cx.new(|cx| TagField::new(window, cx))`, `cx.subscribe(.., |_, _, e: &TagEvent, _| ..)`.
pub struct TagField {
    input: Entity<InputState>,
    tags: Vec<SharedString>,
    known: Vec<SharedString>,
    sel: usize,
    _sub: Subscription,
}

impl EventEmitter<TagEvent> for TagField {}

impl TagField {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(Labels::get(cx).tags.placeholder.clone()));
        let _sub = cx.subscribe_in(&input, window, |this, _, ev: &InputEvent, window, cx| match ev {
            InputEvent::Change => this.on_change(window, cx),
            InputEvent::PressEnter { .. } => this.commit_selected(window, cx),
            _ => {}
        });
        Self { input, tags: Vec::new(), known: Vec::new(), sel: 0, _sub }
    }

    /// Tag applicati (stato dell'app).
    pub fn set_tags(&mut self, tags: impl IntoIterator<Item = impl Into<SharedString>>, cx: &mut Context<Self>) {
        self.tags = tags.into_iter().map(Into::into).collect();
        cx.notify();
    }

    /// Tutti i tag che l'app conosce, per il completamento.
    pub fn set_known(&mut self, known: impl IntoIterator<Item = impl Into<SharedString>>, cx: &mut Context<Self>) {
        // La voce scelta con le frecce resta evidenziata anche se l'elenco cambia; se non c'è più, si torna alla prima.
        let held = (self.sel > 0).then(|| self.items(cx).get(self.sel).map(|i| i.tag().clone())).flatten();
        self.known = known.into_iter().map(Into::into).collect();
        self.sel = held.and_then(|t| self.items(cx).iter().position(|i| *i.tag() == t)).unwrap_or(0);
        cx.notify();
    }

    pub fn tags(&self) -> &[SharedString] {
        &self.tags
    }

    #[cfg(test)]
    pub(super) fn input_for_test(&self) -> &Entity<InputState> {
        &self.input
    }

    fn typed(&self, cx: &App) -> SharedString {
        self.input.read(cx).value()
    }

    fn items(&self, cx: &App) -> Vec<MenuItem> {
        menu(&self.typed(cx), &self.known, &self.tags, MENU_LIMIT)
    }

    fn add(&mut self, tag: &str, cx: &mut Context<Self>) {
        if let Some(t) = normalize(tag).map(SharedString::from).filter(|t| !self.tags.contains(t)) {
            self.tags.push(t.clone());
            cx.emit(TagEvent::Added(t));
        }
    }

    fn remove(&mut self, tag: &SharedString, cx: &mut Context<Self>) {
        if let Some(i) = self.tags.iter().position(|t| t == tag) {
            cx.emit(TagEvent::Removed(self.tags.remove(i)));
            cx.notify();
        }
    }

    fn clear_input(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.input.update(cx, |i, cx| i.set_value(text.to_string(), window, cx));
        self.sel = 0;
        cx.notify();
    }

    fn on_change(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.typed(cx);
        if text.contains(',') {
            let (done, rest) = split_input(&text);
            for t in done {
                self.add(&t, cx);
            }
            self.clear_input(&rest, window, cx);
        }
        self.sel = 0;
        cx.notify();
    }

    fn commit_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let items = self.items(cx);
        let tag = items.get(self.sel).map(|i| i.tag().clone()).unwrap_or_else(|| self.typed(cx));
        self.add(&tag, cx);
        self.clear_input("", window, cx);
    }

    /// Tasti che il campo di testo non gestisce da solo; `true` se consumati.
    fn on_key(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let n = self.items(cx).len();
        match key {
            "backspace" if self.typed(cx).is_empty() => match self.tags.last().cloned() {
                Some(last) => self.remove(&last, cx),
                None => return false,
            },
            "down" | "up" if n > 0 => {
                self.sel = step(self.sel, n, if key == "down" { 1 } else { -1 });
                cx.notify();
            }
            "escape" if !self.typed(cx).is_empty() => self.clear_input("", window, cx),
            _ => return false,
        }
        true
    }
}

impl Render for TagField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, sp, c) = (*k.palette(), k.theme.shape, k.theme.space, k.theme.controls);
        let focused = self.input.read(cx).focus_handle(cx).contains_focused(window, cx);
        let items = if focused { self.items(cx) } else { Vec::new() };
        let me = cx.entity();
        let chips = self.tags.iter().enumerate().map(|(i, t)| {
            let (this, tag) = (me.clone(), t.clone());
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(sp.s1)
                .h(s.control_h_xs)
                .pl(sp.s2_5)
                .pr(sp.s1)
                .rounded_full()
                .bg(p.soft(p.accent))
                .text_color(p.accent)
                .type_style(k.theme.type_scale.small, None)
                .font_weight(FontWeight::MEDIUM)
                .child(format!("#{t}"))
                .child(
                    IconButton::new(("kosmos-tag-x", i), IconName::X, Labels::get(cx).tags.remove.clone())
                        .side(Some(s.icon))
                        .on_click(move |_, _, cx| this.update(cx, |f, cx| f.remove(&tag, cx))), // componente: IconButton
                )
        }).collect::<Vec<_>>();
        let key_me = me.clone();
        let menu_el = (!items.is_empty()).then(|| {
            let rows = items.iter().enumerate().map(|(i, it)| {
                let (this, tag) = (me.clone(), it.tag().clone());
                let create = matches!(it, MenuItem::Create(_));
                let (hover, on_hover) = hover_level(&ElementId::from(("kosmos-tag-item", i)), window, cx);
                div()
                    .id(("kosmos-tag-item", i))
                    .flex()
                    .items_center()
                    .gap(sp.s2)
                    .px(sp.s2)
                    .h(s.control_h_sm)
                    .rounded(s.control_radius())
                    .cursor_pointer()
                    .type_style(k.theme.type_scale.small, None)
                    .text_color(p.fg)
                    .bg(if i == self.sel { p.hover } else { p.hover.opacity(hover) })
                    .on_hover(on_hover)
                    .child(icon(if create { IconName::Plus } else { IconName::Tag }).size(s.icon * 0.8).color(p.fg3))
                    .child(if create { format!("{} #{tag}", Labels::get(cx).tags.create) } else { format!("#{tag}") })
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        this.update(cx, |f, cx| {
                            f.add(&tag, cx);
                            f.clear_input("", window, cx);
                        });
                        window.prevent_default();
                    })
            });
            deferred(div().absolute().top_full().left_0().mt(sp.s1).min_w(s.rail_w).child(OverlayCard::new().compact().child(div().flex().flex_col().gap(sp.s0_5).children(rows)))).with_priority(1)
        });
        div()
            .relative()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(sp.s1_5)
            .min_h(s.control_h)
            .px(sp.s3)
            .py(sp.s1)
            .rounded(c.field_radius.px(&s))
            .bg(c.inset_bg.color(&p))
            .border_1()
            .border_color(if focused { p.accent } else { p.line_strong })
            .when(focused, |d| d.child(focus_ring(&k, c.field_radius.px(&s), false)))
            .probe(|| {
                let tags = self.tags.iter().map(|t| format!("#{t}")).collect::<Vec<_>>().join(" ");
                Probe::new(Role::TextInput).text(tags).label(Labels::get(cx).tags.placeholder.clone()).interactive(true).focusable(true).focused(focused)
            })
            .type_style(k.theme.type_scale.body, None)
            .text_color(p.fg)
            .capture_key_down(move |e: &KeyDownEvent, window, cx| {
                if key_me.update(cx, |f, cx| f.on_key(e.keystroke.key.as_str(), window, cx)) {
                    cx.stop_propagation();
                }
            })
            .children(chips)
            .child(div().flex_1().min_w(sp.s12 * 2.).child(Input::new(&self.input).appearance(false)))
            .children(menu_el)
    }
}
