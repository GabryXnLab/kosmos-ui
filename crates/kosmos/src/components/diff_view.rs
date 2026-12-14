use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::Tone;
use crate::inspect::{Inspect, Probe, Role};
use crate::labels::fill;
use crate::{Checkbox, Kosmos, Labels, TypeStyled};

type OnToggle = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Blocco di un diff: `removed` sono le righe tolte a partire dalla riga `old_start` (da 1), `added` quelle messe al
/// loro posto. `context` (facoltativo) sono le righe invariate subito prima. Il diff lo calcola l'app.
#[derive(Clone, Debug, PartialEq)]
pub struct DiffHunk {
    pub id: SharedString,
    pub old_start: usize,
    pub removed: Vec<SharedString>,
    pub added: Vec<SharedString>,
    pub context: Vec<SharedString>,
}

impl DiffHunk {
    pub fn new(id: impl Into<SharedString>, old_start: usize, removed: impl IntoIterator<Item = impl Into<SharedString>>, added: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        Self { id: id.into(), old_start, removed: removed.into_iter().map(Into::into).collect(), added: added.into_iter().map(Into::into).collect(), context: Vec::new() }
    }

    /// Righe invariate prima del blocco (grigie, senza segno).
    pub fn context(mut self, lines: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.context = lines.into_iter().map(Into::into).collect();
        self
    }

    /// Numero di riga della prima riga di contesto: il contesto precede `old_start` (saturato a 1).
    fn first_line(&self) -> usize {
        self.old_start.saturating_sub(self.context.len()).max(1)
    }
}

/// Riga da disegnare: numero (vecchio testo; le aggiunte non ne hanno), segno e testo.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DiffLine {
    pub number: Option<usize>,
    pub kind: DiffKind,
    pub text: SharedString,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum DiffKind {
    Context,
    Removed,
    Added,
}

impl DiffKind {
    fn sign(self) -> &'static str {
        match self {
            Self::Context => "",
            Self::Removed => "−",
            Self::Added => "+",
        }
    }

    fn tone(self) -> Option<Tone> {
        match self {
            Self::Context => None,
            Self::Removed => Some(Tone::Err),
            Self::Added => Some(Tone::Ok),
        }
    }
}

/// Righe di un blocco nell'ordine di lettura: contesto, tolte, aggiunte.
pub(crate) fn lines(h: &DiffHunk) -> Vec<DiffLine> {
    let first = h.first_line();
    let ctx = h.context.iter().enumerate().map(|(i, t)| DiffLine { number: Some(first + i), kind: DiffKind::Context, text: t.clone() });
    let rem = h.removed.iter().enumerate().map(|(i, t)| DiffLine { number: Some(h.old_start + i), kind: DiffKind::Removed, text: t.clone() });
    let add = h.added.iter().map(|t| DiffLine { number: None, kind: DiffKind::Added, text: t.clone() });
    ctx.chain(rem).chain(add).collect()
}

/// Diff unificato di sola vista: ogni blocco è un riquadro con intestazione («Dalla riga n»), righe monospazio con
/// gronda (numero della riga vecchia e segno `−`/`+`) e sfondo tenue di `Tone::Err`/`Tone::Ok`. Con `.on_toggle(f)` ogni
/// intestazione ha una casella «scelto»: lo stato (`.chosen(ids)`) lo possiede il chiamante, che applica il testo.
#[derive(IntoElement)]
pub struct DiffView {
    id: ElementId,
    hunks: Vec<DiffHunk>,
    chosen: Vec<SharedString>,
    numbers: bool,
    on_toggle: Option<OnToggle>,
}

impl DiffView {
    pub fn new(id: impl Into<ElementId>, hunks: impl IntoIterator<Item = DiffHunk>) -> Self {
        Self { id: id.into(), hunks: hunks.into_iter().collect(), chosen: Vec::new(), numbers: true, on_toggle: None }
    }

    /// Id dei blocchi «scelti» (casella spuntata).
    pub fn chosen(mut self, ids: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.chosen = ids.into_iter().map(Into::into).collect();
        self
    }

    /// Mostra la casella di scelta in ogni intestazione; `f` riceve l'id del blocco cliccato.
    pub fn on_toggle(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(f));
        self
    }

    /// Nasconde la colonna dei numeri di riga (default: visibile).
    pub fn numbers(mut self, show: bool) -> Self {
        self.numbers = show;
        self
    }
}

impl RenderOnce for DiffView {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (sp, p, s, ty) = (k.theme.space, *k.palette(), k.theme.shape, k.theme.type_scale);
        let l = Labels::get(cx).diff.clone();
        let blocks = self.hunks.iter().map(|h| {
            let title = fill(&l.from_line, "n", h.old_start);
            let chosen = self.chosen.contains(&h.id);
            let head = match &self.on_toggle {
                Some(f) => {
                    let (f, hid) = (f.clone(), h.id.clone());
                    Checkbox::new(ElementId::NamedChild(std::sync::Arc::new(self.id.clone()), h.id.clone()), chosen, title).on_click(move |_, w, cx| f(&hid, w, cx)).into_any_element() // componente: Checkbox
                }
                None => div().type_style(ty.small, None).text_color(p.fg2).child(title).into_any_element(),
            };
            let rows = lines(h).into_iter().map(|ln| {
                let tint = ln.kind.tone().map(|t| t.color(&p));
                div()
                    .flex()
                    .items_start()
                    .when_some(tint, |d, c| d.bg(p.soft(c)))
                    .font_family(k.theme.fonts.mono)
                    .type_style(ty.body_compact, None)
                    .when(self.numbers, |d| d.child(div().flex_none().w(sp.s8).px(sp.s1).text_right().text_color(p.fg3).children(ln.number.map(|n| n.to_string()))))
                    .child(div().flex_none().w(sp.s5).text_center().text_color(tint.unwrap_or(p.fg3)).child(ln.kind.sign()))
                    .child(div().flex_1().min_w_0().pr(sp.s2).whitespace_normal().text_color(if ln.kind == DiffKind::Context { p.fg2 } else { p.fg }).child(if ln.text.is_empty() { SharedString::from(" ") } else { ln.text }))
            });
            div()
                .flex()
                .flex_col()
                .rounded(s.r_md)
                .overflow_hidden()
                .border_1()
                .border_color(if chosen { p.primary } else { p.line })
                .bg(p.surface)
                .child(div().flex().items_center().px(sp.s3).py(sp.s1_5).border_b_1().border_color(p.line).child(head))
                .child(div().flex().flex_col().pb(sp.s1).children(rows))
        });
        let title = l.title.clone();
        div()
            .flex()
            .flex_col()
            .gap(sp.s3)
            .min_w_0()
            .probe(move || Probe::new(Role::List).text(title.clone()))
            .children(blocks)
    }
}

#[cfg(test)]
mod tests {
    use super::{DiffHunk, DiffKind, Tone, lines};
    use crate::presets::{athena, riftgate_mono};
    use crate::tokens::{contrast, mix};

    #[test]
    fn lines_follow_reading_order_with_old_numbers() {
        let h = DiffHunk::new("a", 10, ["x", "y"], ["z"]).context(["c1", "c2"]);
        let l = lines(&h);
        assert_eq!(l.iter().map(|r| r.number).collect::<Vec<_>>(), [Some(8), Some(9), Some(10), Some(11), None]);
        assert_eq!(l.iter().map(|r| r.kind).collect::<Vec<_>>(), [DiffKind::Context, DiffKind::Context, DiffKind::Removed, DiffKind::Removed, DiffKind::Added]);
        assert_eq!(DiffHunk::new("b", 1, ["x"], ["y"]).context(["c"]).first_line(), 1);
    }

    #[test]
    fn text_is_readable_on_the_tinted_rows_of_every_theme() {
        for t in [athena(), riftgate_mono()] {
            for p in [t.light, t.dark] {
                for tone in [Tone::Ok, Tone::Err] {
                    let c = tone.color(&p);
                    for on in [p.bg, p.surface, p.raised] {
                        let bg = mix(on, c, if p.dark { 0.14 } else { 0.11 });
                        assert!(contrast(p.fg, bg) >= 4.5, "{} {:?} fg", t.name, tone);
                        assert!(contrast(c, bg) >= 3.0, "{} {:?} segno {}", t.name, tone, contrast(c, bg));
                    }
                }
            }
        }
    }
}
