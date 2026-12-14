//! Riga sotto la toolbar: chip per categoria (filtro) a sinistra, legenda dei tipi di evento a destra. Categorie e
//! voci della legenda le dà l'app (`set_categories`, `set_legend`); il filtro lo applica il calendario stesso.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::event_view::{look_with, paint};
use super::types::CalCategory;
use super::Calendar;
use crate::components::interact::Control;
use crate::inspect::Role;
use crate::{Kosmos, TypeStyled, mix};

/// Larghezza sotto cui la legenda non toglie altro spazio alle chip e va a capo sotto di esse.
const CHIPS_MIN_W: f32 = 240.;

impl Calendar {
    /// `false` se l'evento appartiene a una categoria spenta.
    pub(super) fn tint_visible(&self, tint: usize) -> bool {
        self.categories.iter().all(|c| c.tint != tint || c.active)
    }

    pub(super) fn toggle_category(&mut self, i: usize, cx: &mut Context<Self>) {
        if let Some(c) = self.categories.get_mut(i) {
            c.active = !c.active;
            self.drag = None;
            self.rebuild_agenda();
            cx.notify();
        }
    }

    pub(super) fn render_filters(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        if self.categories.is_empty() && self.legend.is_empty() {
            return None;
        }
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, ty, s) = (*k.palette(), k.theme.type_scale, k.theme.shape);
        let this = cx.entity();
        let chips = self.categories.iter().enumerate().map(|(i, c): (usize, &CalCategory)| {
            let (on, tint) = (c.active, p.series(c.tint));
            let t = this.clone();
            let activate: crate::components::OnClick = Box::new(move |_, _, cx| t.update(cx, |c, cx| c.toggle_category(i, cx)));
            Control::new(("cal-filter", i).into(), c.label.clone(), Role::Toggle).selected(on).activate(Some(activate)).build(s.control_h_sm / 2., window, cx, |_, d| {
                d.flex()
                    .items_center()
                    .gap(sp.s2)
                    .px(sp.s3)
                    .h(s.control_h_sm)
                    .rounded_full()
                    .border_1()
                    .type_style(ty.small, None)
                    .when(on, |d| d.bg(p.soft(tint)).border_color(mix(p.line, tint, 0.5)).text_color(p.fg))
                    .when(!on, |d| d.border_color(p.line).text_color(p.fg3))
                    .child(div().size(sp.s2).rounded_full().border_1().border_color(if on { tint } else { p.fg3 }).when(on, |d| d.bg(tint)))
                    .child(c.label.clone())
                    .children(c.count.map(|n| div().text_color(p.fg3).font_family(k.theme.fonts.mono).child(n.to_string())))
            })
        });
        let legend = self.legend.iter().map(|it| {
            // Il campione usa lo stesso aspetto degli eventi, in grigio neutro.
            let l = look_with(it.kind, p.fg2, &p);
            let swatch = paint(div().w(sp.s4).h(sp.s3).flex_none(), &l, s.r_xs.min(sp.s1), s.bar);
            div().flex().items_center().gap(sp.s1_5).whitespace_nowrap().child(swatch).child(it.label.clone())
        });
        Some(
            div()
                .flex()
                .flex_none()
                .flex_wrap()
                .items_center()
                .gap(sp.s2)
                .px(sp.s4)
                .py(sp.s2)
                .border_b_1()
                .border_color(p.line)
                // Base = tutte le chip su una riga: la legenda sta a destra solo se chip e legenda ci stanno insieme su una riga, altrimenti
                // scende sotto (e le chip, se non bastano da sole, vanno a capo dentro la propria colonna).
                .child(div().flex_auto().min_w(px(CHIPS_MIN_W)).max_w_full().flex().flex_wrap().gap(sp.s2).children(chips))
                .child(div().flex_none().flex().items_center().gap(sp.s3).type_style(ty.small, None).text_color(p.fg3).children(legend)),
        )
    }
}
