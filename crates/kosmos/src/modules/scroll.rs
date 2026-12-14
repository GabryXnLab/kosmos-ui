//! Contenitori che scorrono (CONTRATTI §C2, A-02b): [`Scroll`] (colonna che scorre in verticale) e [`Reel`] (nastro
//! che scorre in orizzontale). L'id è obbligatorio: lo stato dello scorrimento ne dipende. Per scrollbar e velo di
//! bordo c'è [`ScrollArea`](crate::ScrollArea); queste sono il `div` che scorre e basta.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::lay::{Kind, Lay, flex_methods, primitive};

fn scrolling(kind: Kind, id: ElementId, y: bool) -> Lay {
    let mut l = Lay::new(kind);
    let i = l.div.interactivity();
    i.element_id = Some(id);
    if y {
        i.base_style.overflow.y = Some(Overflow::Scroll);
    } else {
        i.base_style.overflow.x = Some(Overflow::Scroll);
    }
    l
}

/// Colonna che scorre. Verticale (`flex flex_col id overflow_y_scroll`): dentro una colonna di altezza data va con
/// `.grow().no_min_h()`; da sola si ferma a `.max_h(..)`.
pub struct Scroll(Lay);

impl Scroll {
    #[track_caller]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self(scrolling(Kind::Scroll, id.into(), true))
    }

}

/// Nastro che scorre. Orizzontale (`flex flex_row id overflow_x_scroll`).
pub struct Reel(Lay);

impl Reel {
    #[track_caller]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self(scrolling(Kind::Reel, id.into(), false))
    }

}

// `track_scroll(&ScrollHandle)`: lo stato dello scorrimento in mano all'app, per scorrere da codice o leggerne l'offset.
impl StatefulInteractiveElement for Scroll {}
impl StatefulInteractiveElement for Reel {}

primitive!(Scroll);
primitive!(Reel);
flex_methods!(Scroll);
flex_methods!(Reel);
