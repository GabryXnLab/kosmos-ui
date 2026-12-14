//! Disegno di `SettingsSchema`: i dati del catalogo sotto l'etichetta (origine, rischio, costo, gesto, ambiti), sotto la
//! riga l'attesa del gesto e la cronologia, in cima il riepilogo delle impostazioni allentate.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{Entry, Gesture, RiskLevel, SchemaLabels, SettingScope, SettingsSchema, ValueOrigin};
use crate::TypeStyled;
use crate::labels::{Labels, fill};
use crate::{Button, ButtonSize, Callout, IconName, Kosmos, Pill, Tone};

pub(super) fn scope_label(s: SettingScope, l: &SchemaLabels) -> SharedString {
    match s {
        SettingScope::All => l.scope_all.clone(),
        SettingScope::Host => l.scope_host.clone(),
        SettingScope::Project => l.scope_project.clone(),
        SettingScope::Live => l.scope_live.clone(),
    }
}

pub(super) fn risk_label(r: RiskLevel, l: &SchemaLabels) -> SharedString {
    match r {
        RiskLevel::None => l.risk_none.clone(),
        RiskLevel::Low => l.risk_low.clone(),
        RiskLevel::Medium => l.risk_medium.clone(),
        RiskLevel::High => l.risk_high.clone(),
    }
}

fn gesture_label(g: Gesture, l: &SchemaLabels) -> SharedString {
    match g {
        Gesture::Confirm => l.gesture_confirm.clone(),
        Gesture::Fingerprint => l.gesture_fingerprint.clone(),
        Gesture::Passkey => l.gesture_passkey.clone(),
    }
}

fn origin_text(o: &ValueOrigin, l: &SchemaLabels) -> SharedString {
    match o {
        ValueOrigin::Default => l.origin_default.clone(),
        ValueOrigin::Scope(s) => fill(&l.origin, "from", scope_label(*s, l)).into(),
        ValueOrigin::Other(t) => fill(&l.origin, "from", t).into(),
    }
}

/// Sotto l'etichetta: pill di origine, rischio, costo e gesto, «Cronologia (n)», poi spiegazione del rischio e ambiti.
pub(super) fn meta(schema: &WeakEntity<SettingsSchema>, i: usize, _: &mut Window, cx: &mut App) -> AnyElement {
    let Some(schema) = schema.upgrade() else { return div().into_any_element() };
    let e: &Entry = &schema.read(cx).entries[i];
    let k = *Kosmos::get(cx);
    let (sp, p) = (k.theme.space, *k.palette());
    let l = Labels::get(cx).settings_schema.clone();
    let risk = e.risk_now();
    let origin = Pill::new(origin_text(&e.origin, &l));
    let risk_pill = risk.as_ref().map(|r| Pill::new(risk_label(r.level, &l)).tone(r.level.tone()));
    let cost = e.cost.clone().map(Pill::new);
    let gesture = e.gesture.map(|g| Pill::new(gesture_label(g, &l)).icon(IconName::Lock));
    let hist = (!e.history.is_empty()).then(|| {
        let s = schema.clone();
        Button::new(SharedString::from(format!("schema-{}-hist", e.key)), fill(&l.history, "n", e.history.len()))
            .ghost()
            .size(ButtonSize::Sm)
            .icon(IconName::Clock)
            .on_click(move |_, _, cx| s.update(cx, |t, cx| t.toggle_history(i, cx))) // componente: Button
    });
    let scopes = (!e.scopes.is_empty()).then(|| fill(&l.scopes, "list", e.scopes.iter().map(|s| scope_label(*s, &l)).collect::<Vec<_>>().join(" · ")));
    let small = |c: Hsla, t: SharedString| div().type_style(k.theme.type_scale.small, None).text_color(c).child(t);
    div()
        .flex()
        .flex_col()
        .gap(sp.s1)
        .pt(sp.s1)
        .child(div().flex().flex_wrap().items_center().gap(sp.s2).child(origin).children(risk_pill).children(cost).children(gesture).children(hist))
        .children(risk.and_then(|r| r.text).map(|t| small(p.fg2, t)))
        .children(scopes.map(|t| small(p.fg3, t.into())))
        .into_any_element()
}

/// Sotto la riga: attesa del gesto (con «Annulla») e, se aperta, la cronologia con «Ripristina» per voce.
pub(super) fn below(schema: &WeakEntity<SettingsSchema>, i: usize, _: &mut Window, cx: &mut App) -> AnyElement {
    let Some(schema) = schema.upgrade() else { return div().into_any_element() };
    let e: &Entry = &schema.read(cx).entries[i];
    let k = *Kosmos::get(cx);
    let (sp, p) = (k.theme.space, *k.palette());
    let labels = Labels::get(cx);
    let (l, cancel) = (labels.settings_schema.clone(), labels.common.cancel.clone());
    let pending = e.pending.as_ref().map(|v| {
        let level = e.risk.as_ref().map_or(RiskLevel::None, |f| f(v).level);
        let s = schema.clone();
        let key = e.key.clone();
        Callout::new(Tone::Warn)
            .icon(IconName::Lock)
            .title(e.gesture.map(|g| gesture_label(g, &l)).unwrap_or_default())
            .text(fill(&l.pending, "risk", risk_label(level, &l)))
            .action(Button::new(SharedString::from(format!("schema-{}-cancel", e.key)), cancel).size(ButtonSize::Sm).on_click(move |_, _, cx| s.update(cx, |t, cx| t.confirm(&key, false, cx)))) // componente: Button
    });
    let history = e.history_open.then(|| {
        let rows = e.history.iter().map(|h| {
            let (s, id) = (schema.clone(), h.id.clone());
            let who = h.by.clone().map(|b| div().type_style(k.theme.type_scale.small, None).text_color(p.fg3).child(b));
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(sp.s3)
                .py(sp.s1)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(sp.s3)
                        .min_w_0()
                        .child(div().type_style(k.theme.type_scale.small, None).text_color(p.fg3).child(crate::mono_number(&h.when, k.theme.fonts.mono)))
                        .child(div().type_style(k.theme.type_scale.body, None).text_color(p.fg).child(h.value.clone()))
                        .children(who),
                )
                .child(
                    Button::new(SharedString::from(format!("schema-{}-rb-{}", e.key, h.id)), l.rollback.clone())
                        .ghost()
                        .size(ButtonSize::Sm)
                        .icon(IconName::RotateCcw)
                        .on_click(move |_, _, cx| s.update(cx, |t, cx| t.rollback(i, id.clone(), cx))), // componente: Button
                )
        });
        div().flex().flex_col().pl(sp.s3).border_l_2().border_color(p.line).children(rows)
    });
    if pending.is_none() && history.is_none() {
        return div().into_any_element();
    }
    div().flex().flex_col().gap(sp.s2).pt(sp.s2).children(pending).children(history).into_any_element()
}

impl Render for SettingsSchema {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let l = &Labels::get(cx).settings_schema;
        let loose: Vec<SharedString> = self.entries.iter().filter(|e| e.loosened()).map(|e| e.label.clone()).collect();
        let summary = (!loose.is_empty()).then(|| {
            let title: SharedString = if loose.len() == 1 { l.loosened_one.clone() } else { fill(&l.loosened, "n", loose.len()).into() };
            div().w_full().max_w(k.theme.shape.control_h * 20.).mx_auto().child(Callout::new(Tone::Warn).icon(IconName::ShieldAlert).title(title).text(loose.join(" · ")))
        });
        div().flex().flex_col().gap(k.theme.space.s4).w_full().children(summary).child(self.form.clone())
    }
}
