//! Il popup delle varianti (pressione lunga) sopra un tasto.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::super::model::Cap;
use super::TouchKeyboard;
use crate::components::interact::Control;
use crate::components::{TypeStyled, mix};
use crate::inspect::Role;
use crate::labels::fill;
use crate::touch::MIN_TARGET;
use crate::{Elevation, Kosmos, Labels};

const POPUP_PRIORITY: usize = 2;

pub(super) struct AlternatesPopup {
    pub(super) bounds: Bounds<Pixels>,
    pub(super) chars: Vec<char>,
    /// Bordi delle varianti dell'ultimo disegno, per il dito che ci scorre sopra.
    pub(super) items: Rc<RefCell<Vec<Bounds<Pixels>>>>,
    pub(super) hot: Option<usize>,
}

impl TouchKeyboard {
    pub(super) fn open_alternates(&mut self, base: char, bounds: Bounds<Pixels>, cx: &mut Context<Self>) {
        let chars = self.state.alternates(base);
        if !chars.is_empty() {
            let items = Rc::new(RefCell::new(vec![Bounds::default(); chars.len()]));
            self.popup = Some(AlternatesPopup { bounds, chars, items, hot: None });
            cx.notify();
        }
    }

    pub(super) fn render_popup(&self, popup: &AlternatesPopup, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let k = *Kosmos::get(cx);
        let (p, s, sp) = (*k.palette(), k.theme.shape, k.theme.space);
        let (rad, item_rad, lead_style) = (s.r_lg, s.r_md, k.theme.type_scale.lead);
        let alt_label_tpl = Labels::get(cx).touch_keyboard.alternates.clone();
        let on_out = cx.listener(|this, _: &MouseDownEvent, _, cx| {
            this.popup = None;
            cx.notify();
        });
        let items: Vec<_> = popup
            .chars
            .iter()
            .enumerate()
            .map(|(i, &ch)| {
                let item_id = ElementId::NamedInteger(format!("{}-alt", self.id).into(), i as u64);
                let label: SharedString = fill(&alt_label_tpl, "c", ch).into();
                let on_pick = cx.listener(move |this, _: &ClickEvent, _, cx| this.press(Cap::Char(ch), cx));
                let (cells, hot) = (popup.items.clone(), popup.hot == Some(i));
                let cell = canvas(
                    move |b, _, _| {
                        if let Some(slot) = cells.borrow_mut().get_mut(i) {
                            *slot = b;
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full();
                Control::new(item_id, label, Role::Button)
                    .own_press()
                    .activate(Some(Box::new(on_pick)))
                    .build(item_rad, window, cx, move |lv, d| {
                        d.flex_none()
                            .min_w(MIN_TARGET)
                            .h(MIN_TARGET)
                            .px(sp.s2)
                            .rounded(item_rad)
                            .relative()
                            .bg(mix(transparent_black(), p.hover, if hot { 1. } else { lv.hover }))
                            .child(cell)
                            .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
                            .type_style(lead_style, None)
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(p.fg)
                            .child(ch.to_string())
                    })
            })
            .collect();

        deferred(
            anchored()
                .attach(popup.bounds, Anchor::TopCenter)
                .anchor(Anchor::BottomCenter)
                .offset(point(Pixels::ZERO, -sp.s1))
                .snap_to_window_with_margin(sp.s2)
                .child(
                    div()
                        .id(ElementId::NamedChild(ElementId::from(self.id.clone()).into(), "alts".into()))
                        .flex()
                        .items_center()
                        .p(sp.s1)
                        .rounded(rad)
                        .bg(p.float)
                        .border_1()
                        .border_color(p.line_strong)
                        .shadow(p.shadow(Elevation::Float, true))
                        .on_mouse_down_out(on_out)
                        .children(items),
                ),
        )
        .with_priority(POPUP_PRIORITY)
        .into_any_element()
    }
}
