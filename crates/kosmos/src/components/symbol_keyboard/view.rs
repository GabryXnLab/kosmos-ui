use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::model::{HOLE, Key, KeyAction, KeyKind, KeyTab};
use crate::components::{IconName, hover_level, icon, mix, tooltip};
use crate::{Elevation, Kosmos, Labels, Shape, Space};

type OnKey = Rc<dyn Fn(&KeyAction, &mut Window, &mut App)>;
type OnSelect = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Larghezza del pad azioni (frecce, Avanti, Cancella, Invio).
const PAD_W: Pixels = px(118.);
/// Righe del pad azioni: frecce, Avanti, Cancella, Invio.
const PAD_ROWS: usize = 4;

/// Tastiera a schede. Il clic su un tasto emette `KeyAction` (con l'inserimento già calcolato) e non ruba il focus al
/// campo: `prevent_default` nel mouse down.
#[derive(IntoElement)]
pub struct SymbolKeyboard {
    id: SharedString,
    tabs: Vec<KeyTab>,
    selected: usize,
    submit: bool,
    on_key: Option<OnKey>,
    on_select: Option<OnSelect>,
}

impl SymbolKeyboard {
    pub fn new(id: impl Into<SharedString>, tabs: impl IntoIterator<Item = KeyTab>, selected: usize) -> Self {
        Self { id: id.into(), tabs: tabs.into_iter().collect(), selected, submit: true, on_key: None, on_select: None }
    }

    /// Mostra o no il tasto primario «Invio» (un campo che non si invia non lo vuole).
    pub fn submit(mut self, submit: bool) -> Self {
        self.submit = submit;
        self
    }

    pub fn on_key(mut self, f: impl Fn(&KeyAction, &mut Window, &mut App) + 'static) -> Self {
        self.on_key = Some(Rc::new(f));
        self
    }

    /// La scheda attiva la tiene l'app, come per `Segmented`.
    pub fn on_select(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}

/// Etichetta con i buchi `▢` disegnati come caselle tratteggiate.
fn label_el(label: &SharedString, hole: Hsla, s: &Shape, sp: &Space) -> Div {
    let mut row = div().flex().items_center().gap(s.hairline);
    let mut rest = label.as_ref();
    while let Some(i) = rest.find(HOLE) {
        if i > 0 {
            row = row.child(rest[..i].to_string());
        }
        row = row.child(div().size(sp.s2).mx(s.hairline).rounded(sp.s0_5).border_1().border_dashed().border_color(hole));
        rest = &rest[i + HOLE.len_utf8()..];
    }
    if !rest.is_empty() {
        row = row.child(rest.to_string());
    }
    row
}

struct Face {
    id: ElementId,
    label: Option<SharedString>,
    icon: Option<IconName>,
    tooltip: Option<SharedString>,
    kind: KeyKind,
    primary: bool,
    enabled: bool,
    action: KeyAction,
}

fn key_face(id: ElementId, k: &Key) -> Face {
    Face { id, label: Some(k.label.clone()), icon: None, tooltip: k.tooltip.clone(), kind: k.kind, primary: false, enabled: k.enabled, action: k.action.clone() }
}

fn key_el(f: Face, on_key: Option<OnKey>, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let kos = *Kosmos::get(cx);
    let sp = kos.theme.space;
    let (p, s) = (*kos.palette(), kos.theme.shape);
    let (level, on_hover) = hover_level(&f.id, window, cx);
    let off = |c: Hsla| if f.enabled { c } else { p.disabled_of(c, p.surface) };
    let base = off(if f.primary { p.primary } else { p.raised });
    let fg = off(if f.primary { p.on_primary } else if f.kind == KeyKind::Operator { p.fg2 } else { p.fg });
    let action = f.action.clone();
    let tip = f.tooltip.clone();
    let mono = kos.theme.fonts.mono;
    div()
        .id(f.id)
        .flex_1()
        .min_w_0()
        .h(s.control_h)
        .flex()
        .items_center()
        .gap(sp.s1_5)
        .when(f.kind == KeyKind::Code, |d| d.justify_start().px(sp.s2).font_family(mono))
        .when(f.kind != KeyKind::Code, |d| d.justify_center())
        .rounded(s.r_xs)
        .border_1()
        .border_color(off(if f.primary { p.primary } else { p.line }))
        .bg(mix(base, if f.primary { p.accent } else { p.hover }, level))
        .text_color(fg)
        .type_style(kos.theme.type_scale.body, None)
        .when(f.kind == KeyKind::Variable, |d| d.italic())
        .when(f.primary, |d| d.shadow(p.shadow(Elevation::AccentGlow, true)).font_weight(FontWeight::SEMIBOLD))
        .when(!f.primary, |d| d.active(move |st| st.bg(p.press).border_color(p.accent)))
        .when(f.enabled, |d| {
            d.cursor_pointer().on_hover(on_hover).on_mouse_down(MouseButton::Left, move |_, w, cx| {
                w.prevent_default();
                if let Some(cb) = &on_key {
                    cb(&action, w, cx);
                }
            })
        })
        .when_some(tip, |d, t| d.tooltip_show_delay(kos.theme.motion.hover_open).tooltip(tooltip(t, None)))
        .when_some(f.icon, |d, i| d.child(icon(i).color(fg)))
        .when_some(f.label, |d, l| d.child(label_el(&l, off(p.accent), &s, &sp)))
}

impl RenderOnce for SymbolKeyboard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let kos = *Kosmos::get(cx);
        let sp = kos.theme.space;
        let (p, s) = (*kos.palette(), kos.theme.shape);
        let l = Labels::get(cx).clone();
        let tab = self.tabs.get(self.selected).cloned();
        let key_id = |n: usize| ElementId::NamedInteger(self.id.clone(), n as u64);
        let columns = tab.as_ref().map_or(1, |t| t.columns);
        let keys = tab.map_or_else(Vec::new, |t| t.keys);
        let n_rows = keys.len().div_ceil(columns);
        let pad_rows = PAD_ROWS - usize::from(!self.submit);
        let height = s.control_h * pad_rows as f32 + sp.s1_5 * (pad_rows as f32 - 1.);

        let tabs = div().flex().items_center().gap(sp.s0_5).children(self.tabs.iter().enumerate().map(|(i, t)| {
            let on = i == self.selected;
            let cb = self.on_select.clone();
            let id = ElementId::NamedInteger(self.id.clone(), 10_000 + i as u64);
            let (level, on_hover) = hover_level(&id, window, cx);
            div()
                .id(id)
                .px(sp.s3)
                .h(s.control_h_sm)
                .flex()
                .items_center()
                .rounded(s.control_radius())
                .border_1()
                .border_color(if on { p.soft_of(p.accent, p.surface) } else { gpui_kit::transparent_black() })
                .type_style(kos.theme.type_scale.small, None)
                .when(on, |d| d.bg(p.soft(p.accent)).text_color(p.accent).font_weight(FontWeight::SEMIBOLD))
                .when(!on, |d| d.text_color(p.fg2).bg(p.hover.opacity(level)).on_hover(on_hover))
                .cursor_pointer()
                .when_some(cb, |d, f| d.on_click(move |_, w, cx| f(i, w, cx)))
                .child(t.label.clone())
        }));

        let on_key = self.on_key.clone();
        let close_cb = self.on_key.clone();
        let close_id = key_id(20_000);
        let (close_level, close_hover) = hover_level(&close_id, window, cx);
        let close = div()
            .id(close_id)
            .flex()
            .items_center()
            .gap(sp.s1_5)
            .px(sp.s2)
            .h(s.control_h_sm)
            .rounded(s.r_sm)
            .type_style(kos.theme.type_scale.small, None)
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(p.fg2)
            .bg(p.hover.opacity(close_level))
            .on_hover(close_hover)
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, move |_, w, cx| {
                w.prevent_default();
                if let Some(cb) = &close_cb {
                    cb(&KeyAction::Close, w, cx);
                }
            })
            .child(l.common.close.clone())
            .child(icon(IconName::X).size(s.icon_sm).color(p.fg2));

        let grid = div().flex_1().min_w_0().flex().flex_col().gap(sp.s1_5).children((0..n_rows).map(|r| {
            let row_keys: Vec<_> = keys.iter().enumerate().skip(r * columns).take(columns).collect();
            let blanks = columns - row_keys.len();
            let mut row = div().flex().gap(sp.s1_5).h(s.control_h);
            for (i, k) in row_keys {
                row = row.child(key_el(key_face(key_id(i), k), on_key.clone(), window, cx));
            }
            for _ in 0..blanks {
                row = row.child(div().flex_1());
            }
            row
        }));

        let act = |n: usize, icon: Option<IconName>, label: Option<SharedString>, tip: Option<SharedString>, action: KeyAction, primary: bool| Face {
            id: key_id(30_000 + n), label, icon, tooltip: tip, kind: KeyKind::Symbol, primary, enabled: true, action,
        };
        let pad = div()
            .w(PAD_W)
            .flex_none()
            .h(height)
            .flex()
            .flex_col()
            .gap(sp.s1_5)
            .child(div().flex().gap(sp.s1_5).flex_1().children([
                key_el(act(0, Some(IconName::ArrowLeft), None, Some(l.keyboard.left.clone()), KeyAction::Left, false), on_key.clone(), window, cx).into_any_element(),
                key_el(act(1, Some(IconName::ArrowRight), None, Some(l.keyboard.right.clone()), KeyAction::Right, false), on_key.clone(), window, cx).into_any_element(),
            ]))
            .child(div().flex().flex_1().child(key_el(act(2, Some(IconName::ArrowRightToLine), Some(l.keyboard.next.clone()), Some(l.keyboard.next_tip.clone()), KeyAction::NextField, false), on_key.clone(), window, cx)))
            .child(div().flex().flex_1().child(key_el(act(3, Some(IconName::Delete), Some(l.keyboard.backspace.clone()), None, KeyAction::Backspace, false), on_key.clone(), window, cx)))
            .when(self.submit, |d| d.child(div().flex().flex_1().child(key_el(act(4, Some(IconName::CornerDownLeft), Some(l.keyboard.submit.clone()), None, KeyAction::Submit, true), on_key.clone(), window, cx))));

        div()
            .id(self.id.clone())
            .flex()
            .flex_col()
            .gap(sp.s2)
            .p(sp.s2_5)
            .rounded(s.r_lg)
            .bg(p.surface)
            .border_1()
            .border_color(p.line)
            .shadow(p.shadow(Elevation::Card, s.card_shadow))
            .child(div().flex().items_center().justify_between().child(tabs).child(close))
            .child(div().flex().gap(sp.s2_5).child(grid).child(pad))
    }
}
