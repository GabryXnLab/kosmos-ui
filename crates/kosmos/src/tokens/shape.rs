//! Forma e misure degli aspetti.

use gpui_kit::{Pixels, px};

/// Lato minimo di un bersaglio per il dito, in pixel logici.
pub const MIN_TARGET: Pixels = px(48.);

/// Forma e misure. Gli angoli sono concentrici: un elemento annidato usa il raggio del contenitore
/// meno il margine che li separa ([`Shape::inner`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub r_xs: Pixels,
    pub r_sm: Pixels,
    pub r_md: Pixels,
    pub r_lg: Pixels,
    pub r_xl: Pixels,
    /// Finestre flottanti e pannelli staccati.
    pub r_win: Pixels,
    /// Bottoni, chip e campi a pillola invece che con `r_md`.
    pub pill_controls: bool,
    pub card_shadow: bool,
    pub control_h: Pixels,
    pub control_h_sm: Pixels,
    pub control_h_lg: Pixels,
    /// Altezza dei controlli minimi (chip, mini-bottoni, celle di un giorno): per un lato o un'altezza da 22-26 px.
    /// In Mono (22) sta sotto `controls.min_target`: non per un bersaglio isolato.
    pub control_h_xs: Pixels,
    pub row_h: Pixels,
    pub rail_w: Pixels,
    /// Larghezza della rail a sole icone (`Rail::compact`, `AppShell::rail_compact`): colonna delle icone più il margine.
    pub rail_w_compact: Pixels,
    /// Sotto questa larghezza di finestra la rail diventa dock in basso.
    pub dock_below: Pixels,
    /// Sotto questa larghezza i moduli a due colonne (master-detail) mostrano una colonna alla volta.
    pub compact_below: Pixels,
    /// Larghezza massima del contenuto di una pagina (resta leggibile su schermi larghi).
    pub content_max_w: Pixels,
    /// Larghezza dell'ispettore dei parametri (e del pannello di spiegazione) nel banco strumenti.
    pub inspector_w: Pixels,
    /// Larghezza minima di una card in una griglia: da qui vengono le colonne.
    pub card_min_w: Pixels,
    /// Margine di una pagina.
    pub page_pad: Pixels,
    /// Distanza fra le celle di `Grid` e fra i blocchi di `Sidebar`/`Switcher`.
    pub gutter: Pixels,
    /// Larghezze minime **del contenitore** da cui valgono i breakpoint `sm/md/lg/xl` di `Grid` (mobile-first).
    pub bp_sm: Pixels,
    pub bp_md: Pixels,
    pub bp_lg: Pixels,
    pub bp_xl: Pixels,
    /// Lato d'icona di default (16-18 px): un'icona di questa misura non scrive `.size(..)`.
    pub icon: Pixels,
    /// Icona piccola (12 px): chevron, glifi dentro un chip, marcatori. Per un lato d'icona da 12 px.
    pub icon_xs: Pixels,
    /// Icona accanto a un testo `small` (14 px). Per un lato d'icona da 13-14 px.
    pub icon_sm: Pixels,
    /// Filetto (1 px): separatori, evidenza in alto, bordo sottile. Non segue la densità né la scala del testo.
    pub hairline: Pixels,
    /// Tratto (2 px): indicatori, linea «adesso», maniglie; per uno spessore da 1,5-2 px. Non scala.
    pub stroke: Pixels,
    /// Barra (3 px): bordi d'accento, grip; per uno spessore da 2,5-3 px. Non scala.
    pub bar: Pixels,
    /// Raggi dei riquadri con icona ([`IconTile`](crate::IconTile)) per taglia: Xs, Sm, Md, Lg.
    pub tile_radius: [Pixels; 4],
}

impl Shape {
    /// Raggio dei controlli (bottoni, campi, chip).
    pub fn control_radius(&self) -> Pixels {
        if self.pill_controls { px(999.) } else { self.r_md }
    }

    /// Larghezza effettiva della rail: `rail_w_compact` col modo a sole icone, `rail_w` altrimenti.
    pub fn rail_width(&self, compact: bool) -> Pixels {
        if compact { self.rail_w_compact } else { self.rail_w }
    }

    /// Raggio concentrico di un figlio distante `gap` dal bordo di un contenitore di raggio `outer`.
    pub fn inner(outer: Pixels, gap: Pixels) -> Pixels {
        (outer - gap).max(px(4.))
    }
}

/// Raggio scelto fra quelli della forma (o quello dei controlli, che nei temi a pillola è 999).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RadiusStep {
    Control,
    Xs,
    Sm,
    Md,
    Lg,
}

impl RadiusStep {
    pub fn px(self, s: &Shape) -> Pixels {
        match self {
            RadiusStep::Control => s.control_radius(),
            RadiusStep::Xs => s.r_xs,
            RadiusStep::Sm => s.r_sm,
            RadiusStep::Md => s.r_md,
            RadiusStep::Lg => s.r_lg,
        }
    }
}
