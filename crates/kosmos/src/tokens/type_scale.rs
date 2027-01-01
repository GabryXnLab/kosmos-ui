//! Scala tipografica a 10 ruoli per preset (linguaggio v2, `docs/mockup/athena-v2/piano-agy.md` §1).

use gpui_kit::{FontWeight, Pixels, px};

/// Interlinea di `FitText`, in volte il corpo: stretta, perché il testo riempie il riquadro.
pub(crate) const FIT_TEXT_LINE: f32 = 1.2;

/// Un gradino della scala: dimensione, interlinea, peso e tracking.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeStyle {
    pub size: Pixels,
    pub line_height: Pixels,
    pub weight: FontWeight,
    /// Tracking in em (negativo = più stretto). GPUI 0.7 non ha spaziatura fra le lettere: il valore è
    /// documentato nel token e usato dalle app/estensioni che lo supportano, non applicato dai componenti.
    pub tracking: f32,
}

impl TypeStyle {
    /// Interlinea come rapporto sulla dimensione: resta corretta se un contenitore ingrandisce il testo dei figli.
    pub fn line_ratio(&self) -> f32 {
        f32::from(self.line_height) / f32::from(self.size)
    }
}

/// Ruoli semantici del testo, dal più piccolo al più grande.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TypeRole {
    /// Il più piccolo (mono 10 px, athena 10,5): testo di superfici molto dense. Fuori ordine rispetto a `Eyebrow` in mono.
    Nano,
    /// Fra `Nano` e `Caption` (mono 11 px, athena 11): metadati minimi di superfici dense.
    Micro,
    /// Occhielli maiuscoli, intestazioni di tabella, unità, `Kbd`.
    Eyebrow,
    /// Taglia fra `Eyebrow` e `Small` (mono 11,5 px, athena 12): didascalie e metadati fitti, dove `Small` è troppo grande.
    Caption,
    /// Metadati, note dei campi, dettagli di riga, assi.
    Small,
    /// Taglia fra `Small` e `Body` (mono 12,5 px, athena 13,5): corpo compatto di pannelli e liste dense.
    BodyCompact,
    /// Corpo standard, input, voci di navigazione.
    Body,
    /// Testo guida in evidenza: risposta di un assistente, retro di una scheda, sottotitolo di pagina.
    Lead,
    /// Titolo di card, intestazione di sezione, modali.
    Title,
    /// Domanda di una flashcard, titolo di un riquadro in evidenza.
    Heading,
    /// Titolo di pagina, valori primari delle tile di misura.
    Display,
    /// Saluto in «Oggi», conto alla rovescia, punteggio finale.
    Hero,
}

/// La scala di un preset. Le cifre tabulari (`tnum`) si chiedono con `Text::numeric` / `TypeStyled::tabular`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeScale {
    pub nano: TypeStyle,
    pub micro: TypeStyle,
    pub eyebrow: TypeStyle,
    pub caption: TypeStyle,
    pub small: TypeStyle,
    pub body_compact: TypeStyle,
    pub body: TypeStyle,
    pub lead: TypeStyle,
    pub title: TypeStyle,
    pub heading: TypeStyle,
    pub display: TypeStyle,
    pub hero: TypeStyle,
}

impl TypeScale {
    pub fn style(&self, r: TypeRole) -> TypeStyle {
        match r {
            TypeRole::Nano => self.nano,
            TypeRole::Micro => self.micro,
            TypeRole::Eyebrow => self.eyebrow,
            TypeRole::Caption => self.caption,
            TypeRole::Small => self.small,
            TypeRole::BodyCompact => self.body_compact,
            TypeRole::Body => self.body,
            TypeRole::Lead => self.lead,
            TypeRole::Title => self.title,
            TypeRole::Heading => self.heading,
            TypeRole::Display => self.display,
            TypeRole::Hero => self.hero,
        }
    }

    /// Athena (Major Third 1,25): `11.5 / 12 / 13 / 13.5 / 14.5 / 16.5 / 19 / 24 / 30 / 38`.
    pub fn athena() -> Self {
        let s = |size: f32, lh: f32, w: f32, tracking: f32| TypeStyle { size: px(size), line_height: px(lh), weight: FontWeight(w), tracking };
        Self {
            nano: s(10.5, 14., 400., 0.),
            micro: s(11., 15., 400., 0.),
            eyebrow: s(11.5, 16., 600., 0.06),
            caption: s(12., 17., 400., 0.),
            small: s(13., 18., 400., 0.),
            body_compact: s(13.5, 20., 400., 0.),
            body: s(14.5, 22., 400., -0.005),
            lead: s(16.5, 26., 400., -0.01),
            title: s(19., 26., 600., -0.015),
            heading: s(24., 30., 600., -0.02),
            display: s(30., 36., 650., -0.025),
            hero: s(38., 44., 700., -0.03),
        }
    }

    /// Riftgate Mono, compressa e monospazio: `10.5 / 11.5 / 12 / 12.5 / 13 / 14.5 / 16 / 19 / 22 / 28`.
    pub fn mono() -> Self {
        let s = |size: f32, lh: f32, w: f32, tracking: f32| TypeStyle { size: px(size), line_height: px(lh), weight: FontWeight(w), tracking };
        Self {
            nano: s(10., 13., 400., 0.),
            micro: s(11., 14., 400., 0.),
            eyebrow: s(10.5, 14., 600., 0.04),
            caption: s(11.5, 15., 400., 0.),
            small: s(12., 16., 400., 0.),
            body_compact: s(12.5, 17., 400., 0.),
            body: s(13., 19., 400., 0.),
            lead: s(14.5, 22., 400., -0.005),
            title: s(16., 24., 600., -0.01),
            heading: s(19., 26., 600., -0.015),
            display: s(22., 30., 600., -0.02),
            hero: s(28., 34., 700., -0.025),
        }
    }
}
