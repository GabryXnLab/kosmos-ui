use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::interact::{Control, FocusGroup};
use super::{IconName, icon, mix};
use crate::Kosmos;
use crate::inspect::Role;

type OnToggle = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Una scelta di un [`ChipGroup`]: chiave restituita alle closure ed etichetta mostrata.
#[derive(Clone)]
pub struct ChipOption {
    key: SharedString,
    label: SharedString,
}

impl ChipOption {
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { key: key.into(), label: label.into() }
    }
}

impl From<&'static str> for ChipOption {
    fn from(label: &'static str) -> Self {
        Self::new(label, label)
    }
}

impl From<String> for ChipOption {
    fn from(label: String) -> Self {
        Self::new(label.clone(), label)
    }
}

impl From<SharedString> for ChipOption {
    fn from(label: SharedString) -> Self {
        Self::new(label.clone(), label)
    }
}

impl<K: Into<SharedString>, L: Into<SharedString>> From<(K, L)> for ChipOption {
    fn from((key, label): (K, L)) -> Self {
        Self::new(key, label)
    }
}

/// Filtri a **selezione multipla** che vanno a capo: ogni chip è acceso o spento secondo `selected` (le chiavi attive,
/// stato della vista) e un clic chiama `on_toggle(chiave)`; la vista aggiunge o toglie la chiave. Per una scelta
/// singola usa `Segmented::wrap(true)`.
#[derive(IntoElement)]
pub struct ChipGroup {
    id: SharedString,
    options: Vec<ChipOption>,
    selected: Vec<SharedString>,
    on_toggle: Option<OnToggle>,
}

impl ChipGroup {
    pub fn new(id: impl Into<SharedString>, options: impl IntoIterator<Item = impl Into<ChipOption>>) -> Self {
        Self { id: id.into(), options: options.into_iter().map(Into::into).collect(), selected: Vec::new(), on_toggle: None }
    }

    /// Chiavi dei chip accesi.
    pub fn selected(mut self, keys: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.selected = keys.into_iter().map(Into::into).collect();
        self
    }

    pub fn on_toggle(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for ChipGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let mut group = FocusGroup::new(ElementId::NamedInteger(self.id.clone(), u64::MAX)).wrapping();
        let chips: Vec<_> = group.within(window, cx, |window, cx| self.options.into_iter().enumerate().map(|(i, opt)| {
            let on = self.selected.contains(&opt.key);
            let id = ElementId::NamedInteger(self.id.clone(), i as u64);
            let cb = self.on_toggle.clone();
            let key = opt.key;
            let label = opt.label;
            Control::new(id, label.clone(), Role::Toggle)
                .roving()
                .selected(on)
                .activate(cb.map(|f| -> super::OnClick { Box::new(move |_, w, cx| f(&key, w, cx)) }))
                .build(s.control_h_sm / 2., window, cx, |lv, d| {
                    let off = |c: Hsla| if lv.disabled { p.disabled_of(c, p.surface) } else { c };
                    d.flex()
                        .items_center()
                        .gap(sp.s1_5)
                        .px(sp.s3)
                        .h(s.control_h_sm)
                        .rounded_full()
                        .border_1()
                        .type_style(k.theme.type_scale.small, None)
                        .when(on, |d| d.bg(off(p.soft(p.accent))).border_color(off(p.accent)).text_color(off(p.accent)).font_weight(FontWeight::MEDIUM))
                        .when(!on, |d| d.bg(mix(p.surface, p.hover, lv.hover)).border_color(off(p.line)).text_color(off(mix(p.fg2, p.fg, lv.hover))))
                        .when(on, |d| d.child(icon(IconName::Check).size(s.icon * 0.7).color(off(p.accent))))
                        .child(crate::inspect::text(label))
                })
        }).collect());
        group.flex().flex_wrap().min_w_0().gap(sp.s2).children(chips)
    }
}
