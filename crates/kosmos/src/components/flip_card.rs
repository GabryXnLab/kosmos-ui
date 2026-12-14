use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::interact::Control;
use super::{OnClick, Tween, mix};
use crate::inspect::Role;
use crate::{Easing, Elevation, Kosmos};

type OnFlip = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Larghezza massima e rapporto 16:10 della carta (anteprima approvata).
const MAX_W: f32 = 560.;
const RATIO: f32 = 10. / 16.;

/// Carta a due facce, fronte e retro come elementi qualsiasi. Lo stato «girata» è del chiamante: clic, Invio o Spazio (con il
/// focus sulla carta) chiamano `on_flip(nuovo_stato)` e il chiamante lo rimette in `.flipped(..)`. Il ribaltamento è una
/// dissolvenza fra le facce in `motion.slow` (GPUI non ha trasformazioni 3D); con il movimento ridotto è istantaneo.
/// Il retro ha un tenue riflesso d'accento. Larghezza 560 px al più (`.width(..)` per una più stretta), rapporto 16:10.
///
/// ```ignore
/// FlipCard::new("carta").flipped(self.girata).front(domanda).back(risposta)
///     .on_flip(move |g, _, cx| this.update(cx, |s, cx| { s.girata = g; cx.notify(); }))
/// ```
#[derive(IntoElement)]
pub struct FlipCard {
    id: ElementId,
    flipped: bool,
    width: Pixels,
    front: Option<AnyElement>,
    back: Option<AnyElement>,
    label: SharedString,
    on_flip: Option<OnFlip>,
}

impl FlipCard {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), flipped: false, width: px(MAX_W), front: None, back: None, label: SharedString::default(), on_flip: None }
    }

    pub fn flipped(mut self, flipped: bool) -> Self {
        self.flipped = flipped;
        self
    }

    pub fn front(mut self, el: impl IntoElement) -> Self {
        self.front = Some(el.into_any_element());
        self
    }

    pub fn back(mut self, el: impl IntoElement) -> Self {
        self.back = Some(el.into_any_element());
        self
    }

    /// Nome accessibile della carta (lo legge l'ispettore): di solito il testo del fronte.
    pub fn label(mut self, l: impl Into<SharedString>) -> Self {
        self.label = l.into();
        self
    }

    /// Larghezza voluta, mai oltre 560 px; l'altezza segue il rapporto 16:10.
    pub fn width(mut self, w: Pixels) -> Self {
        self.width = w.min(px(MAX_W));
        self
    }

    /// Chiamata con il nuovo stato (`!flipped`) a ogni clic o Spazio.
    pub fn on_flip(mut self, f: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_flip = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for FlipCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s, m) = (*k.palette(), k.theme.shape, k.theme.motion);
        let tween = window.use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "flip".into()), cx, |_, _| Tween::at(0.));
        let reduce = cx.reduce_motion();
        let target = if self.flipped { 1. } else { 0. };
        tween.update(cx, |t, _| t.go(target, m.slow, Easing::EaseOut));
        let t = *tween.read(cx);
        let level = if reduce { target } else { t.value(m.slow, Easing::EaseOut) };
        if !reduce && t.running(m.slow) {
            window.request_animation_frame();
        }
        // Il Button di gpui-base fissa line_height(1): le facce rimettono l'interlinea ereditata dal contesto.
        let line_height = window.text_style().line_height;
        let face = |bg: Hsla| {
            div().absolute().line_height(line_height).inset_0().flex().flex_col().items_center().justify_center().gap(sp.s3).p(sp.s6).text_center().rounded(s.r_xl).bg(bg)
        };
        let flipped = self.flipped;
        let act: Option<OnClick> = self.on_flip.map(|f| Box::new(move |_: &ClickEvent, w: &mut Window, cx: &mut App| f(!flipped, w, cx)) as OnClick);
        let (width, front, back) = (self.width, self.front, self.back);
        Control::new(self.id, self.label, Role::Button).activate(act).build(s.r_xl, window, cx, move |_, d| {
        d
            .relative()
            .w(width)
            .max_w_full()
            .h(width * RATIO)
            .rounded(s.r_xl)
            .shadow(p.shadow(Elevation::Float, true))
            .child(face(p.surface).opacity(1. - level).children(front))
            .child(face(mix(p.surface, p.accent, 0.1)).opacity(level).children(back))
        })
    }
}
