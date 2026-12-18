use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::interact::Control;
use super::{Dot, Pill, Tone, mix};
use crate::inspect::Role;
use crate::labels::{Labels, fill};
use crate::{IconName, Ink, Kosmos, Palette, Space, Text, icon};

type OnSelect = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Componente di tappa; la parola dice lo stato senza il colore.
pub struct StageComponent {
    label: SharedString,
    tone: Tone,
    word: SharedString,
}

impl StageComponent {
    /// `Tone::Unknown` = non letto (pallino spento).
    pub fn new(label: impl Into<SharedString>, tone: Tone, word: impl Into<SharedString>) -> Self {
        Self { label: label.into(), tone, word: word.into() }
    }
}

/// Tappa: codice mono («L2»), titolo, riepilogo e componenti; il nodo dice dove si è: pieno = tappa corrente
/// (misurata), spuntato = raggiunta, vuoto = non raggiunta, trattino = non misurata (mai «non raggiunta»).
pub struct Stage {
    code: SharedString,
    title: SharedString,
    summary: SharedString,
    reached: Option<bool>,
    current: bool,
    desired: bool,
    chosen: bool,
    components: Vec<StageComponent>,
    note: Option<SharedString>,
}

impl Stage {
    pub fn new(code: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self { code: code.into(), title: title.into(), summary: SharedString::default(), reached: None, current: false, desired: false, chosen: false, components: Vec::new(), note: None }
    }
    /// Ciò che la tappa aggiunge.
    pub fn summary(mut self, s: impl Into<SharedString>) -> Self {
        self.summary = s.into();
        self
    }
    /// La macchina è arrivata qui (`Some(true)`), no (`Some(false)`) o il livello non è misurato (`None`, default).
    pub fn reached(mut self, r: Option<bool>) -> Self {
        self.reached = r;
        self
    }
    /// Tappa in cui ci si trova: nodo d'accento e marcatore «misurato».
    pub fn current(mut self, on: bool) -> Self {
        self.current = on;
        self
    }
    /// Tappa voluta: marcatore «voluto».
    pub fn desired(mut self, on: bool) -> Self {
        self.desired = on;
        self
    }
    /// Tappa scelta dall'utente: fondo tenue e filo d'accento.
    pub fn chosen(mut self, on: bool) -> Self {
        self.chosen = on;
        self
    }
    pub fn component(mut self, c: StageComponent) -> Self {
        self.components.push(c);
        self
    }
    /// Perché la tappa non ha componenti.
    pub fn note(mut self, n: impl Into<SharedString>) -> Self {
        self.note = Some(n.into());
        self
    }
}

/// Tappe su guida verticale (i livelli L0-L4 di un host): la guida fra due tappe è accesa solo se
/// entrambe sono raggiunte. Con `on_select` ogni tappa è un controllo (clic, Invio) che chiama con l'indice.
#[derive(IntoElement)]
pub struct Stages {
    id: SharedString,
    stages: Vec<Stage>,
    on_select: Option<OnSelect>,
}

impl Stages {
    pub fn new(id: impl Into<SharedString>, stages: impl IntoIterator<Item = Stage>) -> Self {
        Self { id: id.into(), stages: stages.into_iter().collect(), on_select: None }
    }
    pub fn on_select(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Stages {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, sp) = (*k.palette(), k.theme.shape, k.theme.space);
        let (measured, desired) = {
            let n = &Labels::get(cx).navigation;
            (n.stage_measured.clone(), n.stage_desired.clone())
        };
        let (radius, node_size) = (s.r_md, sp.s5 + sp.s0_5);
        let lit: Vec<bool> = self.stages.iter().zip(self.stages.iter().skip(1)).map(|(a, b)| a.reached == Some(true) && b.reached == Some(true)).collect();
        let mut col = div().flex().flex_col().w_full();
        for (i, st) in self.stages.into_iter().enumerate() {
            let node = {
                let base = div().flex_none().size(node_size).rounded_full().flex().items_center().justify_center();
                match (st.current, st.reached) {
                    (true, _) => base.bg(p.accent).child(div().size(sp.s2).rounded_full().bg(p.on_accent)),
                    (_, Some(true)) => base.border_1().border_color(p.fg2).child(icon(IconName::Check).size(s.icon).color(p.fg2)),
                    (_, Some(false)) => base.border_1().border_color(p.line_strong),
                    (_, None) => base.border_1().border_dashed().border_color(p.line_strong).child(div().w(sp.s2).h(s.stroke).bg(p.fg3)),
                }
            };
            let rail = match lit.get(i) {
                Some(on) => div().w(sp.s0_5).flex_1().min_h(sp.s2_5).rounded_full().bg(if *on { p.accent } else { p.line_strong }),
                None => div().flex_1(),
            };
            let mut head = div().flex().items_center().gap(sp.s2).child(Text::micro(st.code.clone()).ink(Ink::Fg3).font_family(k.theme.fonts.mono).selectable(false))
                .child(Text::body_compact(st.title.clone()).font_weight(FontWeight::MEDIUM).selectable(false));
            if st.current {
                head = head.child(Pill::new(measured.clone()).mono(true));
            }
            if st.desired {
                head = head.child(Pill::new(desired.clone()).mono(true));
            }
            let mut body = div().flex().flex_col().gap(sp.s1).flex_1().min_w_0().pb(sp.s2_5).child(head);
            if !st.summary.is_empty() {
                body = body.child(Text::caption(st.summary.clone()).ink(Ink::Fg3).selectable(false));
            }
            for c in &st.components {
                body = body.child(
                    div().flex().items_center().gap(sp.s2).child(Dot::new(c.tone))
                        .child(Text::caption(c.label.clone()).ink(Ink::Fg2).selectable(false))
                        .child(Text::caption(fill("· {word}", "word", &c.word)).ink(Ink::Fg3).selectable(false)),
                );
            }
            if let Some(n) = &st.note {
                body = body.child(Text::caption(n.clone()).ink(Ink::Fg3).selectable(false));
            }
            let chosen = st.chosen;
            let content = div().flex().w_full().gap(sp.s2_5).child(div().flex().flex_col().items_center().gap(sp.s1).child(node).child(rail)).child(body);
            let el = match &self.on_select {
                Some(f) => {
                    let f = f.clone();
                    let label = fill(&fill(&Labels::get(cx).navigation.step, "n", i + 1), "label", &st.title);
                    Control::new(ElementId::NamedInteger(self.id.clone(), i as u64), label.into(), Role::Button)
                        .selected(chosen)
                        .activate(Some(Box::new(move |_, w, cx| f(i, w, cx))))
                        .build(radius, window, cx, move |lv, d| {
                            frame(d, chosen, radius, &p, sp).when(!chosen, |d| d.bg(mix(gpui_kit::transparent_black(), p.hover, lv.hover))).child(content)
                        })
                        .into_any_element()
                }
                None => frame(div(), chosen, radius, &p, sp).child(content).into_any_element(),
            };
            col = col.child(el);
        }
        col
    }
}

fn frame<E: Styled + ParentElement + FluentBuilder>(d: E, chosen: bool, radius: Pixels, p: &Palette, sp: Space) -> E {
    d.w_full().flex().justify_start().items_start().px(sp.s2).pt(sp.s2).rounded(radius).when(chosen, |d| d.bg(p.soft_of(p.accent, p.surface)).border_l_2().border_color(p.accent))
}
