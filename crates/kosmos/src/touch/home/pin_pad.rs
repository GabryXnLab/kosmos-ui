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
use crate::tokens::round::{ROUND, ROUND_GLYPH};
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
    disabled: bool,
}

impl PinPad {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), on_digit: None, on_delete: None, disabled: false }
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
        let pad = Pad { id: self.id, disabled: self.disabled };

        let mut column = div().flex().flex_col().items_center().gap(sp.s3);
        for row in ROWS {
            let keys: Vec<_> = row.into_iter().map(|d| pad.digit(d, self.on_digit.clone(), window, cx)).collect();
            column = column.child(div().flex().gap(sp.s4).children(keys));
        }
        let zero = pad.digit('0', self.on_digit.clone(), window, cx);
        let delete = self.on_delete.map(|f| {
            let face = icon(IconSource::lucide("delete")).size(ROUND_GLYPH).color(k.palette().fg);
            pad.key("cancella".into(), delete_label, face.into_any_element(), Box::new(move |_, w, cx| f(w, cx)), window, cx)
        });
        // I posti vuoti tengono lo `0` sotto l'`8`.
        let blank = || div().flex_none().size(ROUND);
        let delete = delete.unwrap_or_else(|| blank().into_any_element());
        column.child(div().flex().gap(sp.s4).child(blank()).child(zero).child(delete))
    }
}

struct Pad {
    id: ElementId,
    disabled: bool,
}

impl Pad {
    fn digit(&self, digit: char, on_digit: Option<OnDigit>, window: &mut Window, cx: &mut App) -> AnyElement {
        let k = *Kosmos::get(cx);
        let label: SharedString = digit.to_string().into();
        let face = div()
            .type_style(k.theme.type_scale.title, None)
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
        self.key(label.clone(), label, face, press, window, cx)
    }

    fn key(&self, name: SharedString, label: SharedString, face: AnyElement, press: OnClick, window: &mut Window, cx: &mut App) -> AnyElement {
        let dim = Kosmos::get(cx).palette().state.disabled;
        let id = ElementId::NamedChild(self.id.clone().into(), name);
        let glass = GlassSurface::new(ElementId::NamedChild(id.clone().into(), "glass".into()))
            .kind(Glass::Pill)
            .size(ROUND)
            .flex()
            .items_center()
            .justify_center()
            .child(face);
        Control::new(id, label, Role::Button).disabled(self.disabled).activate(Some(press)).build(ROUND / 2., window, cx, move |lv, d| {
            d.flex_none()
                .size(ROUND)
                .rounded(ROUND / 2.)
                .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
                .when(lv.disabled, |d| d.opacity(dim))
                .child(glass)
        })
        .into_any_element()
    }
}
