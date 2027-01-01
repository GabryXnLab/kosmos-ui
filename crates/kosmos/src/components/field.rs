use gpui_kit::component::input::{Input, InputContentType};
use gpui_kit::component::{Sizable, Size};
pub use gpui_kit::component::input::InputState;
use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use std::rc::Rc;

use super::field_chips::{example_chip, unit_chip};
use super::interact::focus_ring;
use super::text_purpose::{TextContent, TextPurpose};
use super::{IconButton, IconName, IconSource, icon, set_keyboard_target, use_example_visible};
use crate::{Elevation, Kosmos, Labels};
use crate::modules::FocusedField;
use crate::inspect::{Inspect, Probe, Role};

type UseExample = Rc<dyn Fn(&mut Window, &mut App)>;

/// Involucro dell'`Input` di gpui-component con altezza, raggio e bordo del tema. Lo stato lo possiede la vista.
#[derive(IntoElement)]
pub struct Field {
    state: Entity<InputState>,
    icon: Option<IconSource>,
    width: Option<Pixels>,
    invalid: bool,
    clearable: bool,
    revealable: bool,
    disabled: bool,
    full_width: bool,
    unit: Option<SharedString>,
    example: Option<SharedString>,
    on_use_example: Option<UseExample>,
    tall: bool,
    trailing: Option<AnyElement>,
    keyboard: bool,
    label: Option<SharedString>,
    purpose: TextPurpose,
    sensitive: bool,
}

impl Field {
    pub fn new(state: &Entity<InputState>) -> Self {
        Self { state: state.clone(), icon: None, width: None, invalid: false, clearable: false, revealable: false, disabled: false, full_width: false, unit: None, example: None, on_use_example: None, tall: false, trailing: None, keyboard: false, label: None, purpose: TextPurpose::Text, sensitive: false }
    }

    /// Campo da ricerca di pagina: 56 px, testo nel ruolo `lead`, icona di 21 px, raggio `r_lg` e superficie in rilievo
    /// (gradiente di card, filetto luminoso in alto e ombra `Elevation::Card`; piatta nei temi senza decorazioni).
    pub fn tall(mut self) -> Self {
        self.tall = true;
        self
    }

    /// Nome accessibile del campo (non visibile: lo legge l'ispettore e un lettore di schermo). Dentro un `LabeledField` non
    /// serve, il nome è la sua etichetta; da solo (ricerche, celle, campi in riga) lo dà l'app, di solito da `Labels`.
    pub fn label(mut self, l: impl Into<SharedString>) -> Self {
        self.label = Some(l.into());
        self
    }

    /// A cosa serve il campo, per la tastiera a schermo del sistema. Un campo mascherato è una password (o un PIN, se numerico)
    /// anche senza dirlo; se l'app lo smaschera da sé, senza `revealable`, deve dichiarare `Password`.
    pub fn purpose(mut self, purpose: TextPurpose) -> Self {
        self.purpose = purpose;
        self
    }

    /// Testo che la tastiera non deve ricordare né suggerire (numero di carta, dato sanitario). I segreti lo sono già.
    pub fn sensitive(mut self, sensitive: bool) -> Self {
        self.sensitive = sensitive;
        self
    }

    /// Opt-in alla tastiera a schermo (`KeyboardDock`): quando il campo ha il focus diventa il bersaglio dei tasti, finché un altro
    /// campo con opt-in non lo prende. Senza opt-in la tastiera non scrive qui.
    pub fn math_keyboard(mut self, on: bool) -> Self {
        self.keyboard = on;
        self
    }

    /// Elemento a destra del campo, dopo tutto il resto: per esempio `Kbd::new("/")`, il suggerimento della scorciatoia.
    pub fn trailing(mut self, el: impl IntoElement) -> Self {
        self.trailing = Some(el.into_any_element());
        self
    }

    /// Icona a sinistra (es. la lente di una ricerca).
    pub fn icon(mut self, name: impl Into<IconSource>) -> Self {
        self.icon = Some(name.into());
        self
    }

    /// Contenuto non valido: bordo `err`.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Per un campo mascherato (`InputState::masked(true)`): un occhio in coda mostra o nasconde il testo, ed è raggiungibile
    /// con Tab. Il campo torna mascherato da solo quando il focus esce dal campo e dall'occhio, o quando il valore si svuota.
    pub fn revealable(mut self) -> Self {
        self.revealable = true;
        self
    }

    /// Con del testo compare una «x» che svuota il campo (ricerche).
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Non modificabile: opacità ridotta e `Input` disabilitato. Dentro un `LabeledField` il motivo sta nella nota.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Larghezza piena con l'altezza di controllo fissa: da usare in una colonna (`flex_col`), dove il `flex_1` di
    /// default allargherebbe la base in verticale e schiaccerebbe l'altezza.
    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    /// Unità di misura a destra, dentro il campo, in `fg3` e monospazio.
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// Esempio da offrire: finché il campo non lo contiene compare «Usa l'esempio», che con un clic lo scrive nel campo.
    /// Il segnaposto attenuato lo imposti sullo stato (`InputState::placeholder`).
    pub fn example(mut self, example: impl Into<SharedString>) -> Self {
        self.example = Some(example.into());
        self
    }

    /// Chiamata dopo che «Usa l'esempio» ha riempito il campo (per rivalidare, ricalcolare).
    pub fn on_use_example(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_use_example = Some(Rc::new(f));
        self
    }

    pub fn width(mut self, w: Pixels) -> Self {
        self.width = Some(w);
        self
    }
}

impl RenderOnce for Field {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s, c) = (*k.palette(), k.theme.shape, k.theme.controls);
        // Il campo `tall` (la ricerca di pagina) è alto una riga e mezzo passo, con l'icona di poco più grande.
        let (h, radius) = if self.tall { (s.row_h + sp.s3, s.r_lg) } else { (s.control_h, c.field_radius.px(&s)) };
        let in_input = !self.disabled && self.state.read(cx).focus_handle(cx).contains_focused(window, cx);
        if in_input && self.keyboard {
            set_keyboard_target(&self.state, window, cx);
        }
        let content = TextContent::new(self.purpose, self.sensitive, self.revealable || self.state.read(cx).presentation().is_masked());
        if in_input {
            content.declare(&self.state.read(cx).focus_handle(cx), window);
        }
        // Per rimascherare serve sapere se il focus è nel campo o nell'occhio: la radice li contiene entrambi.
        let inside = self.revealable.then(|| window.use_keyed_state(("campo-rivela-focus", self.state.entity_id().as_u64() as usize), cx, |_, cx| cx.focus_handle()).read(cx).clone());
        // Il campo resta attivo anche col fuoco sull'occhio.
        let focused = in_input || (!self.disabled && inside.as_ref().is_some_and(|h| h.contains_focused(window, cx)));
        let raised = self.tall && p.has_surface_gradient();
        let off = |c: Hsla| if self.disabled { p.disabled_of(c, p.surface) } else { c };
        // `content_type`: senza, `Input` dà il valore ai lettori di schermo appena il campo è mostrato.
        let field = div()
            .flex()
            .items_center()
            .gap(sp.s2)
            .when_some(inside.as_ref(), |d, h| d.track_focus(h))
            .when(self.tall, |d| d.gap(sp.s3_5).px(sp.s4).relative())
            .h(h)
            .max_h(h) // flex_1 in una colonna altrimenti cresce in verticale
            .when(!self.tall, |d| d.px(sp.s3))
            .rounded(radius)
            .when(!raised, |d| d.bg(off(c.inset_bg.color(&p))))
            .when(raised, |d| d.bg(linear_gradient(180., linear_color_stop(off(p.gradient_top), 0.), linear_color_stop(off(p.gradient_bottom), 1.))))
            .when(self.tall, |d| d.shadow(p.shadow(Elevation::Card, s.card_shadow)))
            // Lo stesso anello dei controlli (nucleo), anche col focus dal mouse: in un campo il cursore di testo segue il focus.
            .when(focused, |d| d.child(focus_ring(&k, radius, self.invalid)))
            .when(in_input, |d| {
                let handle = self.state.read(cx).focus_handle(cx);
                d.child(canvas(move |bounds, _, cx| cx.set_global(FocusedField(handle, bounds)), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
            })
            .when(self.tall && p.top_highlight.a > 0., |d| d.child(div().absolute().top_0().left(radius).right(radius).h(s.hairline).bg(p.top_highlight)))
            .border_1()
            .border_color(off(if self.invalid { p.err } else if focused { p.accent } else { p.line_strong }))
            .probe(|| {
                let probe = Probe::new(Role::TextInput);
                // Di un segreto non si dice nulla, nemmeno la lunghezza.
                let probe = if content.is_secret() { probe } else { probe.text(self.state.read(cx).value()) };
                probe.focused(focused).interactive(true).invalid(self.invalid).label(self.label.clone().unwrap_or_default()).focusable(!self.disabled).disabled(self.disabled)
            })
            .type_style(if self.tall { k.theme.type_scale.lead } else { k.theme.type_scale.body }, None)
            .text_color(off(p.fg))
            .map(|d| match (self.width, self.full_width) {
                (Some(w), _) => d.w(w).flex_none(),
                (None, true) => d.w_full().flex_none(),
                (None, false) => d.flex_1().min_w(s.control_h * 4.),
            })
            .when_some(self.icon, |d, name| d.child(icon(name).size(if self.tall { s.icon + sp.s0_5 } else { s.icon }).color(off(p.fg3))))
            .child(div().flex_1().min_w_0().child(Input::new(&self.state).appearance(false).when(content.is_secret(), |i| i.content_type(InputContentType::Password)).disabled(self.disabled).when(self.tall, |i| i.with_size(Size::Large).type_style(k.theme.type_scale.lead, None))))
            .when_some(self.unit, |d, u| d.child(unit_chip(u, &k, &p)))
            .when_some(self.example.filter(|e| use_example_visible(&self.state.read(cx).value(), Some(e)) && !self.disabled), |d, e| {
                let (state, then) = (self.state.clone(), self.on_use_example.clone());
                let id = state.entity_id().as_u64() as usize;
                d.child(example_chip(id, Labels::get(cx).field.use_example.clone(), &k, &p, window, cx, move |w, cx| {
                    state.update(cx, |s, cx| s.set_value(e.clone(), w, cx));
                    if let Some(f) = &then {
                        f(w, cx);
                    }
                }))
            })
            .when(self.clearable && !self.disabled && !self.state.read(cx).value().is_empty(), |d| {
                let state = self.state.clone();
                d.child(
                    IconButton::new(("campo-svuota", state.entity_id().as_u64() as usize), IconName::X, Labels::get(cx).common.clear.clone())
                        .side(Some(s.control_h_xs))
                        .on_click(move |_, w, cx| state.update(cx, |s, cx| s.set_value("", w, cx))), // componente: IconButton
                )
            })
            .when(self.revealable, |d| {
                let (state, id) = (self.state.clone(), self.state.entity_id().as_u64() as usize);
                let shown = !state.read(cx).presentation().is_masked();
                let eye_id: ElementId = ("campo-rivela", id).into();
                if shown && (!inside.as_ref().is_some_and(|h| h.contains_focused(window, cx)) || state.read(cx).value().is_empty()) {
                    let state = state.clone();
                    window.defer(cx, move |w, cx| state.update(cx, |s, cx| s.set_masked(true, w, cx)));
                }
                let labels = &Labels::get(cx).field;
                let (name, label) = if shown { (IconName::EyeOff, labels.conceal.clone()) } else { (IconName::Eye, labels.reveal.clone()) };
                d.child(IconButton::new(eye_id, name, label).side(Some(s.control_h_xs)).active(shown).disabled(self.disabled).on_click(move |_, w, cx| state.update(cx, |s, cx| s.toggle_masked(w, cx)))) // componente: IconButton
            })
            .children(self.trailing);
        if content.is_secret() { crate::inspect::secret_area(field) } else { field.into_any_element() }
    }
}
