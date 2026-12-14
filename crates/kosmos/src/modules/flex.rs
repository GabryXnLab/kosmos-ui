//! Primitive flex (CONTRATTI §C2): [`Row`] (riga), [`Stack`] (colonna), [`Cluster`] (riga che va a capo). Al posto di
//! `div().flex()…`: la distanza è un passo di [`Spacing`](crate::Spacing), allineamento e distribuzione sono
//! [`Items`] e [`Justify`]. Ognuna accetta figli, `.when`, gestori e `.id(..)` (per ultimo: dopo `.id` restano solo
//! figli e gestori).

use super::lay::{Kind, Lay, flex_methods, primitive};

/// Riga di figli (`div().flex()`): senza distanza e con i figli stirati in altezza finché non si sceglie
/// (`.gap(Spacing::S2).items(Items::Center)`), come la forma più frequente nelle app.
pub struct Row(Lay);

impl Row {
    #[track_caller]
    pub fn new() -> Self {
        Self(Lay::new(Kind::Row))
    }
}

impl Default for Row {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

/// Colonna di blocchi a tutta larghezza con `Shape::gutter` fra l'uno e l'altro. `.gap(..)` cambia la distanza,
/// `.hug()` toglie la larghezza piena (`div().flex().flex_col()` senza `w_full`).
pub struct Stack(Lay);

impl Stack {
    #[track_caller]
    pub fn new() -> Self {
        Self(Lay::new(Kind::Stack))
    }

    /// La colonna prende la larghezza del contenuto invece di quella del genitore.
    pub fn hug(mut self) -> Self {
        self.0.hug = true;
        self
    }
}

impl Default for Stack {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

/// Riga di elementi che vanno a capo quando finisce lo spazio (chip, azioni, tag), allineati al centro, con metà
/// `Shape::gutter` fra l'uno e l'altro.
pub struct Cluster(Lay);

impl Cluster {
    #[track_caller]
    pub fn new() -> Self {
        Self(Lay::new(Kind::Cluster))
    }
}

impl Default for Cluster {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

primitive!(Row);
primitive!(Stack);
primitive!(Cluster);
flex_methods!(Row);
flex_methods!(Stack);
flex_methods!(Cluster);
