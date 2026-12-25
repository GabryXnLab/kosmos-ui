//! Colori semantici, livelli di superficie, ombre.

use gpui_kit::{BoxShadow, Hsla, black, point, px};

use super::RenderProfile;

/// Colori semantici di un aspetto (chiaro o scuro). Le superfici sono livelli: ogni livello sta sopra
/// il precedente e la profondità viene da qui e dalle ombre, mai da sfocature (GPUI su Linux non sfoca lo sfondo).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub dark: bool,
    /// Dietro la finestra e sotto i canvas a tutta area (lo «spazio» di grafici e scene).
    pub desk: Hsla,
    /// Livello 0: fondo della finestra, title bar, rail.
    pub bg: Hsla,
    /// Livello 1: card, gruppi, tile.
    pub surface: Hsla,
    /// Livello 2: campi, blocchi dentro una card, voce attiva.
    pub raised: Hsla,
    /// Livello 3: menu, palette, toast, finestre flottanti (sempre con un'[`Elevation`]).
    pub float: Hsla,
    pub hover: Hsla,
    pub press: Hsla,
    pub line: Hsla,
    pub line_strong: Hsla,
    pub fg: Hsla,
    pub fg2: Hsla,
    /// Didascalie, segnaposto e il valore **ignoto** (non misurato), che non si colora mai di stato.
    pub fg3: Hsla,
    /// Bottone primario: in Athena è l'accento, in Riftgate Mono il colore del testo.
    pub primary: Hsla,
    pub on_primary: Hsla,
    /// Dove sei e cosa si muove: selezione, focus, voce attiva.
    pub accent: Hsla,
    pub on_accent: Hsla,
    /// Secondo colore d'enfasi non di stato (citazioni, progressi, serie): uguale all'accento se il tema non ne ha.
    pub highlight: Hsla,
    pub ok: Hsla,
    pub warn: Hsla,
    pub err: Hsla,
    pub info: Hsla,
    pub scrim: Hsla,
    /// Serie dei grafici e delle categorie senza significato di stato, nell'ordine d'uso (8 tinte).
    pub series: [Hsla; 8],
    /// Gradiente zenitale di una card: colore in alto (in basso c'è `gradient_bottom`). Uguali = tinta piatta.
    pub gradient_top: Hsla,
    pub gradient_bottom: Hsla,
    /// Filetto luminoso superiore di 1 px di una card (la luce dall'alto); trasparente = nessuno.
    pub top_highlight: Hsla,
    /// Opacità dell'ombra colorata sotto l'accento ([`Elevation::AccentGlow`]); 0 = nessun alone.
    pub glow: f32,
    /// Opacità iniziale della banda «Corner Aura» di card e hero; 0 = nessuna banda.
    pub aura: f32,
    /// Quantità degli stati derivati ([`Palette::hover_of`] e sorelle).
    pub state: StateScale,
    /// Profilo di resa in cui si disegna: lo mette Kosmos ([`crate::set_render_profile`]), non è un colore e il tema di
    /// un'app lo lascia `Full`.
    pub profile: RenderProfile,
}

/// Quanto un colore si sposta verso il livello su cui poggia, per stato: 0 = invariato, 1 = il livello.
/// `soft` è la quota del colore pieno nel suo fondo tenue (chip, badge).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StateScale {
    pub hover: f32,
    pub press: f32,
    pub soft: f32,
    pub disabled: f32,
}

impl Palette {
    /// Fondo tenue di un colore pieno (chip, badge, area sotto una serie).
    pub fn soft(&self, c: Hsla) -> Hsla {
        c.opacity(self.soft_alpha())
    }

    /// Opacità del fondo tenue di [`Palette::soft`].
    pub(crate) fn soft_alpha(&self) -> f32 {
        if self.dark { 0.14 } else { 0.11 }
    }

    /// Bordi (`line`, `line_strong`) di una palette ricavata: il testo a due trasparenze, come nei preset.
    pub(crate) fn lines_of(fg: Hsla) -> (Hsla, Hsla) {
        (fg.opacity(0.09), fg.opacity(0.17))
    }

    /// Hover di `c` su `on`: colore opaco (il renderer non ha l'opacità di gruppo).
    pub fn hover_of(&self, c: Hsla, on: Hsla) -> Hsla {
        super::mix(c, on, self.state.hover)
    }

    pub fn press_of(&self, c: Hsla, on: Hsla) -> Hsla {
        super::mix(c, on, self.state.press)
    }

    /// Velo che il nucleo stende su un controllo premuto (P-20): `fg` traslucido, `level` 0-1 della pressione animata.
    /// Scurisce nel tema chiaro e schiarisce nello scuro qualunque sia il fondo del controllo.
    pub fn press_veil(&self, level: f32) -> Hsla {
        self.fg.opacity(self.state.press * 0.6 * level.clamp(0., 1.))
    }

    /// Fondo tenue opaco di `c` sul livello `on`.
    pub fn soft_of(&self, c: Hsla, on: Hsla) -> Hsla {
        super::mix(on, c, self.state.soft)
    }

    /// Riempimento di un segnaposto di caricamento su `on`: `fg3` diluito, almeno 1,4:1 su ogni livello (test in `presets`).
    pub fn skeleton_of(&self, on: Hsla) -> Hsla {
        super::mix(on, self.fg3, 0.3)
    }

    /// `c` disabilitato: più vicino al livello `on` su cui poggia.
    pub fn disabled_of(&self, c: Hsla, on: Hsla) -> Hsla {
        super::mix(c, on, self.state.disabled)
    }

    /// Testo disabilitato su `on` (fondo già spento, opaco): `fg` attenuato verso `on`, ma sempre leggibile (3:1). Se
    /// l'attenuazione lo porta sotto (bianco su primario chiaro spento) si cade su `fg3` e poi su `fg`: mai due attenuazioni.
    pub fn disabled_text(&self, fg: Hsla, on: Hsla) -> Hsla {
        [super::mix(fg, on, self.state.disabled), self.fg3, self.fg2, self.fg]
            .into_iter()
            .find(|c| super::contrast(*c, on) >= 3.)
            .unwrap_or(self.fg)
    }

    pub fn series(&self, i: usize) -> Hsla {
        self.series[i % self.series.len()]
    }

    /// `true` se la card ha un gradiente di superficie visibile (altrimenti è la sola tinta `surface`).
    pub fn has_surface_gradient(&self) -> bool {
        self.gradient_top != self.gradient_bottom
    }

    /// Alone pieno di 3 px attorno a un pallino di stato (`DotHalo::OkShadow`): il colore del tono al 18%, senza sfocatura.
    pub fn halo(&self, c: Hsla) -> Vec<BoxShadow> {
        vec![BoxShadow { color: c.opacity(0.18), offset: point(px(0.), px(0.)), blur_radius: px(0.), spread_radius: px(3.), inset: false }]
    }

    /// Ombre misurate per livello: nessuna vista ne inventa una. Il `blur` di GPUI è la deviazione
    /// della gaussiana, metà del `blur` CSS.
    pub fn shadow(&self, e: Elevation, cards: bool) -> Vec<BoxShadow> {
        if let Some(lite) = self.lite_shadow(e, 0.) {
            return lite;
        }
        let s = |y: f32, blur: f32, spread: f32, a: f32| BoxShadow {
            color: black().opacity(a),
            offset: point(px(0.), px(y)),
            blur_radius: px(blur),
            spread_radius: px(spread),
            inset: false,
        };
        // Sul fondo scuro un'ombra si vede solo molto più densa: stessa geometria, inchiostro diverso.
        let k: f32 = if self.dark { 3.5 } else { 1. };
        match e {
            Elevation::Flat => Vec::new(),
            Elevation::Card if !cards => Vec::new(),
            Elevation::Card => vec![s(4., 12., -6., (0.09 * k).min(0.5))],
            Elevation::AccentGlow if self.glow <= 0. => Vec::new(),
            Elevation::AccentGlow => vec![BoxShadow { color: self.accent.opacity(self.glow), offset: point(px(0.), px(8.)), blur_radius: px(10.), spread_radius: px(-6.), inset: false }],
            Elevation::Float => vec![s(1., 1., 0., (0.06 * k).min(0.3)), s(10., 16., -4., (0.12 * k).min(0.5))],
            Elevation::Modal => vec![s(2., 2., 0., (0.06 * k).min(0.3)), s(20., 32., -8., (0.18 * k).min(0.65))],
        }
    }

    /// Ombra di una `Card` che si alza (hover), da `Card` a `Float` con `t` in 0..1; un tema con card
    /// senza ombra (Mono) e gli altri livelli restano fermi. L'ombra di partenza si appaia all'ultima di `Float` (la
    /// principale); le altre partono trasparenti con la loro geometria, così salgono in dissolvenza invece di comparire.
    pub fn shadow_lift(&self, e: Elevation, cards: bool, t: f32) -> Vec<BoxShadow> {
        let from = self.shadow(e, cards);
        if !cards || e != Elevation::Card || t <= 0. || !self.ambient_motion() {
            return from;
        }
        let to = self.shadow(Elevation::Float, true);
        let t = t.min(1.);
        let l = |a: f32, b: f32| a + (b - a) * t;
        to.iter()
            .enumerate()
            .map(|(i, b)| {
                let (ac, ay, ab, asp) = i.checked_sub(to.len().saturating_sub(from.len())).and_then(|j| from.get(j)).map_or((0., f32::from(b.offset.y), f32::from(b.blur_radius), f32::from(b.spread_radius)), |a| (a.color.a, f32::from(a.offset.y), f32::from(a.blur_radius), f32::from(a.spread_radius)));
                BoxShadow {
                    color: Hsla { a: l(ac, b.color.a), ..b.color },
                    offset: point(px(0.), px(l(ay, f32::from(b.offset.y)))),
                    blur_radius: px(l(ab, f32::from(b.blur_radius))),
                    spread_radius: px(l(asp, f32::from(b.spread_radius))),
                    inset: false,
                }
            })
            .collect()
    }

    /// Ombra di una superficie ancorata a un lato (cassetto): stesso inchiostro del livello `Modal`, ma
    /// proiettata in orizzontale verso il centro (`left`: il pannello sta a sinistra, l'ombra va a destra),
    /// senza spread negativo che la nasconderebbe.
    pub fn shadow_side(&self, left: bool) -> Vec<BoxShadow> {
        let k: f32 = if self.dark { 3.5 } else { 1. };
        let dx = if left { 10. } else { -10. };
        if let Some(lite) = self.lite_shadow(Elevation::Modal, dx / 5.) {
            return lite;
        }
        let s = |dx: f32, blur: f32, a: f32| BoxShadow {
            color: black().opacity(a),
            offset: point(px(dx), px(0.)),
            blur_radius: px(blur),
            spread_radius: px(0.),
            inset: false,
        };
        vec![s(dx / 5., 2., (0.06 * k).min(0.3)), s(dx, 24., (0.18 * k).min(0.65))]
    }
}

/// Quanto galleggia una superficie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Elevation {
    Flat,
    /// Card su un fondo: ombra morbida solo se il tema la vuole ([`Shape::card_shadow`]).
    Card,
    /// Ombra colorata sull'accento: CTA primaria, hero card, bolla dell'utente (nessuna se il tema non ha `glow`).
    AccentGlow,
    /// Menu, tooltip, toast, elementi trascinati, finestre flottanti.
    Float,
    /// Dialog, palette dei comandi.
    Modal,
}

/// Livello di superficie della palette, scelto da un token invece di un colore libero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Bg,
    Surface,
    Raised,
}

impl Level {
    pub fn color(self, p: &Palette) -> Hsla {
        match self {
            Level::Bg => p.bg,
            Level::Surface => p.surface,
            Level::Raised => p.raised,
        }
    }
}

/// Bordo del bottone secondario.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BorderTone {
    Line,
    Strong,
}

impl BorderTone {
    pub fn color(self, p: &Palette) -> Hsla {
        match self {
            BorderTone::Line => p.line,
            BorderTone::Strong => p.line_strong,
        }
    }
}
