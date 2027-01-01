//! Tastierino numerico del PIN: dieci tasti tondi di vetro e il tasto che cancella.
//! Senza stato: il PIN lo tiene l'app, che riceve una cifra per tocco. Qui nessuna cifra premuta si conserva, si scrive
//! nei log o compare nell'ispettore e nell'accessibilità oltre all'etichetta fissa del suo tasto.

use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::GlassSurface;
use crate::components::interact::Control;
use crate::components::{IconSource, OnClick, TypeStyled, icon};
use crate::inspect::Role;
use crate::tokens::glass::Glass;
use crate::tokens::round::{PIN_DOT, ROUND, ROUND_GLYPH, ROUND_LARGE, ROUND_LARGE_GLYPH};
use crate::{Kosmos, Labels};

const ROWS: [[char; 3]; 3] = [['1', '2', '3'], ['4', '5', '6'], ['7', '8', '9']];

type OnDigit = Rc<dyn Fn(char, &mut Window, &mut App)>;
type OnDelete = Rc<dyn Fn(&mut Window, &mut App)>;

/// Tre colonne di tasti tondi, `0` al centro dell'ultima riga e la cancellazione alla sua destra.
///
/// Un tocco o un clic non spostano il fuoco: l'ultimo tasto premuto non resta segnato. Con Tab il fuoco si muove come
/// su ogni pulsante.
#[derive(IntoElement)]
pub struct PinPad {
    id: ElementId,
    on_digit: Option<OnDigit>,
    on_delete: Option<OnDelete>,
    on_confirm: Option<(SharedString, OnDelete)>,
    can_delete: bool,
    can_confirm: bool,
    large: bool,
    disabled: bool,
}

impl PinPad {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            on_digit: None,
            on_delete: None,
            on_confirm: None,
            can_delete: true,
            can_confirm: true,
            large: false,
            disabled: false,
        }
    }

    /// Una cifra da `'0'` a `'9'` per ogni tocco.
    pub fn on_digit(mut self, f: impl Fn(char, &mut Window, &mut App) + 'static) -> Self {
        self.on_digit = Some(Rc::new(f));
        self
    }

    /// Mostra il tasto che cancella l'ultima cifra.
    pub fn on_delete(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_delete = Some(Rc::new(f));
        self
    }

    /// Il tasto di conferma, pieno dell'accento, a destra dello `0`: la cancellazione passa a sinistra. `name` è ciò che
    /// si annuncia al posto della spunta.
    pub fn on_confirm(
        mut self,
        name: impl Into<SharedString>,
        f: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_confirm = Some((name.into(), Rc::new(f)));
        self
    }

    /// Falso finché non c'è niente da cancellare: il tasto resta visibile e spento.
    pub fn can_delete(mut self, yes: bool) -> Self {
        self.can_delete = yes;
        self
    }

    /// Falso finché il PIN è troppo corto: il tasto resta visibile, spento e senza accento.
    pub fn can_confirm(mut self, yes: bool) -> Self {
        self.can_confirm = yes;
        self
    }

    /// Tasti grandi, per chi mette il tastierino in basso sullo schermo di un dispositivo da tenere in mano.
    pub fn large(mut self) -> Self {
        self.large = true;
        self
    }

    /// Verifica in corso o attesa dopo troppi tentativi: i tasti restano visibili e non rispondono.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for PinPad {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let delete_label = Labels::get(cx).keyboard.backspace.clone();
        let (side, glyph) = if self.large {
            (ROUND_LARGE, ROUND_LARGE_GLYPH)
        } else {
            (ROUND, ROUND_GLYPH)
        };
        let pad = Pad {
            id: self.id,
            disabled: self.disabled,
            side,
        };
        let gap_x = if self.large { sp.s5 } else { sp.s4 };
        let row = || div().flex().gap(gap_x);

        let mut column = div().flex().flex_col().items_center().gap(sp.s3);
        for digits in ROWS {
            let keys: Vec<_> = digits
                .into_iter()
                .map(|d| pad.digit(d, self.on_digit.clone(), window, cx))
                .collect();
            column = column.child(row().children(keys));
        }
        let zero = pad.digit('0', self.on_digit.clone(), window, cx);
        let can_delete = self.can_delete;
        let delete = self.on_delete.map(|f| {
            let face = icon(IconSource::lucide("delete"))
                .size(glyph)
                .color(k.palette().fg);
            let key = Key {
                name: "cancella".into(),
                label: delete_label,
                enabled: can_delete,
                accent: false,
            };
            pad.key(
                key,
                face.into_any_element(),
                Box::new(move |_, w, cx| f(w, cx)),
                window,
                cx,
            )
        });
        let can_confirm = self.can_confirm;
        let confirm = self.on_confirm.map(|(label, f)| {
            let accent = can_confirm && !pad.disabled;
            let ink = if accent {
                k.palette().on_accent
            } else {
                k.palette().fg
            };
            let face = icon(IconSource::lucide("check")).size(glyph).color(ink);
            let key = Key {
                name: "conferma".into(),
                label,
                enabled: can_confirm,
                accent,
            };
            pad.key(
                key,
                face.into_any_element(),
                Box::new(move |_, w, cx| f(w, cx)),
                window,
                cx,
            )
        });
        // I posti vuoti tengono lo `0` sotto l'`8`.
        let blank = || div().flex_none().size(side).into_any_element();
        let (left, right) = match confirm {
            Some(confirm) => (delete.unwrap_or_else(blank), confirm),
            None => (blank(), delete.unwrap_or_else(blank)),
        };
        column.child(row().child(left).child(zero).child(right))
    }
}

struct Pad {
    id: ElementId,
    disabled: bool,
    side: Pixels,
}

struct Key {
    name: SharedString,
    label: SharedString,
    enabled: bool,
    accent: bool,
}

impl Pad {
    fn digit(
        &self,
        digit: char,
        on_digit: Option<OnDigit>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let k = *Kosmos::get(cx);
        let label: SharedString = digit.to_string().into();
        let style = if self.side > ROUND {
            k.theme.type_scale.display
        } else {
            k.theme.type_scale.title
        };
        let face = div()
            .type_style(style, None)
            .font_weight(FontWeight::MEDIUM)
            .tabular()
            .text_color(k.palette().fg)
            .child(label.clone())
            .into_any_element();
        let press = Box::new(move |_: &ClickEvent, w: &mut Window, cx: &mut App| {
            if let Some(f) = &on_digit {
                f(digit, w, cx)
            }
        });
        self.key(
            Key {
                name: label.clone(),
                label,
                enabled: true,
                accent: false,
            },
            face,
            press,
            window,
            cx,
        )
    }

    fn key(
        &self,
        key: Key,
        face: AnyElement,
        press: OnClick,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let p = *Kosmos::get(cx).palette();
        let side = self.side;
        let id = ElementId::NamedChild(self.id.clone().into(), key.name);
        let glass = GlassSurface::new(ElementId::NamedChild(id.clone().into(), "glass".into()))
            .kind(Glass::Pill)
            .size(side)
            .flex()
            .items_center()
            .justify_center()
            // Il pieno sta dentro il vetro: l'ombra della superficie resta.
            .when(key.accent, |g| {
                g.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .rounded(side / 2.)
                        .bg(p.accent),
                )
            })
            .child(face);
        let dim = p.state.disabled;
        Control::new(id, key.label, Role::Button)
            .disabled(self.disabled || !key.enabled)
            .activate(Some(press))
            .build(side / 2., window, cx, move |lv, d| {
                d.flex_none()
                    .size(side)
                    .rounded(side / 2.)
                    .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
                    .when(lv.disabled, |d| d.opacity(dim))
                    .child(glass)
            })
            .into_any_element()
    }
}

/// I pallini del PIN: pieni per le cifre scritte, ad anello per i posti che mancano. Senza stato e senza cifre: chi lo
/// usa gli dice solo quanti, e ne dà il nome a parole accanto.
#[derive(IntoElement)]
pub struct PinDots {
    filled: usize,
    slots: usize,
}

impl PinDots {
    pub fn new(filled: usize, slots: usize) -> Self {
        Self {
            filled,
            slots: slots.max(filled),
        }
    }
}

impl RenderOnce for PinDots {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let p = *k.palette();
        div()
            .flex()
            .flex_wrap()
            .justify_center()
            .gap(k.theme.space.s4)
            .children((0..self.slots).map(|i| {
                let dot = div().flex_none().size(PIN_DOT).rounded_full().border_2();
                if i < self.filled {
                    dot.border_color(p.accent).bg(p.accent)
                } else {
                    dot.border_color(p.fg2)
                }
            }))
    }
}
