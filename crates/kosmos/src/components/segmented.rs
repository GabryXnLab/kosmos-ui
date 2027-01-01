use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::interact::{Control, FocusGroup};
use super::mix;
use crate::{Controls, HoverStyle, Kosmos, Palette, SegmentedStyle, Shape};
use crate::inspect::Role;

type OnSelect = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Gruppo di scelte: la scelta attiva sta su `surface` con l'ombra delle card.
#[derive(IntoElement)]
pub struct Segmented {
    id: SharedString,
    options: Vec<SharedString>,
    selected: usize,
    wrap: bool,
    on_select: Option<OnSelect>,
}

impl Segmented {
    pub fn new(id: impl Into<SharedString>, options: impl IntoIterator<Item = impl Into<SharedString>>, selected: usize) -> Self {
        Self { id: id.into(), options: options.into_iter().map(Into::into).collect(), selected, wrap: false, on_select: None }
    }

    /// Le opzioni vanno a capo quando non stanno in riga (più di ~5 scelte, o spazio stretto); il gruppo prende la
    /// larghezza disponibile invece di quella dei contenuti.
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    pub fn on_select(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}

/// A righe multiple il raggio a pillola diventerebbe un cerchio (999 px su un riquadro alto): serve un raggio di superficie.
fn outer_radius(s: &Shape, wrap: bool) -> Pixels {
    if wrap { s.r_md } else { s.control_radius() }
}

/// Anello di un segmento: `None` = l'accento sul bordo; sul segmento selezionato col riempimento `primary` l'accento
/// (ciano in mono) si perde sul chiaro e l'anello, dentro il riempimento, prende il colore del testo su di esso.
fn ring_color(p: &Palette, c: &Controls, selected: bool) -> Option<Hsla> {
    (selected && c.segmented == SegmentedStyle::Primary).then_some(p.on_primary)
}

impl RenderOnce for Segmented {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s, c) = (*k.palette(), k.theme.shape, k.theme.controls);
        let gap = sp.s1;
        let primary = c.segmented == SegmentedStyle::Primary;
        let outer = outer_radius(&s, self.wrap);
        let inner = Shape::inner(outer, gap);
        let mut group = FocusGroup::new(ElementId::NamedInteger(self.id.clone(), u64::MAX));
        let options: Vec<_> = group.within(window, cx, |window, cx| self.options.into_iter().enumerate().map(|(i, label)| {
                let on = self.selected == i;
                let cb = self.on_select.clone();
                let id = ElementId::NamedInteger(self.id.clone(), i as u64);
                let seg_bg = c.inset_bg.color(&p);
                Control::new(id, label.clone(), Role::Tab)
                    .roving()
                    .ring_inside(Pixels::ZERO)
                    .ring_color(ring_color(&p, &c, on))
                    .selected(on)
                    .activate(cb.map(|f| -> super::OnClick { Box::new(move |_, w, cx| f(i, w, cx)) }))
                    .build(inner, window, cx, |lv, d| {
                        let off = |c: Hsla| if lv.disabled { p.disabled_of(c, p.surface) } else { c };
                        let txt = |fg: Hsla, on: Hsla| if lv.disabled { p.disabled_text(fg, on) } else { fg };
                        d.flex()
                            .items_center()
                            .justify_center()
                            .min_w(c.min_target)
                            .px(sp.s3)
                            .h(if primary { s.control_h_xs } else { s.control_h_sm })
                            .rounded(inner)
                            .type_style(k.theme.type_scale.small, None)
                            .font_weight(FontWeight(c.strong_weight.0 - 100.))
                            .when(on && primary, |d| d.bg(off(p.primary)).text_color(txt(p.on_primary, off(p.primary))))
                            .when(on && !primary, |d| {
                                d.bg(p.surface)
                                    .text_color(txt(p.fg, p.surface))
                                    .shadow(p.shadow(crate::Elevation::Card, s.card_shadow))
                                    .when(!s.card_shadow, |d| d.border_1().border_color(off(p.line_strong)))
                            })
                            .when(!on && c.hover == HoverStyle::Fill, |d| d.text_color(txt(p.fg2, seg_bg)).bg(mix(seg_bg, p.hover, lv.hover)))
                            .when(!on && c.hover == HoverStyle::Lift, |d| d.text_color(txt(mix(p.fg2, p.fg, lv.hover), seg_bg)))
                            .child(crate::inspect::text(label))
                    })
            }).collect());
        group
            .flex()
            .p(gap)
            .gap(sp.s0_5)
            .map(|d| if self.wrap { d.wrapping().flex_wrap().min_w_0() } else { d.flex_none() })
            .rounded(outer)
            .bg(c.inset_bg.color(&p))
            .border_1()
            .border_color(p.line)
            .children(options)
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::{outer_radius, ring_color};
    use crate::SegmentedStyle;
    use crate::tokens::contrast;
    use crate::presets::{athena, riftgate_mono};

    #[test]
    fn wrapped_group_never_uses_the_pill_radius() {
        let a = athena().shape;
        assert_eq!(outer_radius(&a, false), px(999.));
        assert_eq!(outer_radius(&a, true), a.r_md);
        let m = riftgate_mono().shape;
        assert_eq!(outer_radius(&m, true), outer_radius(&m, false));
    }

    /// L'anello del segmento selezionato si legge sul suo riempimento in ogni preset e tema (in mono il riempimento
    /// `primary` è chiaro quanto l'accento ciano: l'anello d'accento spariva).
    #[test]
    fn ring_reads_on_the_selected_fill() {
        for t in [athena(), riftgate_mono()] {
            for dark in [true, false] {
                let p = t.palette(dark);
                match ring_color(p, &t.controls, true) {
                    Some(r) => assert!(contrast(r, p.primary) >= 3., "anello sul riempimento, dark={dark}"),
                    None => assert_ne!(t.controls.segmented, SegmentedStyle::Primary),
                }
                assert_eq!(ring_color(p, &t.controls, false), None);
            }
        }
    }
}
