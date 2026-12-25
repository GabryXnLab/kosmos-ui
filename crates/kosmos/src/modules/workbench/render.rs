//! Disegno del banco: guscio (barra, ispettore, risultati, guida, console) e area dei risultati.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::guide::{guide_card, guide_surface};
use super::plan::{GuideMode, InspectorPlacement, PanelMode, bar_plan, field_span, inspector_shown, workbench_plan_for};
use super::steps::view_body;
use super::{PageState, Workbench, WorkbenchEvent, panels};
use crate::components::interact::Control;
use crate::inspect::{Inspect, Probe, Role};
use crate::labels::Labels;
use crate::{Breadcrumb, Button, ButtonSize, Card, EmptyState, Grid, ErrorState, IconButton, IconName, Kosmos, Skeleton, Split, Switch, Tabs, Text, TypeStyled, icon};
use super::{available_width, clamp_tab, container_width};

impl Render for Workbench {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let this = cx.entity();
        let wl = Labels::get(cx).workbench.clone();
        let fallback = available_width(window, cx);
        let (width, probe) = container_width(&"wb-root".into(), window, cx, fallback);
        let compact = self.compact_bar();
        let inspector_filled = self.fields.is_some() || !self.inspector.read(cx).is_empty();
        let inspector_open = inspector_shown(self.inspector_user, width, &s);
        let top = self.placement == InspectorPlacement::Top;
        let layout = workbench_plan_for(self.placement, width, &s, self.guide.is_some() && self.guide_open, inspector_filled && (inspector_open || top));

        let bar = bar_plan(width, &s);
        let header = if compact { self.bar(bar, cx).into_any_element() } else { self.classic_header(cx).into_any_element() };
        let crumbs = self.crumbs.clone().map(|(c, f)| Breadcrumb::new(if bar.last_crumb_only { c.last().cloned().into_iter().collect() } else { c }).on_click(move |id, w, cx| f(id, w, cx))); // componente: Breadcrumb

        let inspector = (inspector_filled && !top).then(|| {
            if compact && !inspector_open {
                return div()
                    .flex_none()
                    .child(IconButton::new("wb-inspector-open", IconName::PanelLeftOpen, wl.params_show.clone()).on_click(cx.listener(|t, _, _, cx| { // componente: IconButton
                        t.inspector_user = Some(true);
                        cx.notify();
                    })))
                    .into_any_element();
            }
            let collapse = compact.then(|| {
                div().flex().items_center().justify_between().child(Text::overline(wl.params.clone())).child(IconButton::new("wb-inspector-close", IconName::PanelLeftClose, wl.params_collapse.clone()).on_click(cx.listener(|t, _, _, cx| { // componente: IconButton
                    t.inspector_user = Some(false);
                    cx.notify();
                })))
            });
            let content = match &self.fields {
                Some(f) => f(window, cx),
                None => self.inspector.clone().into_any_element(),
            };
            let body = div().id("wb-inspector").flex_1().min_h_0().overflow_y_scroll().pb(sp.s3).child(content);
            let body = crate::inspect::tracked(body, "wb-inspector", crate::inspect::ScrollAxis::Y);
            div()
                .flex_none()
                .w(s.inspector_w)
                .h_full()
                .min_h_0()
                .child(Card::new().padding(s.r_sm).h_full().min_h_0().overflow_hidden().child(div().size_full().min_h_0().flex().flex_col().gap(sp.s1).children(collapse).child(body)))
                .into_any_element()
        });

        let console_bar = self.console_shown.then(|| {
            let toggle = Button::new("wb-console-toggle", if self.console_open { wl.console_hide.clone() } else { wl.console_show.clone() })
                .ghost()
                .size(ButtonSize::Sm)
                .on_click(cx.listener(|t, _, _, cx| { // componente: Button
                    t.console_open = !t.console_open;
                    cx.notify();
                }));
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_between()
                .h(s.control_h_sm)
                .child(div().flex().items_center().gap(sp.s2).type_style(k.theme.type_scale.small, None).font_weight(FontWeight::SEMIBOLD).text_color(p.fg2).child(icon(IconName::Terminal)).child(wl.console.clone()))
                .child(toggle)
        });

        let results = self.result_area(&this, layout.panels, cx);
        let right = match console_bar {
            None => div().flex_1().min_w_0().h_full().child(results),
            Some(console_bar) if self.console_open => {
                let console = div().flex().flex_col().size_full().child(console_bar).child(div().flex_1().min_h_0().child(self.console.clone()));
                div().flex_1().min_w_0().h_full().child(Split::vertical("wb-split").ratio(0.78).min(180., 120.).first(results).second(console))
            }
            Some(console_bar) => div().flex_1().min_w_0().h_full().flex().flex_col().gap(sp.s2).child(div().flex_1().min_h_0().child(results)).child(console_bar),
        };

        // Un campo in errore (anche da `set_error` dopo un lancio) non resta nascosto nella striscia.
        if self.fields_folded && self.fields.is_none() && self.inspector.read(cx).has_errors(cx) {
            self.fields_folded = false;
        }
        let fields_top = (inspector_filled && top).then(|| {
            if self.fields_folded {
                return div().flex_none().child(self.fields_strip(cx));
            }
            let fold = self.fold_button(cx).map(|b| div().flex().items_center().justify_between().child(Text::overline(wl.params.clone())).child(b));
            let content = match &self.fields {
                Some(f) => f(window, cx),
                None => {
                    let rows = self.inspector.read(cx).field_elements();
                    let span = field_span(rows.len());
                    rows.into_iter().fold(Grid::new("wb-fields"), |g, r| g.col(span, r)).into_any_element()
                }
            };
            let fields = div().id("wb-fields-top").max_h(fields_max_h(window.viewport_size().height)).overflow_y_scroll().child(content);
            let fields = crate::inspect::tracked(fields, "wb-fields-top", crate::inspect::ScrollAxis::Y);
            div().flex_none().child(Card::new().padding(s.r_sm).child(div().flex().flex_col().gap(sp.s1).children(fold).child(fields)))
        });
        let right = if fields_top.is_some() { div().flex_1().min_w_0().h_full().flex().flex_col().gap(sp.s4).children(fields_top).child(right) } else { right };

        let guide = self.guide.clone();
        let close_guide = {
            let this = this.clone();
            move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                this.update(cx, |t, cx| {
                    t.guide_open = false;
                    cx.notify();
                })
            }
        };
        let side = guide.as_ref().filter(|_| layout.guide == GuideMode::Side).map(|g| {
            div().flex_none().w(s.inspector_w).h_full().min_h_0().child(guide_surface(guide_card(g, &this, close_guide.clone(), cx), false))
        });
        // Guida senza posto accanto: pannello a scomparsa a tutta altezza con velo (il clic fuori la chiude).
        let overlay = guide.as_ref().filter(|_| layout.guide == GuideMode::Overlay).map(|g| {
            let closer = this.clone();
            let activate: crate::components::OnClick = Box::new(move |_, _, cx| {
                closer.update(cx, |t, cx| {
                    t.guide_open = false;
                    cx.notify();
                })
            });
            let veil = Control::new("wb-guide-veil".into(), wl.guide_collapse.clone(), Role::Button).activate(Some(activate)).build(s.r_md, window, cx, |_, d| d.absolute().inset_0().bg(p.scrim).occlude());
            let panel = div().absolute().top_0().right_0().bottom_0().w(s.inspector_w).max_w_full().p(s.gutter).child(guide_surface(guide_card(g, &this, close_guide.clone(), cx), true));
            div().absolute().inset_0().child(veil).child(panel)
        });

        div()
            .relative()
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(sp.s4)
            .p(s.page_pad)
            .on_key_down(cx.listener(|_, ev: &KeyDownEvent, _, cx| {
                if super::bar::is_run_shortcut(&ev.keystroke) {
                    cx.emit(WorkbenchEvent::Run);
                    cx.stop_propagation();
                }
            }))
            .child(probe)
            .children(crumbs)
            .child(div().relative().flex_none().child(header))
            .child(div().flex_1().min_h_0().flex().gap(sp.s4).children(inspector).child(right).children(side))
            .children(overlay.map(|o| deferred(o).with_priority(1)))
    }
}

impl Workbench {
    fn classic_header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let p = *k.palette();
        let wl = &Labels::get(cx).workbench;
        let mut head = div().flex().items_center().gap(sp.s2).flex_none();
        if self.explanation.is_some() {
            head = head.child(div().type_style(k.theme.type_scale.small, None).text_color(p.fg2).child(wl.explain.clone())).child(
                Switch::new("wb-explain", self.explain_on, wl.explain.clone()).on_click(cx.listener(|t, _, _, cx| { // componente: Switch
                    t.explain_on = !t.explain_on;
                    cx.notify();
                })),
            );
        }
        for (i, (id, label)) in self.actions.iter().enumerate() {
            let id = id.clone();
            head = head.child(Button::new(("wb-action", i), label.clone()).on_click(cx.listener(move |_, _, _, cx| cx.emit(WorkbenchEvent::Command(id.clone()))))); // componente: Button
        }
        head = head.child(Button::new("wb-run", self.run_label.clone().unwrap_or_else(|| wl.run.clone())).primary().icon(IconName::Check).shortcut(wl.run_shortcut.clone()).on_click(cx.listener(|_, _, _, cx| cx.emit(WorkbenchEvent::Run)))); // componente: Button
        div()
            .flex()
            .items_end()
            .justify_between()
            .gap(sp.s4)
            .flex_none()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(sp.s1)
                    .min_w_0()
                    .child({ let t = self.title.clone(); div().type_style(k.theme.type_scale.display, None).font_weight(FontWeight::SEMIBOLD).text_color(p.fg).probe(|| Probe::new(Role::Heading).text(t).level(1)).child(self.title.clone()) })
                    .when_some(self.description.clone(), |d, t| d.child(div().type_style(k.theme.type_scale.body, None).text_color(p.fg2).child(t))),
            )
            .child(head)
    }

    fn result_area(&self, this: &Entity<Self>, mode: PanelMode, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let ready = matches!(self.state, PageState::Ready);
        let use_panels = !self.panels.is_empty();
        let body = match &self.state {
            PageState::Ready if use_panels && mode == PanelMode::Grid => panels::grid(&self.panels, cx).into_any_element(),
            PageState::Ready if use_panels => panels::tab(&self.panels, clamp_tab(self.selected, self.panels.len()), cx),
            PageState::Ready => self.current_view(cx),
            PageState::Loading => Card::new().child(div().flex().flex_col().gap(sp.s3).children((0..5usize).map(|i| Skeleton::new(("wb-sk", i)).h(k.theme.type_scale.body.size)))).into_any_element(),
            PageState::Empty { title, detail, .. } => {
                let e = EmptyState::new(title.clone());
                if let Some(d) = detail { e.detail(d.clone()) } else { e }.into_any_element()
            }
            PageState::Error { title, detail, .. } => {
                let e = ErrorState::new(title.clone()).action(Button::new("wb-retry", Labels::get(cx).common.retry.clone()).icon(IconName::RotateCcw).on_click({ // componente: Button
                    let this = this.clone();
                    move |_, _, cx| this.update(cx, |_, cx| cx.emit(WorkbenchEvent::Run))
                }));
                if let Some(d) = detail { e.detail(d.clone()) } else { e }.into_any_element()
            }
        };
        let readouts = (ready && !self.readouts.is_empty())
            .then(|| div().id("wb-readouts").flex().flex_none().flex_wrap().gap(sp.s3).children(self.readouts.iter().map(|r| div().flex().flex_none().child(r.tile()))));
        let tabbed = if use_panels { mode == PanelMode::Tabs } else { true };
        let tabs = (ready && tabbed && self.tab_count() > 1).then(|| {
            let this = this.clone();
            let titles: Vec<SharedString> = if use_panels { self.panels.iter().map(|p| p.title.clone()).collect() } else { {
                let wl = &Labels::get(cx).workbench;
                self.results.iter().map(|r| r.title.clone().unwrap_or_else(|| r.view.default_title(wl))).collect()
            } };
            Tabs::new("wb-tabs", titles, self.selected).on_select(move |i, _, cx| {
                this.update(cx, |t, cx| {
                    t.selected = i;
                    cx.notify();
                })
            })
        });
        let explain = self.explanation.clone().filter(|_| self.explain_on).map(|text| {
            Card::new().child(div().flex().flex_col().gap(sp.s2).child(div().type_style(k.theme.type_scale.title, None).font_weight(FontWeight::SEMIBOLD).child(Labels::get(cx).workbench.explanation.clone())).child(div().type_style(k.theme.type_scale.body, None).text_color(p.fg2).child(text)))
        });
        div()
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(sp.s3)
            .children(readouts)
            .children(tabs)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .gap(sp.s3)
                    .child(div().id("wb-result").flex_1().min_w_0().h_full().child(body))
                    .children(explain.map(|e| div().flex_none().w(s.inspector_w).h_full().overflow_hidden().child(e))),
            )
    }

    fn current_view(&self, cx: &App) -> AnyElement {
        let Some(tab) = self.results.get(clamp_tab(self.selected, self.results.len())) else {
            let l = Labels::get(cx);
            return EmptyState::new(l.common.no_results.clone()).detail(l.workbench.empty_hint.clone()).into_any_element();
        };
        let inner = view_body(&tab.view, true, cx);
        div().size_full().flex().flex_col().child(Card::new().fill().child(div().size_full().min_h_0().child(inner))).into_any_element()
    }
}

/// Altezza massima del blocco dei campi in alto: il 40 % della finestra, almeno 160 px, così l'esito sotto resta visibile.
/// Altezza minima del blocco dei campi.
const FIELDS_MIN_H: Pixels = px(160.);

pub(super) fn fields_max_h(window_h: Pixels) -> Pixels {
    (window_h * 0.4).max(FIELDS_MIN_H)
}

#[cfg(test)]
mod fields_tests {
    use gpui_kit::px;

    use super::fields_max_h;

    #[test]
    fn fields_block_is_proportional_to_the_window_with_a_floor() {
        assert_eq!(fields_max_h(px(1000.)), px(400.));
        assert_eq!(fields_max_h(px(600.)), px(240.));
        assert_eq!(fields_max_h(px(200.)), px(160.));
    }
}
