//! Blocchi senza flex (CONTRATTI §C2): [`Inset`] (padding da passi di [`Spacing`](crate::Spacing), anche nessuno: il
//! contenitore nudo) e [`Spacer`] (prende lo spazio libero). Stessi metodi comuni di `Row` e `Stack`.

use super::lay::{Kind, Lay, Pin, primitive};
use crate::Spacing;

/// Blocco con padding (`div().pt_2()`, `div().px_4()`): senza metodi è `div()` e basta.
pub struct Inset(Lay);

impl Inset {
    #[track_caller]
    pub fn new() -> Self {
        Self(Lay::new(Kind::Block))
    }
}

impl Default for Inset {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

/// Prende lo spazio libero del genitore (`div().flex_1()`): vuoto spinge i fratelli ai lati, con figli è la parte
/// che cresce (`.no_min_w()` perché il testo tronchi invece di allargare la riga).
pub struct Spacer(Lay);

impl Spacer {
    #[track_caller]
    pub fn new() -> Self {
        Self(Lay::new(Kind::Spacer))
    }
}

impl Default for Spacer {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

/// Cornice: misura fissa, proporzione e ritaglio. Al posto di `div().w(px(220.)).flex_none()`:
/// `.w(Extent::Units(55)).fixed()`, `.h(Spacing::S12)`, `.ratio(16. / 9.)`, `.clip()`. Senza metodi è `div()`.
pub struct Frame(Lay);

impl Frame {
    #[track_caller]
    pub fn new() -> Self {
        Self(Lay::new(Kind::Block))
    }
}

impl Default for Frame {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

/// Copertina: contenuto al centro dello spazio. Sui due assi (`flex items_center justify_center size_full`);
/// per limitare la larghezza di lettura c'è `Center`.
pub struct Cover(Lay);

impl Cover {
    #[track_caller]
    pub fn new() -> Self {
        Self(Lay::new(Kind::Cover))
    }
}

impl Default for Cover {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

/// Strato: contenitore di riferimento. `Layer::new()` è `relative`, `Layer::pin(Pin::TopRight)` un figlio appoggiato
/// a un angolo o a tutta l'area (`absolute` + bordi), con `.inset(Spacing)` di distanza dal bordo (default `S0`: a filo).
/// I figli `pin` non occupano spazio: senza almeno un figlio in flusso, o una misura (`.w`/`.h`), il `Layer` collassa a 0x0.
pub struct Layer(Lay);

impl Layer {
    #[track_caller]
    pub fn new() -> Self {
        Self(Lay::new(Kind::Layer))
    }

    /// Figlio assoluto del genitore `Layer`, appoggiato a `at`.
    #[track_caller]
    pub fn pin(at: Pin) -> Self {
        let mut l = Lay::new(Kind::Pinned);
        l.pin = at;
        Self(l)
    }

    /// Distanza dai bordi a cui è appoggiato (default nessuna).
    pub fn inset(mut self, s: Spacing) -> Self {
        self.0.inset = s;
        self
    }
}

impl Default for Layer {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

primitive!(Inset);
primitive!(Frame);
primitive!(Cover);
primitive!(Layer);
primitive!(Spacer);
