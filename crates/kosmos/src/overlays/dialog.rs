use std::rc::Rc;

use gpui_kit::component::{dialog::DialogEntrance, WindowExt};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::DialogCard;
use crate::{Button, ButtonVariant, Kosmos, Labels, safe_insets};

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;
type Dismiss = Rc<dyn Fn(&mut App)>;
type Check = Rc<dyn Fn(&mut Window, &mut App) -> bool>;

/// Spazio verticale che il dialog lascia a titolo, dettaglio, azioni, margini e al margine della `Root` di gpui-component:
/// il corpo scorre dentro quel che resta della finestra.
const BODY_MARGIN: Pixels = px(230.);
const BODY_MIN_H: Pixels = px(80.);

/// Altezza massima del corpo del dialog in una finestra alta `viewport_h`.
pub(crate) fn body_max_h(viewport_h: Pixels) -> Pixels {
    (viewport_h - BODY_MARGIN).max(BODY_MIN_H)
}

/// Posto del dialog con i margini sicuri: scostamento dall'alto (`None` = quello della `Root`), altezza del corpo e
/// larghezza massima (`None` = nessun limite oltre a quello della `Root`). A margini zero non cambia nulla.
pub(crate) fn dialog_frame(viewport: Size<Pixels>, safe: Edges<Pixels>) -> (Option<Pixels>, Pixels, Option<Pixels>) {
    if safe == Edges::default() {
        return (None, body_max_h(viewport.height), None);
    }
    let free_h = viewport.height - safe.top - safe.bottom;
    // La `Root` non conosce il margine basso: l'altezza del corpo sconta anche lo scostamento dall'alto.
    let offset = free_h / 10.;
    // Il dialog è centrato: il lato col margine maggiore decide per entrambi.
    let side = safe.left.max(safe.right);
    (Some(safe.top + offset), body_max_h(free_h - offset), Some(viewport.width - side * 2.))
}

/// Bottone del piede del dialog: esegue il gestore e chiude il dialog.
pub struct DialogAction {
    label: SharedString,
    variant: ButtonVariant,
    on_click: Option<Handler>,
    check: Option<Check>,
}

impl DialogAction {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self { label: label.into(), variant: ButtonVariant::Secondary, on_click: None, check: None }
    }

    pub fn primary(mut self) -> Self {
        self.variant = ButtonVariant::Primary;
        self
    }

    /// Bottone senza bordo (di solito «Annulla»).
    pub fn ghost(mut self) -> Self {
        self.variant = ButtonVariant::Ghost;
        self
    }

    pub fn danger(mut self) -> Self {
        self.variant = ButtonVariant::Danger;
        self
    }

    pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }

    /// Il bottone chiude (ed esegue `on_click`) solo se `f` restituisce `true`: con `false` il dialog resta aperto, di solito
    /// perché un campo del corpo non è valido e il corpo lo mostra. Senza `on_click`, il bottone è un «Salva» che chiude se valido.
    pub fn check(mut self, f: impl Fn(&mut Window, &mut App) -> bool + 'static) -> Self {
        self.check = Some(Rc::new(f));
        self
    }
}

/// Contenuto di un dialog modale: titolo, dettaglio, corpo libero e azioni. Il corpo scorre quando supera la finestra
/// (titolo e azioni restano fermi). Esc o clic sullo scrim lo chiudono.
pub struct Dialog {
    title: SharedString,
    detail: Option<SharedString>,
    body: Option<AnyElement>,
    actions: Vec<DialogAction>,
    width: Option<Pixels>,
    on_dismiss: Option<Dismiss>,
}

impl Dialog {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self { title: title.into(), detail: None, body: None, actions: Vec::new(), width: None, on_dismiss: None }
    }

    pub fn detail(mut self, d: impl Into<SharedString>) -> Self {
        self.detail = Some(d.into());
        self
    }

    pub fn body(mut self, el: impl IntoElement) -> Self {
        self.body = Some(el.into_any_element());
        self
    }

    /// Larghezza di questo dialog al posto di `Controls::dialog_w` (corpi con un elenco da leggere).
    pub fn width(mut self, w: Pixels) -> Self {
        self.width = Some(w);
        self
    }

    /// Chiamato quando il dialog si chiude senza passare da un bottone (Esc, clic sullo scrim); non parte dai bottoni.
    pub fn on_dismiss(mut self, f: impl Fn(&mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(f));
        self
    }

    pub fn actions(mut self, a: impl IntoIterator<Item = DialogAction>) -> Self {
        self.actions = a.into_iter().collect();
        self
    }
}

/// Apre un dialog; `build` si richiama a ogni disegno, quindi può leggere stato vivo.
pub fn open_dialog(window: &mut Window, cx: &mut App, build: impl Fn(&mut Window, &mut App) -> Dialog + 'static) {
    window.open_dialog(cx, move |shell, window, cx| {
        let k = *Kosmos::get(cx);
        let (p, s) = (*k.palette(), k.theme.shape);
        let d = build(window, cx);
        let actions = d.actions.into_iter().enumerate().map(|(i, a)| {
            Button::new(("dialog-act", i), a.label).variant(a.variant).on_click(move |_, w, cx| { // componente: Button
                if a.check.as_ref().is_some_and(|check| !check(w, cx)) {
                    return;
                }
                if let Some(f) = &a.on_click {
                    f(w, cx);
                }
                close_dialog(w, cx);
            })
        });
        let (margin_top, max_h, max_w) = dialog_frame(window.viewport_size(), safe_insets(window, cx));
        let on_dismiss = d.on_dismiss;
        let mut card = DialogCard::new(d.title).actions(actions).scroll_max_h(max_h);
        if let Some(t) = d.detail {
            card = card.detail(t);
        }
        if let Some(b) = d.body {
            card = card.body(b);
        }
        let content = card.content(cx);
        shell
            .when_some(margin_top, |d, y| d.margin_top(y))
            .when_some(max_w, |d, w| d.max_w(w))
            .entrance(DialogEntrance::FadeSlide)
            .close_button(false)
            .on_cancel(move |_, _, cx| {
                if let Some(f) = &on_dismiss {
                    f(cx);
                }
                true
            })
            .w(d.width.unwrap_or(s.bp_sm))
            .p(Pixels::ZERO)
            .bg(p.float)
            .border_color(p.line_strong)
            .rounded(s.r_win)
            .child(content)
    });
}

pub fn close_dialog(window: &mut Window, cx: &mut App) {
    window.close_dialog(cx);
}

/// Conferma sì/no. `danger` colora il bottone di conferma come azione distruttiva.
pub fn confirm(
    window: &mut Window,
    cx: &mut App,
    title: impl Into<SharedString>,
    detail: impl Into<SharedString>,
    confirm_label: impl Into<SharedString>,
    danger: bool,
    on_confirm: impl Fn(&mut Window, &mut App) + 'static,
) {
    let (title, detail, label) = (title.into(), detail.into(), confirm_label.into());
    let on_confirm: Handler = Rc::new(on_confirm);
    open_dialog(window, cx, move |_, cx| {
        let cancel = Labels::get(cx).common.cancel.clone();
        let f = on_confirm.clone();
        let ok = DialogAction::new(label.clone()).on_click(move |w, cx| f(w, cx)); // componente: DialogAction
        Dialog::new(title.clone())
            .detail(detail.clone())
            .actions([DialogAction::new(cancel), if danger { ok.danger() } else { ok.primary() }])
    });
}

#[cfg(test)]
mod tests {
    use gpui_kit::{Edges, px, size};

    use super::{DialogAction, body_max_h, dialog_frame};
    use crate::ButtonVariant;

    #[test]
    fn i_margini_sicuri_spostano_e_stringono_il_dialog() {
        let v = size(px(400.), px(800.));
        assert_eq!(dialog_frame(v, Edges::default()), (None, body_max_h(v.height), None));
        let (top, max_h, max_w) = dialog_frame(v, Edges { top: px(40.), right: px(0.), bottom: px(260.), left: px(20.) });
        assert_eq!((top, max_w), (Some(px(90.)), Some(px(360.))));
        assert_eq!(max_h, body_max_h(px(450.)));
    }

    #[test]
    fn il_corpo_scorre_nello_spazio_che_resta() {
        assert_eq!(body_max_h(px(900.)), px(670.));
        assert_eq!(body_max_h(px(200.)), px(80.));
    }

    #[test]
    fn check_e_opzionale() {
        assert!(DialogAction::new("Annulla").check.is_none());
        assert!(matches!(DialogAction::new("Annulla").ghost().variant, ButtonVariant::Ghost));
        assert!(DialogAction::new("Salva").primary().check(|_, _| false).check.is_some());
    }
}
