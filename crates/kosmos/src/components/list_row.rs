use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::interact::{Control, ForcedState, forced};
use super::{IconSource, OnClick, icon, mix};
use crate::{Kosmos, ListRowStyle, Tone};
use crate::inspect::{Inspect, Probe, Role};

/// Riga di un elenco: slot iniziale (icona, `IconTile`, `Avatar`), titolo con dettaglio e slot finale (`Pill`, bottone).
/// Cliccabile con hover; `selected` la tinge d'accento. Per elenco + dettaglio con ricerca e frecce c'è `MasterDetail`.
#[derive(IntoElement)]
pub struct ListRow {
    id: ElementId,
    title: SharedString,
    detail: Option<SharedString>,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    below: Option<AnyElement>,
    meta: Option<(SharedString, SharedString)>,
    meta_tone: Option<Tone>,
    date: Option<(SharedString, SharedString)>,
    icon: Option<IconSource>,
    value: Option<SharedString>,
    chevron: bool,
    danger: bool,
    disabled_reason: Option<SharedString>,
    read_only: bool,
    detail_error: bool,
    selected: bool,
    /// Raggi (in alto, in basso) di una riga a filo di un riquadro ([`ListRow::flush`]).
    flush: Option<(Pixels, Pixels)>,
    on_click: Option<OnClick>,
    style: StyleRefinement,
}

impl ListRow {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            detail: None,
            leading: None,
            trailing: None,
            below: None,
            meta: None,
            meta_tone: None,
            date: None,
            icon: None,
            value: None,
            chevron: false,
            danger: false,
            disabled_reason: None,
            read_only: false,
            detail_error: false,
            selected: false,
            flush: None,
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn detail(mut self, d: impl Into<SharedString>) -> Self {
        self.detail = Some(d.into());
        self
    }

    pub fn leading(mut self, el: impl IntoElement) -> Self {
        self.leading = Some(el.into_any_element());
        self
    }

    pub fn trailing(mut self, el: impl IntoElement) -> Self {
        self.trailing = Some(el.into_any_element());
        self
    }

    /// Elemento sotto titolo e dettaglio, a tutta larghezza della colonna di testo (una `ProgressBar` sottile, una riga di `Pill`).
    pub fn below(mut self, el: impl IntoElement) -> Self {
        self.below = Some(el.into_any_element());
        self
    }

    /// Riga sotto `below`: testo a sinistra e stato a destra (in mono), come «pagina 23 di 36 / circa 2 min».
    pub fn meta(mut self, left: impl Into<SharedString>, right: impl Into<SharedString>) -> Self {
        self.meta = Some((left.into(), right.into()));
        self
    }

    /// Tono dello stato a destra di `meta` (errore, avviso); senza, `fg2`.
    pub fn meta_tone(mut self, t: Tone) -> Self {
        self.meta_tone = Some(t);
        self
    }

    /// Tessera data nello slot iniziale: giorno grande e mese piccolo (`"12"`, `"nov"`); se c'è anche `leading` vince quello.
    pub fn date_tile(mut self, day: impl Into<SharedString>, month: impl Into<SharedString>) -> Self {
        self.date = Some((day.into(), month.into()));
        self
    }

    /// Icona nello slot iniziale (`fg2`, `err` con `danger`); se c'è anche `leading` vince quello.
    pub fn icon(mut self, i: impl Into<IconSource>) -> Self {
        self.icon = Some(i.into());
        self
    }

    /// Valore a destra del titolo (`fg2`), prima dello slot finale.
    pub fn value(mut self, v: impl Into<SharedString>) -> Self {
        self.value = Some(v.into());
        self
    }

    /// Freccia a destra che dice «si apre» (non compare se la riga è negata).
    pub fn chevron(mut self, c: bool) -> Self {
        self.chevron = c;
        self
    }

    /// Azione distruttiva: icona e titolo `err`, niente freccia.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self.chevron = false;
        self
    }

    /// Riga negata ma visibile: spenta, con il motivo al posto del dettaglio, senza hover né clic.
    pub fn disabled(mut self, reason: impl Into<SharedString>) -> Self {
        self.disabled_reason = Some(reason.into());
        self
    }

    /// Riga di sola lettura: niente hover, puntatore, clic né freccia.
    pub fn read_only(mut self) -> Self {
        self.read_only = true;
        self.chevron = false;
        self
    }

    /// Il dettaglio è l'esito fallito di un'azione: colore `err`.
    pub fn detail_error(mut self) -> Self {
        self.detail_error = true;
        self
    }

    /// Riga a filo del riquadro che la contiene ([`Group::row`](super::Group::row)): angoli del riquadro (`top`,
    /// `bottom`) invece dei suoi, e anello di focus dentro, perché il riquadro non lo tagli.
    pub(super) fn flush(mut self, top: Pixels, bottom: Pixels) -> Self {
        self.flush = Some((top, bottom));
        self.style = self.style.rounded_t(top).rounded_b(bottom);
        self
    }

    pub fn selected(mut self, s: bool) -> Self {
        self.selected = s;
        self
    }

    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

impl Styled for ListRow {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ListRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s, c) = (*k.palette(), k.theme.shape, k.theme.controls);
        let enabled = self.disabled_reason.is_none() && forced(&self.id) != Some(ForcedState::Disabled);
        let live = enabled && !self.read_only;
        let off = |c: Hsla| if enabled { c } else { p.disabled_of(c, p.surface) };
        let base = if self.selected { p.soft(p.accent) } else { transparent_black() };
        let detail = self.disabled_reason.or(self.detail);
        let detail_color = if enabled { if self.detail_error { p.err } else { p.fg3 } } else { p.disabled_text(p.fg2, p.surface) };
        let tone = off(if self.danger { p.err } else { p.fg2 });
        let title_color = off(if self.danger { p.err } else if self.selected { p.accent } else { p.fg });
        let date = self.date.map(|(d, m)| {
            div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(k.theme.space.s0_5)
                .w(s.row_h + k.theme.space.s2)
                .h(s.row_h)
                .rounded(s.r_md)
                .bg(off(p.raised))
                .border_1()
                .border_color(off(p.line_strong))
                .child(div().type_style(k.theme.type_scale.title, None).line_height(relative(1.)).font_weight(FontWeight::SEMIBOLD).text_color(off(p.fg)).child(crate::inspect::text(d)))
                .child(div().type_style(k.theme.type_scale.small, None).line_height(relative(1.)).text_color(off(p.fg2)).child(crate::inspect::text(m)))
                .into_any_element()
        });
        let meta_color = off(self.meta_tone.map_or(p.fg2, |t| t.color(&p)));
        let leading = self.leading.or(date).or_else(|| self.icon.map(|i| icon(i).color(tone).into_any_element()));
        let plain = c.list_row == ListRowStyle::Ledger;
        let flush = self.flush;
        let radius = flush.map_or_else(|| row_radius(&k), |(t, b)| t.max(b));
        let selected = self.selected;
        let hovered = move |hover: f32| {
            mix(base, p.hover, if selected { 0. } else { hover })
        };
        let kids = [
            leading.map(|l| div().flex().flex_none().items_center().child(l).into_any_element()),
            Some(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .when(!plain, |d| d.gap(sp.s0_5))
                    .child(
                        div()
                            .when(!plain, |d| d.truncate().type_style(k.theme.type_scale.body, None))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(title_color)
                            .child(crate::inspect::text(self.title.clone())),
                    )
                    .when_some(detail, |d, t| {
                        d.child(
                            div()
                                .when(!plain, |d| d.truncate())
                                .type_style(k.theme.type_scale.small, None)
                                .text_color(detail_color)
                                .child(crate::inspect::text(t)),
                        )
                    })
                    .when_some(self.below, |d, b| d.child(div().w_full().pt(sp.s1).child(b)))
                    .when_some(self.meta, |d, (l, r)| {
                        d.child(
                            div()
                                .flex()
                                .justify_between()
                                .gap(sp.s2)
                                .type_style(k.theme.type_scale.small, None)
                                .child(div().text_color(off(p.fg3)).child(crate::inspect::text(l)))
                                .child(div().font_family(k.theme.fonts.mono).text_color(meta_color).child(crate::inspect::text(r))),
                        )
                    })
                    .into_any_element(),
            ),
            self.value.map(|v| div().flex_none().type_style(k.theme.type_scale.small, None).text_color(off(p.fg2)).child(crate::inspect::text(v)).into_any_element()),
            self.trailing.map(|t| div().flex().flex_none().items_center().child(t).into_any_element()),
            (self.chevron && enabled).then(|| icon(IconSource::lucide("chevron-right")).color(p.fg3).into_any_element()),
        ];
        let kids = kids.into_iter().flatten().chain(selection_mark(&k, selected, radius));
        let (own, label) = (self.style, self.title);
        let interactive = !enabled || (live && self.on_click.is_some());
        if interactive {
            let ctl = Control::new(self.id, label, Role::ListItem).roving().disabled(!enabled).selected(selected).activate(self.on_click.filter(|_| live));
            let ctl = if flush.is_some() { ctl.ring_inside(Pixels::ZERO) } else { ctl };
            return ctl
                .build(radius, window, cx, move |lv, d| {
                    let mut d = frame(d, &k).justify_start().bg(hovered(lv.hover)).children(kids);
                    d.style().refine(&own);
                    d
                })
                .into_any_element();
        }
        let mut el = frame(div().id(self.id.clone()), &k)
            .bg(base)
            .probe(|| Probe::new(Role::ListItem).id(&self.id).text(label).selected(selected))
            .children(kids);
        el.style().refine(&own);
        el.into_any_element()
    }
}

/// In alto contrasto la riga selezionata ha un contorno pieno d'accento (`focus_ring_w`) dentro il suo bordo: il fondo tenue
/// da solo non si distingue. Un elemento assoluto, perché non sposti il contenuto.
fn selection_mark(k: &Kosmos, selected: bool, radius: Pixels) -> Option<AnyElement> {
    (selected && k.high_contrast).then(|| div().absolute().inset_0().rounded(radius).border(k.theme.controls.focus_ring_w).border_color(k.palette().accent).into_any_element())
}

/// Raggio della riga: `r_md`, 0 nel registro.
fn row_radius(k: &Kosmos) -> Pixels {
    match k.theme.controls.list_row {
        ListRowStyle::Card => k.theme.shape.r_md,
        ListRowStyle::Ledger => Pixels::ZERO,
    }
}

/// Geometria comune della riga (interattiva o no): flex orizzontale, altezza minima, margini, angoli e filetto.
fn frame<E: Styled + FluentBuilder>(d: E, k: &Kosmos) -> E {
    let (sp, s) = (k.theme.space, k.theme.shape);
    let ledger = k.theme.controls.list_row == ListRowStyle::Ledger;
    d.flex()
        .relative()
        .items_center()
        .gap(sp.s3)
        .w_full()
        .min_h(if ledger { s.row_h - sp.s1 } else { s.row_h })
        .px(sp.s3)
        .py(sp.s2)
        .rounded(row_radius(k))
        .when(ledger, |d| d.border_b_1().border_color(k.palette().line))
}

#[cfg(test)]
mod tests {
    use super::selection_mark;
    use crate::{Kosmos, SystemOptions, install_system, presets};
    use gpui_kit::{TestAppContext, px};

    /// Solo la riga selezionata in alto contrasto ha il contorno pieno; negli altri casi la resa non cambia.
    #[gpui_kit::test]
    fn selected_row_gets_a_solid_mark_only_in_high_contrast(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            for (hc, selected, mark) in [(false, true, false), (true, false, false), (true, true, true)] {
                let o = SystemOptions { dark: Some(false), reduce_motion: Some(false), high_contrast: Some(hc), text_scale: Some(1.), ..Default::default() };
                install_system(presets::athena(), o, cx);
                assert_eq!(selection_mark(Kosmos::get(cx), selected, px(8.)).is_some(), mark, "hc {hc}, selected {selected}");
            }
        });
    }
}
