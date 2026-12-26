//! Visore di un'immagine a tutto schermo: pinch, doppio tocco, trascinamento entro i bordi con ritorno a molla.
//!
//! **Il pinch da schermo tattile non arriva dai gesti di GPUI**: il suo riconoscitore segue un dito solo (gpui 0.3.0,
//! `src/gestures.rs`, «Pinch recognition is not implemented yet») e `PinchEvent` su Wayland nasce solo dal touchpad. Le due
//! dita arrivano dai tocchi grezzi: l'app li passa a [`ImageViewer::touch`]
//! (`kosmos_shell::raw_touch::listen` con `TouchRoute::Observe`). Senza, restano doppio tocco, trascinamento e tastiera.

mod input;
mod math;
mod view;

pub use view::ImageViewer;

/// Ciò che il visore chiede all'app: un'altra immagine (da passare a [`ImageViewer::set_image`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageViewerEvent {
    Previous,
    Next,
}
