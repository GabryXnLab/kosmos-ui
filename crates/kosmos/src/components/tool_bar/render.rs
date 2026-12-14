use crate::tokens::mix;
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::logic::{self, LabelMode, Measure, Metrics};
use super::{OnSelect, ToolBar, ToolButton, ToolGroup};
use crate::panels::{PopupMenu, PopupMenuItem, menu_dropdown, menu_separator};
use crate::labels::fill;
use crate::components::interact::Control;
use crate::inspect::Role;
use crate::{IconName, Kosmos, Labels, TypeStyled, icon, tooltip};

impl RenderOnce for ToolBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let labels = Labels::get(cx).tool_bar.clone();
        let active = self.active.as_deref();
        let ids: Vec<Vec<&str>> = self.groups.iter().map(ToolGroup::ids).collect();
        let active_i = logic::active_group(&ids, active);
        let measures: Vec<Measure> = self.groups.iter().map(|g| Measure { label_chars: g.label.chars().count(), split: g.tools.len() > 1 }).collect();
        let sp = k.theme.space;
        let metrics = Metrics::from_tokens(&sp, &k.theme.shape, &k.theme.controls, k.theme.type_scale.small.size);
        let fit = match self.max_width {
            Some(w) => logic::fit(&measures, active_i, f32::from(w), &metrics),
            None => logic::Fit { labels: LabelMode::All, visible: vec![true; measures.len()] },
        };
        let on_select = self.on_select;
        let mut shown = Vec::new();
        let mut hidden: Vec<&ToolGroup> = Vec::new();
        for (i, g) in self.groups.iter().enumerate() {
            if !fit.visible[i] {
                hidden.push(g);
                continue;
            }
            let with_label = fit.labels == LabelMode::All || active_i == Some(i);
            let rep = logic::representative(&ids[i], active, g.remembered.as_deref()).map(|r| g.tools[r].clone());
            let Some(rep) = rep else { continue };
            let more_tip = fill(&labels.group_more, "group", &g.label);
            shown.push(group_pill(&self.id, i, g, rep, active_i == Some(i), with_label, more_tip, active, on_select.clone(), &k, window, cx).into_any_element());
        }
        let more = (!hidden.is_empty()).then(|| overflow_button(&self.id, &hidden, active, on_select, &k, labels.more.clone()));
        div().flex().items_center().flex_none().gap(sp.s2).children(shown).children(more)
    }
}

fn run(on_select: &Option<OnSelect>, id: &SharedString, w: &mut Window, cx: &mut App) {
    if let Some(f) = on_select {
        f(id, w, cx);
    }
}

/// Pillola: pulsante principale (icona del rappresentante, etichetta del gruppo) e, se ci sono altri strumenti, la freccia.
#[allow(clippy::too_many_arguments)]
fn group_pill(bar: &SharedString, i: usize, g: &ToolGroup, rep: ToolButton, on: bool, with_label: bool, more_tip: String, active: Option<&str>, on_select: Option<OnSelect>, k: &Kosmos, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let (p, s) = (*k.palette(), k.theme.shape);
    let sp = k.theme.space;
    let edge = if on { mix(p.surface, p.accent, 0.55) } else { p.line };
    let ink = if on { p.accent } else { p.fg };
    let id = |part: &str| ElementId::NamedInteger(format!("{bar}-{part}").into(), i as u64);
    let sc = rep.shortcut.clone();
    let rep_id = rep.id.clone();
    let on_select_main = on_select.clone();
    let (type_style, label_text, rep_icon) = (k.theme.type_scale.small, g.label.clone(), rep.icon.clone());
    let tip = tooltip(rep.label.clone(), sc.as_deref());
    let main = Control::new(id("main"), rep.label.clone(), Role::Button).selected(on).activate(Some(Box::new(move |_, w, cx| run(&on_select_main, &rep_id, w, cx)))).build(s.r_xs, window, cx, move |lv, d| {
        d.flex()
            .items_center()
            .justify_center()
            .h_full()
            .map(|d| if with_label { d.pl(sp.s2_5).pr(sp.s2_5).gap(sp.s1_5) } else { d.w(s.control_h_sm) })
            .type_style(type_style, None)
            .font_weight(FontWeight::MEDIUM)
            .text_color(ink)
            .bg(mix(transparent_black(), if on { p.soft_of(p.accent, p.surface) } else { p.hover }, lv.hover))
            .tooltip_show_delay(k.theme.motion.hover_open).tooltip(tip)
            .child(icon(rep_icon).color(if on { p.accent } else { p.fg2 }))
            .when(with_label, |d| d.child(label_text))
    });
    let menu = (g.tools.len() > 1).then(|| {
        let trigger = div()
            .id(id("drop"))
            .flex()
            .items_center()
            .justify_center()
            .h(s.control_h - s.hairline * 2.) // il contenitore del `Control` non ha altezza propria: h_full lasciava 13 px cliccabili
            .w(k.theme.controls.min_target)
            .border_l_1()
            .border_color(if on { mix(p.surface, p.accent, 0.30) } else { p.line })
            .tooltip_show_delay(k.theme.motion.hover_open).tooltip(tooltip(more_tip.clone(), None))
            .child(icon(IconName::ChevronDown).size(s.icon_sm).color(if on { p.accent } else { p.fg3 }));
        let tools = g.tools.clone();
        let active: Option<SharedString> = active.map(|a| a.to_owned().into());
        let menu_w = s.rail_w;
        menu_dropdown(trigger, more_tip, Anchor::TopLeft, move |m, _, _| menu_for(m, menu_w, &[(&tools[..], active.as_deref())], &on_select))
    });
    div()
        .flex()
        .flex_none()
        .items_center()
        .h(s.control_h)
        .overflow_hidden()
        .rounded(s.r_xs)
        .bg(if on { p.soft(p.accent) } else { p.raised })
        .border_1()
        .border_color(edge)
        .child(main)
        .children(menu)
}

fn overflow_button(bar: &SharedString, hidden: &[&ToolGroup], active: Option<&str>, on_select: Option<OnSelect>, k: &Kosmos, tip: SharedString) -> impl IntoElement {
    let (p, s) = (*k.palette(), k.theme.shape);
    let has_active = hidden.iter().any(|g| g.tools.iter().any(|t| active == Some(t.id.as_ref())));
    let trigger = div()
        .id(ElementId::Name(format!("{bar}-more").into()))
        .flex()
        .items_center()
        .justify_center()
        .size(s.control_h)
        .rounded(s.r_xs)
        .bg(p.raised)
        .border_1()
        .border_color(if has_active { mix(p.surface, p.accent, 0.55) } else { p.line })
        .tooltip_show_delay(k.theme.motion.hover_open).tooltip(tooltip(tip.clone(), None))
        .child(icon(IconName::Ellipsis).color(if has_active { p.accent } else { p.fg2 }));
    let menu_w = s.rail_w;
    let groups: Vec<Vec<ToolButton>> = hidden.iter().map(|g| g.tools.clone()).collect();
    let active: Option<SharedString> = active.map(|a| a.to_owned().into());
    menu_dropdown(trigger, tip, Anchor::TopRight, move |m, _, _| {
        let sections: Vec<(&[ToolButton], Option<&str>)> = groups.iter().map(|g| (&g[..], active.as_deref())).collect();
        menu_for(m, menu_w, &sections, &on_select)
    })
}

/// Voci di un menu: una sezione per gruppo, separate da un filetto.
fn menu_for(menu: PopupMenu, min_w: Pixels, sections: &[(&[ToolButton], Option<&str>)], on_select: &Option<OnSelect>) -> PopupMenu {
    let mut m = menu.min_w(min_w);
    for (n, (tools, active)) in sections.iter().enumerate() {
        if n > 0 {
            m = m.item(menu_separator());
        }
        for t in tools.iter() {
            m = m.item(menu_row(t.clone(), active.is_some_and(|a| a == t.id.as_ref()), on_select.clone()));
        }
    }
    m
}

fn menu_row(t: ToolButton, current: bool, on_select: Option<OnSelect>) -> PopupMenuItem {
    let id = t.id.clone();
    PopupMenuItem::element(move |_, cx| {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, ty, s) = (*k.palette(), k.theme.type_scale, k.theme.shape);
        div()
            .flex()
            .items_start()
            .gap(sp.s2_5)
            .w_full()
            .child(div().pt(s.hairline).child(icon(t.icon.clone()).color(if current { p.accent } else { p.fg2 })))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(sp.s1)
                    .child(div().type_style(ty.small, None).font_weight(FontWeight::MEDIUM).text_color(if current { p.accent } else { p.fg }).child(t.label.clone()))
                    .children(t.hint.clone().map(|h| div().type_style(ty.small, Some(ty.eyebrow.size)).text_color(p.fg3).child(h))),
            )
            .children(t.shortcut.clone().map(crate::Kbd::new))
    })
    .on_click(move |_, w, cx| run(&on_select, &id, w, cx)) // PopupMenuItem (gpui-component), non un componente Kosmos
}
