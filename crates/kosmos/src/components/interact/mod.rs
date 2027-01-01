//! Nucleo dell'interazione (CONTRATTI §C3): l'unico posto della libreria dove compaiono clic, hover, cursore, focus,
//! ordine di tabulazione e ruolo di accessibilità. Poggia sul `Button` senza stile di gpui-base (focus, `tab_index`,
//! ruolo, `aria_*`, Invio e Spazio); un controllo dà id, etichetta, ruolo e stato e riceve i [`Levels`] con cui
//! colorarsi dai token. Il nucleo aggiunge da sé i livelli animati di hover e pressione, l'anello di focus da
//! tastiera fuori dal layout, il disabilitato (niente clic, fuori dalla tabulazione ma annunciato), il nodo
//! dell'ispettore e lo stato forzato del collaudo ([`set_forced`], `KOSMOS_FORCE_STATE`).

mod decor;
mod force;
mod group;
mod touch_press;
#[cfg(test)]
mod touch_press_tests;

pub(crate) use decor::focus_ring;

pub use force::{ForcedState, force_for, forced, set_forced};
pub use group::{FocusGroup, GroupArrows};

use gpui_kit::base::Button as Base;
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{OnClick, hover_level, press_level};
use crate::Kosmos;
use crate::inspect::{Inspect, Probe, Role};

/// `true` se l'ultimo tasto è l'«indietro» di sistema (`XF86Back`): per GPUI è tastiera, ma non è navigazione a fuoco
/// e l'anello non deve comparire.
struct BackKey(bool);

impl Global for BackKey {}

pub(crate) fn watch_back_key(cx: &mut App) {
    if cx.has_global::<BackKey>() {
        return;
    }
    cx.set_global(BackKey(false));
    cx.intercept_keystrokes(|e, _, cx| cx.global_mut::<BackKey>().0 = e.keystroke.key == "back").detach();
}

/// Lo stato da disegnare in questo fotogramma: livelli 0-1 già animati in `motion.fast`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Levels {
    pub hover: f32,
    pub press: f32,
    /// Focus da tastiera (l'anello lo disegna il nucleo; il controllo può solo tenerne conto).
    pub focus: bool,
    pub disabled: bool,
    pub selected: bool,
}

/// Il fuoco del controllo `id`, stato tenuto finché lo si chiede a ogni fotogramma: lo usano [`Control`] e chi da fuori
/// deve sapere se quel controllo è a fuoco.
pub(crate) fn control_focus(id: &ElementId, window: &mut Window, cx: &mut App) -> FocusHandle {
    window.use_keyed_state(ElementId::NamedChild(id.clone().into(), "focus".into()), cx, |_, cx| cx.focus_handle()).read(cx).clone()
}

/// Un controllo attivabile: id ed etichetta accessibile obbligatori, ruolo e stato.
pub(crate) struct Control {
    id: ElementId,
    label: SharedString,
    role: Role,
    disabled: bool,
    selected: bool,
    busy: bool,
    checked: Option<bool>,
    on_click: Option<OnClick>,
    take_focus: bool,
    roving: bool,
    ring: Ring,
    ring_color: Option<Hsla>,
    own_press: bool,
    keep_focus: bool,
    value: Option<SharedString>,
    name: Option<SharedString>,
    level: Option<u8>,
}

/// Dove sta l'anello di focus rispetto al controllo: fuori dal bordo (default) o dentro, per i controlli che stanno in
/// una traccia (Segmented) o su una linea (Tabs: `clear_bottom` lascia libero l'indicatore attivo).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Ring {
    Outside,
    Inside { clear_bottom: Pixels },
}

/// Scostamenti `(alto, lati, basso)` dell'anello dai bordi del controllo, positivi verso l'esterno; `out` = distanza + spessore.
pub(crate) fn ring_edges(ring: Ring, out: Pixels) -> (Pixels, Pixels, Pixels) {
    match ring {
        Ring::Outside => (out, out, out),
        Ring::Inside { clear_bottom } => (Pixels::ZERO, Pixels::ZERO, -clear_bottom),
    }
}

impl Control {
    pub(crate) fn new(id: ElementId, label: SharedString, role: Role) -> Self {
        Self { id, label, role, disabled: false, selected: false, busy: false, checked: None, on_click: None, take_focus: false, roving: false, ring: Ring::Outside, ring_color: None, own_press: false, keep_focus: false, value: None, name: None, level: None }
    }

    /// Il controllo disegna da sé la pressione con `Levels::press` (fondo del bottone, colore del link, cursore dello slider):
    /// il nucleo non stende il suo velo.
    pub(crate) fn own_press(mut self) -> Self {
        self.own_press = true;
        self
    }

    /// Toccarlo non sposta il focus: il tasto di un tastierino scrive nel campo che ce l'ha già.
    pub(crate) fn keep_focus(mut self) -> Self {
        self.keep_focus = true;
        self
    }

    /// Valore corrente annunciato accanto al nome (slider): nell'ispettore `label` = nome, `text` = valore.
    pub(crate) fn value(mut self, v: impl Into<SharedString>) -> Self {
        self.value = Some(v.into());
        self
    }

    /// Nome accessibile composto (titolo, stato, conteggio) quando `text` deve restare il titolo: nell'ispettore `label` = nome.
    pub(crate) fn named(mut self, n: impl Into<SharedString>) -> Self {
        self.name = Some(n.into());
        self
    }

    /// Profondità del nodo in un albero (nodo dell'ispettore).
    pub(crate) fn level(mut self, l: u8) -> Self {
        self.level = Some(l);
        self
    }

    /// Anello dentro il controllo invece che fuori: non sfonda la traccia che lo contiene.
    pub(crate) fn ring_inside(mut self, clear_bottom: Pixels) -> Self {
        self.ring = Ring::Inside { clear_bottom };
        self
    }

    /// Anello di questo colore, tutto dentro il riempimento (rientra di `focus_ring_w`): per un controllo il cui
    /// riempimento regge l'accento o la traccia ha il colore dell'anello, dove l'anello sul bordo sparirebbe.
    pub(crate) fn ring_color(mut self, c: Option<Hsla>) -> Self {
        self.ring_color = c;
        self
    }

    pub(crate) fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self
    }

    pub(crate) fn selected(mut self, s: bool) -> Self {
        self.selected = s;
        self
    }

    /// Operazione in corso: resta a fuoco e annunciato ma non emette clic.
    pub(crate) fn busy(mut self, b: bool) -> Self {
        self.busy = b;
        self
    }

    /// Stato di un interruttore o di una casella (nodo dell'ispettore).
    pub(crate) fn checked(mut self, c: bool) -> Self {
        self.checked = Some(c);
        self
    }

    /// Porta il focus su questo controllo al disegno: per chi ha il focus su un fratello che si spegne.
    pub(crate) fn take_focus(mut self, t: bool) -> Self {
        self.take_focus = t;
        self
    }

    /// Voce di un [`FocusGroup`]: una sola fermata di Tab per il gruppo, frecce fra le voci. Fuori da un gruppo non cambia nulla.
    pub(crate) fn roving(mut self) -> Self {
        self.roving = true;
        self
    }

    pub(crate) fn activate(mut self, f: Option<OnClick>) -> Self {
        self.on_click = f;
        self
    }

    /// Livelli del fotogramma, maniglia del focus, fermata di tabulazione del gruppo e gestori di hover e pressione.
    #[allow(clippy::type_complexity, reason = "i due gestori sono `impl Fn` di hover_level e press_level: un alias non li nomina")]
    fn live(&self, window: &mut Window, cx: &mut App) -> (Levels, FocusHandle, Option<bool>, bool, impl Fn(&bool, &mut Window, &mut App) + 'static + use<>, impl Fn(bool, &mut Window, &mut App) + Clone + 'static + use<>) {
        let force = forced(&self.id);
        let disabled = self.disabled || force == Some(ForcedState::Disabled);
        // Occupato: nessun segnale di controllo cliccabile (mano, hover, pressione), ma resta a fuoco e annunciato.
        let inert = disabled || self.busy;
        let (hover, on_hover) = hover_level(&self.id, window, cx);
        let (press, set_press) = press_level(&self.id, window, cx);
        let handle = control_focus(&self.id, window, cx);
        if self.take_focus && !disabled {
            handle.focus(window, cx);
        }
        let tab_stop = if self.roving { group::join(&handle, self.selected, disabled) } else { None };
        let keyboard_focus = handle.is_focused(window) && window.last_input_was_keyboard() && !cx.try_global::<BackKey>().is_some_and(|b| b.0);
        let levels = Levels {
            hover: if inert { 0. } else if matches!(force, Some(ForcedState::Hover | ForcedState::Press)) { 1. } else { hover },
            press: if inert { 0. } else if force == Some(ForcedState::Press) { 1. } else { press },
            focus: !disabled && (keyboard_focus || force == Some(ForcedState::Focus)),
            disabled,
            selected: self.selected,
        };
        (levels, handle, tab_stop, inert, on_hover, set_press)
    }

    /// Dopo lo stile: nodo dell'ispettore (che legge i bordi), velo della pressione e anello di focus concentrico a `radius`.
    fn finish<E: ParentElement + Styled + IntoElement>(self, el: E, levels: Levels, handle: &FocusHandle, radius: Pixels, window: &Window, cx: &App) -> E {
        let k = *Kosmos::get(cx);
        let c = k.theme.controls;
        let probe = {
            let (id, label, role, selected, busy, checked, value, disabled) = (self.id, self.label, self.role, self.selected, self.busy, self.checked, self.value, levels.disabled);
            let (name, level) = (self.name, self.level);
            let focused = handle.is_focused(window);
            move || {
                let p = Probe::new(role).id(&id).interactive(true).focusable(!disabled).disabled(disabled).selected(selected).busy(busy).focused(focused);
                let p = match value {
                    Some(v) => p.label(label).text(v),
                    None => p.text(label),
                };
                let p = match name {
                    Some(n) => p.label(n),
                    None => p,
                };
                let p = match level {
                    Some(l) => p.level(l),
                    None => p,
                };
                match checked {
                    Some(c) => p.checked(c),
                    None => p,
                }
            }
        };
        let ring_out = k.theme.shape.stroke + c.focus_ring_w;
        let ring_color = self.ring_color.unwrap_or(k.palette().accent);
        let (mut edge_y, mut edge_x, mut edge_b) = ring_edges(self.ring, ring_out);
        if self.ring_color.is_some() {
            (edge_y, edge_x, edge_b) = (edge_y - c.focus_ring_w, edge_x - c.focus_ring_w, edge_b - c.focus_ring_w);
        }
        let ring_radius = if self.ring == Ring::Outside { radius + ring_out } else { radius };
        el.probe(probe)
            .when(!self.own_press && levels.press > 0., |d| d.child(decor::press_veil(&k, radius, levels.press)))
            .when(levels.focus, |d| d.child(decor::ring((edge_y, edge_x, edge_b), ring_radius, c.focus_ring_w, ring_color)))
    }

    /// La radice interattiva: `style` la veste dai token con i [`Levels`] del fotogramma; dopo lo stile il nucleo
    /// aggiunge il nodo dell'ispettore, il velo della pressione (salvo [`Control::own_press`]) e l'anello di focus.
    pub(crate) fn build(mut self, radius: Pixels, window: &mut Window, cx: &mut App, style: impl FnOnce(Levels, Base) -> Base) -> Base {
        let (levels, handle, tab_stop, inert, on_hover, set_press) = self.live(window, cx);
        let on_click = self.on_click.take().filter(|_| !inert);
        let touch = (!inert).then(|| touch_press::layer(&self.id, set_press.clone(), window, cx));
        let (down, up, up_out, key_down, key_up) = (set_press.clone(), set_press.clone(), set_press.clone(), set_press.clone(), set_press);
        let keep_focus = self.keep_focus;
        let base = Base::new(self.id.clone())
            .track_focus(&handle)
            .when_some(tab_stop, |b, stop| b.tab_stop(stop))
            .role(a11y_role(self.role))
            .accessibility_label(self.label.clone())
            .disabled(levels.disabled)
            .selected(self.selected)
            .when(!inert, |d| {
                d.cursor_pointer()
                    .on_hover(on_hover)
                    .on_mouse_down(MouseButton::Left, move |_, w, cx| {
                        if keep_focus {
                            w.prevent_default();
                        }
                        down(true, w, cx)
                    })
                    .on_mouse_up(MouseButton::Left, move |_, w, cx| up(false, w, cx))
                    .on_mouse_up_out(MouseButton::Left, move |_, w, cx| up_out(false, w, cx))
                    .on_key_down(move |e, w, cx| {
                        if !e.is_held && is_activation_key(&e.keystroke) {
                            key_down(true, w, cx)
                        }
                    })
                    .on_key_up(move |e, w, cx| {
                        if is_activation_key(&e.keystroke) {
                            key_up(false, w, cx)
                        }
                    })
            })
            .when_some(on_click, |d, f| d.on_click(move |e, w, cx| f(e, w, cx)));
        let el = style(levels, base);
        self.finish(el, levels, &handle, radius, window, cx).children(touch)
    }

    /// Per un controllo che ha già la sua radice d'accessibilità e la sua tastiera (lo slider di gpui-base): il nucleo
    /// avvolge `inner` in un contenitore con hover, pressione (anche sul cursore, che ferma il clic), nodo dell'ispettore,
    /// velo e anello, e gli passa la maniglia del focus, già fermata di tabulazione se il controllo è attivo.
    pub(crate) fn wrap<E: IntoElement>(self, radius: Pixels, window: &mut Window, cx: &mut App, inner: impl FnOnce(Levels, &FocusHandle) -> E) -> Stateful<Div> {
        let (levels, handle, _, inert, on_hover, set_press) = self.live(window, cx);
        let handle = handle.tab_stop(!levels.disabled);
        let touch = (!inert).then(|| touch_press::layer(&self.id, set_press.clone(), window, cx));
        let (down, up, up_out) = (set_press.clone(), set_press.clone(), set_press);
        let el = div()
            .id(self.id.clone())
            .when(!inert, |d| {
                d.on_hover(on_hover)
                    .capture_any_mouse_down(move |e, w, cx| {
                        if e.button == MouseButton::Left {
                            down(true, w, cx)
                        }
                    })
                    .on_mouse_up(MouseButton::Left, move |_, w, cx| up(false, w, cx))
                    .on_mouse_up_out(MouseButton::Left, move |_, w, cx| up_out(false, w, cx))
            })
            .child(inner(levels, &handle));
        self.finish(el, levels, &handle, radius, window, cx).children(touch)
    }
}

/// Invio e Spazio attivano un controllo da tastiera: la pressione si disegna come col mouse.
fn is_activation_key(k: &Keystroke) -> bool {
    matches!(k.key.as_str(), "enter" | "space")
}

fn a11y_role(r: Role) -> gpui_kit::Role {
    use gpui_kit::Role as A;
    match r {
        Role::Checkbox => A::CheckBox,
        Role::Switch => A::Switch,
        Role::Tab => A::Tab,
        Role::ListItem => A::ListItem,
        Role::Slider => A::Slider,
        Role::TextInput => A::TextInput,
        Role::Heading => A::Heading,
        Role::Alert => A::Alert,
        Role::Link => A::Link,
        Role::Radio => A::RadioButton,
        Role::RadioGroup => A::RadioGroup,
        Role::Combobox => A::ComboBox,
        Role::SpinButton => A::SpinButton,
        Role::Image => A::Image,
        Role::DropZone => A::Button,
        Role::List => A::List,
        Role::Table => A::Table,
        Role::ColumnHeader => A::ColumnHeader,
        Role::Field => A::Group,
        Role::Button | Role::Toggle | Role::Card | Role::Pill => A::Button,
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::{Ring, ring_edges};
    use crate::presets::{athena, riftgate_mono};

    /// L'anello interno non esce dal controllo (né dalla traccia che lo contiene) e lascia libero l'indicatore; quello
    /// esterno sporge di distanza + spessore dei token.
    #[test]
    fn inside_ring_stays_in_the_box_and_clears_the_indicator() {
        for t in [athena(), riftgate_mono()] {
            let out = t.shape.stroke + t.controls.focus_ring_w;
            assert_eq!(ring_edges(Ring::Outside, out), (out, out, out));
            let (top, side, bottom) = ring_edges(Ring::Inside { clear_bottom: px(2.) }, out);
            assert!(top <= px(0.) && side <= px(0.), "non sporge");
            assert_eq!(bottom, px(-2.), "sopra l'indicatore di 2 px");
        }
    }
}

#[cfg(test)]
mod prove_back {
    use super::{BackKey, watch_back_key};
    use gpui_kit::{KeyDownEvent, Keystroke, Render, TestAppContext, VisualTestContext, div, prelude::*};

    struct Vuota;

    impl Render for Vuota {
        fn render(&mut self, _: &mut gpui_kit::Window, _: &mut gpui_kit::Context<Self>) -> impl IntoElement {
            div()
        }
    }

    /// Per GPUI `XF86Back` è tastiera: senza questo segno l'anello si accenderebbe dopo «indietro».
    #[gpui_kit::test]
    fn solo_l_indietro_spegne_l_anello(cx: &mut TestAppContext) {
        cx.update(watch_back_key);
        let finestra = cx.add_window(|_, _| Vuota);
        let mut vcx = VisualTestContext::from_window(finestra.into(), cx);
        for (tasto, atteso) in [("back", true), ("tab", false)] {
            let keystroke = Keystroke::parse(tasto).expect("tasto");
            vcx.simulate_event(KeyDownEvent { keystroke, is_held: false, prefer_character_input: false });
            assert_eq!(vcx.update(|_, cx| cx.global::<BackKey>().0), atteso, "{tasto}");
        }
    }
}
