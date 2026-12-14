use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::{Dialog, DialogAction, open_dialog};

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;
use crate::{ConsequencesStyle, IconName, Kosmos, Labels, icon};

/// Conferma con titolo, spiegazione e, sotto, l'elenco di ciò che l'azione comporta (quanti dati spariscono, cosa non si
/// può annullare). Per il sì/no semplice basta [`super::confirm`].
pub struct Confirm {
    title: SharedString,
    detail: Option<SharedString>,
    consequences: Vec<SharedString>,
    heading: Option<SharedString>,
    confirm_label: Option<SharedString>,
    cancel_label: Option<SharedString>,
    danger: bool,
}

impl Confirm {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            detail: None,
            consequences: Vec::new(),
            heading: None,
            confirm_label: None,
            cancel_label: None,
            danger: false,
        }
    }

    pub fn detail(mut self, d: impl Into<SharedString>) -> Self {
        self.detail = Some(d.into());
        self
    }

    pub fn consequences(mut self, c: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.consequences = c.into_iter().map(Into::into).collect();
        self
    }

    /// Intestazione delle conseguenze, solo con lo stile `Bulleted` del preset.
    pub fn heading(mut self, h: impl Into<SharedString>) -> Self {
        self.heading = Some(h.into());
        self
    }

    pub fn confirm_label(mut self, l: impl Into<SharedString>) -> Self {
        self.confirm_label = Some(l.into());
        self
    }

    pub fn cancel_label(mut self, l: impl Into<SharedString>) -> Self {
        self.cancel_label = Some(l.into());
        self
    }

    /// Azione distruttiva: bottone di conferma `Danger` e conseguenze in tinta d'errore.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }
}

/// Apre la conferma; `on_confirm` parte solo con il bottone di conferma (Annulla, Esc e scrim chiudono e basta).
pub fn open_confirm(window: &mut Window, cx: &mut App, spec: Confirm, on_confirm: impl Fn(&mut Window, &mut App) + 'static) {
    let spec = Rc::new(spec);
    let on_confirm: Handler = Rc::new(on_confirm);
    open_dialog(window, cx, move |_, cx| {
        let k = *Kosmos::get(cx);
        let p = *k.palette();
        let f = on_confirm.clone();
        let l = Labels::get(cx);
        let confirm_label = spec.confirm_label.clone().unwrap_or_else(|| l.common.confirm.clone());
        let cancel_label = spec.cancel_label.clone().unwrap_or_else(|| l.common.cancel.clone());
        let heading = spec.heading.clone().unwrap_or_else(|| l.confirm.details.clone());
        let ok = DialogAction::new(confirm_label).on_click(move |w, cx| f(w, cx)); // componente: DialogAction
        let tone = if spec.danger { p.err } else { p.accent };
        let cancel = DialogAction::new(cancel_label);
        let mut d = Dialog::new(spec.title.clone())
            .actions([cancel, if spec.danger { ok.danger() } else { ok.primary() }]);
        if let Some(t) = &spec.detail {
            d = d.detail(t.clone());
        }
        if !spec.consequences.is_empty() {
            d = d.body(consequences_view(&spec, heading, tone, &k));
        }
        d
    });
}

fn consequences_view(spec: &Confirm, heading: SharedString, tone: Hsla, k: &Kosmos) -> Div {
    let (p, s, sp) = (*k.palette(), k.theme.shape, k.theme.space);
    match k.theme.controls.confirm_consequences {
        ConsequencesStyle::Boxed => div().flex().flex_col().gap(sp.s2).p(sp.s3).rounded(s.r_md).bg(p.soft(tone)).children(spec.consequences.iter().map(|c| {
            div()
                .flex()
                .items_start()
                .gap(sp.s2)
                .type_style(k.theme.type_scale.small, None)
                .text_color(p.fg2)
                .child(icon(IconName::TriangleAlert).size(s.icon * 0.9).color(tone))
                .child(div().flex_1().min_w_0().child(c.clone()))
        })),
        ConsequencesStyle::Bulleted => div()
            .flex()
            .flex_col()
            .gap(sp.s1_5)
            .child(div().type_style(k.theme.type_scale.small, None).text_color(p.fg3).child(heading))
            .children(spec.consequences.iter().map(|c| {
                div()
                    .flex()
                    .gap(sp.s2)
                    .type_style(k.theme.type_scale.body, None)
                    .text_color(p.fg2)
                    .child(div().text_color(p.fg3).child("·"))
                    .child(div().flex_1().min_w_0().child(c.clone()))
            })),
    }
}

#[cfg(test)]
mod tests {
    use super::Confirm;

    #[test]
    fn builder_keeps_consequences_and_labels() {
        let c = Confirm::new("Eliminare?").consequences(["a", "b"]).confirm_label("Elimina").cancel_label("Indietro").danger();
        assert_eq!(c.consequences.len(), 2);
        assert_eq!((c.confirm_label.as_deref(), c.cancel_label.as_deref(), c.danger), (Some("Elimina"), Some("Indietro"), true));
        let d = Confirm::new("x");
        assert_eq!((d.confirm_label, d.cancel_label, d.heading, d.danger), (None, None, None, false));
        assert_eq!(Confirm::new("x").heading("Effetti:").heading.as_deref(), Some("Effetti:"));
    }
}
