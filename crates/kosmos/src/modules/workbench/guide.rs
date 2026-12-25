//! Pannello «Come si usa» del banco: cosa fa, quando usarlo, esempio guidato, limiti.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::WorkbenchEvent;
use crate::labels::Labels;
use crate::{Button, IconButton, IconName, IconSource, IconTile, Ink, Kosmos, OverlayCard, Text, icon};

/// Esempio guidato: una domanda e il testo che «Prova con questo» scrive nel parametro principale.
#[derive(Clone, Debug, PartialEq)]
pub struct GuideExample {
    pub prompt: SharedString,
    pub code: SharedString,
}

/// Sezione libera della guida: titolo ed elenco puntato.
#[derive(Clone, Debug, PartialEq)]
pub struct GuideSection {
    pub title: SharedString,
    pub items: Vec<SharedString>,
}

/// Contenuto della guida: tutte le parti sono facoltative; una parte vuota non si disegna. I titoli delle quattro
/// parti comode (`what`, `when_to_use`, `example`, `limits`) sono di `WorkbenchLabels`; `section` ne aggiunge di libere.
#[derive(Clone, Debug, PartialEq)]
pub struct Guide {
    pub title: SharedString,
    pub what: Option<SharedString>,
    pub when: Vec<SharedString>,
    pub example: Option<GuideExample>,
    pub limits: Vec<SharedString>,
    /// Sezioni libere, dopo i limiti.
    pub sections: Vec<GuideSection>,
}

impl Guide {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self { title: title.into(), what: None, when: Vec::new(), example: None, limits: Vec::new(), sections: Vec::new() }
    }

    /// «Cosa fa»: una o due frasi.
    pub fn what(mut self, t: impl Into<SharedString>) -> Self {
        self.what = Some(t.into());
        self
    }

    /// «Quando usarlo»: elenco puntato.
    pub fn when_to_use<T: Into<SharedString>>(mut self, items: impl IntoIterator<Item = T>) -> Self {
        self.when = items.into_iter().map(Into::into).collect();
        self
    }

    /// Esempio guidato: `prompt` lo descrive, `code` è ciò che «Prova con questo» propone (evento `UseExample(code)`).
    pub fn example(mut self, prompt: impl Into<SharedString>, code: impl Into<SharedString>) -> Self {
        self.example = Some(GuideExample { prompt: prompt.into(), code: code.into() });
        self
    }

    /// Sezione libera con titolo proprio ed elenco puntato (una guida non fa solo «cosa fa / quando / limiti»).
    pub fn section<T: Into<SharedString>>(mut self, title: impl Into<SharedString>, items: impl IntoIterator<Item = T>) -> Self {
        self.sections.push(GuideSection { title: title.into(), items: items.into_iter().map(Into::into).collect() });
        self
    }

    /// «Limiti»: elenco puntato.
    pub fn limits<T: Into<SharedString>>(mut self, items: impl IntoIterator<Item = T>) -> Self {
        self.limits = items.into_iter().map(Into::into).collect();
        self
    }
}

fn section(label: SharedString, name: impl Into<IconSource>, cx: &App) -> Div {
    let k = *Kosmos::get(cx);
    let sp = k.theme.space;
    div().flex().items_center().gap(sp.s2).child(icon(name).size(k.theme.shape.icon * 0.85).color(k.palette().fg3)).child(Text::overline(label))
}

fn bullets(items: &[SharedString], cx: &App) -> Div {
    let k = *Kosmos::get(cx);
    let (p, sp) = (*k.palette(), k.theme.space);
    div().flex().flex_col().gap(sp.s1).children(items.iter().map(|t| {
        div().flex().gap(sp.s2).child(div().flex_none().text_color(p.fg3).child("•")).child(Text::body(t.clone()).ink(Ink::Fg2).min_w_0())
    }))
}

/// La scheda della guida; `close` la comprime (o la chiude se è sovrapposta).
pub(super) fn guide_card(g: &Guide, this: &Entity<super::Workbench>, close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, cx: &App) -> Stateful<Div> {
    let k = *Kosmos::get(cx);
    let sp = k.theme.space;
    let (p, s) = (*k.palette(), k.theme.shape);
    let l = &Labels::get(cx).workbench;
    let head = div()
        .flex()
        .items_center()
        .gap(sp.s3)
        .child(IconTile::new(IconName::BookOpen).tone(crate::Tone::Info))
        .child(div().flex_1().min_w_0().child(Text::h2(g.title.clone())))
        .child(IconButton::new("wb-guide-close", IconName::PanelRightClose, l.guide_collapse.clone()).on_click(close)); // componente: IconButton
    let mut body = div().id("wb-guide-body").flex().flex_col().gap(sp.s4).overflow_y_scroll().min_h_0().child(head);
    if let Some(w) = &g.what {
        body = body.child(div().flex().flex_col().gap(sp.s2).child(section(l.guide_what.clone(), IconName::Sparkles, cx)).child(Text::body(w.clone()).ink(Ink::Fg2)));
    }
    if !g.when.is_empty() {
        body = body.child(div().flex().flex_col().gap(sp.s2).child(section(l.guide_when.clone(), IconSource::lucide("compass"), cx)).child(bullets(&g.when, cx)));
    }
    if let Some(e) = &g.example {
        let (this, code) = (this.clone(), e.code.clone());
        body = body.child(
            div()
                .flex()
                .flex_col()
                .gap(sp.s2)
                .p(sp.s3)
                .rounded(s.r_md)
                .bg(p.raised)
                .border_1()
                .border_color(p.line)
                .child(section(l.guide_example.clone(), IconSource::lucide("wand-sparkles"), cx).text_color(p.accent))
                .child(Text::body(e.prompt.clone()))
                .child(div().px(sp.s2).py(sp.s1).rounded(s.r_xs).bg(p.bg).child(Text::code(e.code.clone())))
                .child(Button::new("wb-guide-example", l.guide_try.clone()).primary().icon(IconSource::lucide("corner-down-left")).on_click(move |_, _, cx| { // componente: Button
                    let code = code.clone();
                    this.update(cx, |_, cx| cx.emit(WorkbenchEvent::UseExample(code)));
                })),
        );
    }
    if !g.limits.is_empty() {
        body = body.child(div().flex().flex_col().gap(sp.s2).child(section(l.guide_limits.clone(), IconName::TriangleAlert, cx)).child(bullets(&g.limits, cx)));
    }
    for sec in g.sections.iter().filter(|s| !s.items.is_empty()) {
        body = body.child(div().flex().flex_col().gap(sp.s2).child(section(sec.title.clone(), IconName::Info, cx)).child(bullets(&sec.items, cx)));
    }
    body
}

/// Superficie della guida: card in colonna o scheda sovrapposta.
pub(super) fn guide_surface(body: Stateful<Div>, overlay: bool) -> AnyElement {
    if overlay {
        OverlayCard::new().child(div().occlude().max_h_full().flex().flex_col().child(crate::inspect::tracked(body, "wb-guide-body", crate::inspect::ScrollAxis::Y))).into_any_element()
    } else {
        crate::Card::new().child(div().size_full().min_h_0().flex().flex_col().child(crate::inspect::tracked(body, "wb-guide-body", crate::inspect::ScrollAxis::Y))).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::Guide;

    #[test]
    fn builder_collects_every_part() {
        let g = Guide::new("Come si usa").what("w").when_to_use(["a", "b"]).example("q", "x^2 > 0").limits(["l"]);
        assert_eq!((g.when.len(), g.limits.len()), (2, 1));
        assert_eq!(g.example.map(|e| e.code.to_string()), Some("x^2 > 0".into()));
        assert!(Guide::new("t").what.is_none());
    }

    #[test]
    fn free_sections_keep_order_and_title() {
        let g = Guide::new("t").section("Formato", ["a", "b"]).section("Note", ["c"]);
        assert_eq!(g.sections.iter().map(|s| (s.title.as_ref(), s.items.len())).collect::<Vec<_>>(), [("Formato", 2), ("Note", 1)]);
    }
}
