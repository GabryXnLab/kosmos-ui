//! Testo tipografico: scala dei ruoli (`TypeScale`), componente [`Text`] e trait [`TypeStyled`] per i `div`.
//! È l'unico punto, con `tokens/` e `presets/`, dove si imposta la dimensione del testo (guardia in `tests/it/style_guard.rs`).

use std::sync::OnceLock;

use gpui_kit::prelude::*;
use gpui_kit::*;

use gpui_kit::base::SelectableText;

use super::balanced_text::BalancedText;
use crate::inspect::{Inspect, Probe, Role};
use crate::{Kosmos, Tone};
use crate::tokens::{TypeRole, TypeStyle};

fn tnum() -> FontFeatures {
    static F: OnceLock<FontFeatures> = OnceLock::new();
    F.get_or_init(|| FontFeatures(std::sync::Arc::new(vec![("tnum".to_string(), 1)]))).clone()
}

/// Un ruolo della scala applicato a un elemento: dimensione, interlinea relativa e peso dal tema.
/// `div().role(TypeRole::Body, cx)`; il peso e il colore si possono sovrascrivere dopo.
pub trait TypeStyled: Styled + Sized {
    fn role(self, r: TypeRole, cx: &App) -> Self {
        self.type_style(Kosmos::get(cx).theme.type_scale.style(r), None)
    }

    /// Applica un gradino della scala: dimensione (o quella di `size`, override di un preset in `Controls`), interlinea
    /// relativa (resta giusta se un figlio ingrandisce il testo) e, per i gradini non regolari, il peso. I gradini
    /// a peso normale lasciano quello già impostato o ereditato.
    fn type_style(self, st: TypeStyle, size: Option<Pixels>) -> Self {
        let d = self.text_size(size.unwrap_or(st.size)).line_height(relative(st.line_ratio()));
        if st.weight == FontWeight::NORMAL { d } else { d.font_weight(st.weight) }
    }

    /// Dimensione di un gradino moltiplicata per `k` (testo proporzionale a un'icona o a un anello); niente interlinea né peso.
    fn type_scaled(self, st: TypeStyle, k: f32) -> Self {
        self.text_size(st.size * k)
    }

    /// Testo che segue la misura dell'elemento che lo contiene (iniziali di un avatar, valore al centro di un anello).
    fn text_fit(self, size: Pixels) -> Self {
        self.text_size(size)
    }

    /// Cifre tabulari (`tnum`): percentuali, timer, contatori, celle numeriche.
    fn tabular(self) -> Self {
        self.font_features(tnum())
    }
}

impl<T: Styled + Sized> TypeStyled for T {}

/// Tono del testo, mai un colore libero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    /// Titoli, corpo, valori.
    Fg,
    /// Descrizioni, etichette.
    Fg2,
    /// Occhielli, unità, timestamp, segnaposto, valore ignoto.
    Fg3,
    /// Nessun colore: il testo prende quello del genitore (taglia e interlinea restano quelle del ruolo).
    Inherit,
}

impl Ink {
    /// Il colore del tono; `None` per [`Ink::Inherit`].
    pub fn color(self, p: &crate::Palette) -> Option<Hsla> {
        match self {
            Ink::Fg => Some(p.fg),
            Ink::Fg2 => Some(p.fg2),
            Ink::Fg3 => Some(p.fg3),
            Ink::Inherit => None,
        }
    }
}

/// Peso di `Text::inherit`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weight {
    Medium,
    Semibold,
}

impl Weight {
    pub fn font_weight(self) -> FontWeight {
        match self {
            Weight::Medium => FontWeight::MEDIUM,
            Weight::Semibold => FontWeight::SEMIBOLD,
        }
    }
}

/// Variante tipografica di [`Text`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextVariant {
    Hero,
    Display,
    /// Ruolo `heading`.
    H1,
    /// Ruolo `title`.
    H2,
    /// `lead` semibold.
    H3,
    Lead,
    Body,
    BodyStrong,
    /// Ruolo `small`.
    Caption,
    /// Ruolo `caption` (fra `eyebrow` e `small`), `fg2`: metadati fitti.
    Detail,
    /// Ruolo `body_compact` (fra `small` e `body`).
    BodyCompact,
    /// Ruolo `eyebrow`, maiuscolo, `fg3`.
    Overline,
    /// Corpo con cifre tabulari.
    Numeric,
    /// `small` nel font monospazio.
    Code,
    /// Ruolo `micro` (mono 11 px, athena 11), `fg2`.
    Micro,
    /// Ruolo `nano` (mono 10 px, athena 10,5), `fg2`.
    Nano,
}

#[allow(non_upper_case_globals)]
impl TextVariant {
    /// Alias di [`TextVariant::Overline`] (ruolo `eyebrow`): il nome che gli agenti cercano.
    pub const Eyebrow: TextVariant = TextVariant::Overline;
}

/// Come una variante si traduce in ruolo, peso, tono e font.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VariantSpec {
    pub role: TypeRole,
    pub weight: Option<FontWeight>,
    pub ink: Ink,
    pub mono: bool,
    pub tabular: bool,
    pub upper: bool,
}

impl TextVariant {
    /// Paragrafi e valori: selezionabili e copiabili di default (Ctrl C dalla radice `gpui_kit::base::Root`).
    pub fn selectable(self) -> bool {
        matches!(self, TextVariant::Micro | TextVariant::Nano | TextVariant::Lead | TextVariant::Body | TextVariant::BodyStrong | TextVariant::Caption | TextVariant::Detail | TextVariant::BodyCompact | TextVariant::Numeric | TextVariant::Code)
    }

    /// Livello del titolo per l'accessibilità (`H1` = 1, `H2` = 2, `H3` = 3); le altre varianti non sono titoli.
    pub fn heading_level(self) -> Option<u8> {
        match self {
            TextVariant::H1 => Some(1),
            TextVariant::H2 => Some(2),
            TextVariant::H3 => Some(3),
            _ => None,
        }
    }

    /// Titoli: a capo bilanciato di default (righe quasi pari invece di una parola orfana).
    pub fn balanced(self) -> bool {
        matches!(self, TextVariant::Hero | TextVariant::Display | TextVariant::H1 | TextVariant::H2 | TextVariant::H3)
    }

    pub fn spec(self) -> VariantSpec {
        let s = |role, ink| VariantSpec { role, weight: None, ink, mono: false, tabular: false, upper: false };
        match self {
            TextVariant::Hero => s(TypeRole::Hero, Ink::Fg),
            TextVariant::Display => s(TypeRole::Display, Ink::Fg),
            TextVariant::H1 => s(TypeRole::Heading, Ink::Fg),
            TextVariant::H2 => s(TypeRole::Title, Ink::Fg),
            TextVariant::H3 => VariantSpec { weight: Some(FontWeight::SEMIBOLD), ..s(TypeRole::Lead, Ink::Fg) },
            TextVariant::Lead => s(TypeRole::Lead, Ink::Fg),
            TextVariant::Body => s(TypeRole::Body, Ink::Fg),
            TextVariant::BodyStrong => VariantSpec { weight: Some(FontWeight::SEMIBOLD), ..s(TypeRole::Body, Ink::Fg) },
            TextVariant::Caption => s(TypeRole::Small, Ink::Fg2),
            TextVariant::Detail => s(TypeRole::Caption, Ink::Fg2),
            TextVariant::BodyCompact => s(TypeRole::BodyCompact, Ink::Fg),
            TextVariant::Overline => VariantSpec { upper: true, ..s(TypeRole::Eyebrow, Ink::Fg3) },
            TextVariant::Numeric => VariantSpec { tabular: true, ..s(TypeRole::Body, Ink::Fg) },
            TextVariant::Code => VariantSpec { mono: true, ..s(TypeRole::Small, Ink::Fg) },
            TextVariant::Micro => s(TypeRole::Micro, Ink::Fg2),
            TextVariant::Nano => s(TypeRole::Nano, Ink::Fg2),
        }
    }
}

/// Testo con una variante tipografica del tema. Accetta gli stili di layout di `div` (`.mb_2()`, `.flex_1()`).
/// `Text::h2("Titolo")`, `Text::caption("12 min").ink(Ink::Fg3)`, `Text::numeric("87%")`.
/// I paragrafi si selezionano e copiano ([`TextVariant::selectable`]), i titoli vanno a capo bilanciati
/// ([`TextVariant::balanced`]); `.lines(n)` tronca a `n` righe con l'ellissi.
#[derive(IntoElement)]
pub struct Text {
    text: SharedString,
    variant: TextVariant,
    ink: Option<Ink>,
    tone: Option<Tone>,
    inherit: bool,
    weight: Option<Weight>,
    size: Option<TypeRole>,
    selectable: Option<bool>,
    balanced: Option<bool>,
    lines: Option<usize>,
    leading: Option<f32>,
    id: Option<ElementId>,
    caller: &'static std::panic::Location<'static>,
    style: StyleRefinement,
}

macro_rules! variants {
    ($($f:ident => $v:ident),* $(,)?) => {
        $(#[track_caller] pub fn $f(text: impl Into<SharedString>) -> Self { Self::new(TextVariant::$v, text) })*
    };
}

impl Text {
    /// Con una variante esplicita. Il solo testo si scrive col costruttore del ruolo: `Text::hero`, `display`, `h1`, `h2`, `h3`,
    /// `lead`, `body`, `body_strong`, `caption`, `detail`, `body_compact`, `overline`, `numeric`, `code`, `micro`, `nano`.
    #[track_caller]
    pub fn new(variant: TextVariant, text: impl Into<SharedString>) -> Self {
        Self { text: text.into(), variant, ink: None, tone: None, inherit: false, weight: None, size: None, selectable: None, balanced: None, lines: None, leading: None, id: None, caller: std::panic::Location::caller(), style: StyleRefinement::default() }
    }

    /// Testo che eredita dal genitore taglia, interlinea e colore (una riga di lista, una cella, un'etichetta dentro un
    /// controllo che già li fissa). Con `.ink(..)`/`.tone(..)` il colore si imposta; `.weight(..)` dà il peso.
    #[track_caller]
    pub fn inherit(text: impl Into<SharedString>) -> Self {
        Self { inherit: true, ..Self::new(TextVariant::Body, text) }
    }

    /// Peso al posto di quello del ruolo (o ereditato).
    pub fn weight(mut self, w: Weight) -> Self {
        self.weight = Some(w);
        self
    }

    /// Solo la taglia del gradino della scala (senza interlinea né peso): per un testo che eredita il resto
    /// (`Text::inherit(..).role_size(TypeRole::Small)`, al posto di `text_size(type_scale.small.size)`).
    pub fn role_size(mut self, r: TypeRole) -> Self {
        self.size = Some(r);
        self
    }

    /// Selezione e copia al posto del default della variante (`false` in un'etichetta che si trascina).
    pub fn selectable(mut self, on: bool) -> Self {
        self.selectable = Some(on);
        self
    }

    /// A capo bilanciato al posto del default della variante.
    pub fn balance(mut self, on: bool) -> Self {
        self.balanced = Some(on);
        self
    }

    /// Al più `n` righe, l'ultima con l'ellissi.
    pub fn lines(mut self, n: usize) -> Self {
        self.lines = Some(n);
        self
    }

    /// Interlinea come rapporto sulla dimensione (`1.3`) al posto di quella del ruolo: per allinearsi a pixel a un testo già composto con l'interlinea di default.
    pub fn leading(mut self, ratio: f32) -> Self {
        self.leading = Some(ratio);
        self
    }

    /// Id del testo selezionabile. Di default viene dal punto di chiamata e dal testo: serve solo se lo stesso testo
    /// compare più volte dallo stesso punto nello stesso contenitore (righe di una lista).
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    fn default_id(&self) -> ElementId {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (self.caller.file(), self.caller.line(), self.caller.column(), self.text.as_ref()).hash(&mut h);
        ElementId::Integer(h.finish())
    }

    variants!(hero => Hero, display => Display, h1 => H1, h2 => H2, h3 => H3, lead => Lead, body => Body,
        body_strong => BodyStrong, caption => Caption, detail => Detail, body_compact => BodyCompact, overline => Overline, numeric => Numeric, code => Code,
        micro => Micro, nano => Nano);

    /// Tono del testo al posto di quello predefinito della variante.
    pub fn ink(mut self, i: Ink) -> Self {
        self.ink = Some(i);
        self
    }

    /// Colore di stato (`ok`, `warn`, `err`…) al posto del tono: per un numero che ha un significato (scarto, scadenza).
    /// Vince su `ink`; `Tone::Unknown` dà `fg3`.
    pub fn tone(mut self, t: Tone) -> Self {
        self.tone = Some(t);
        self
    }
}

impl Styled for Text {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Text {
    /// Lo stile del testo senza contenuto: ciò che non è impostato qui (taglia, interlinea, colore di un testo
    /// ereditato) resta vuoto e viene dal genitore.
    fn frame(&self, theme: &crate::Theme, p: &crate::Palette) -> Div {
        let spec = self.variant.spec();
        let mut d = div();
        if !self.inherit {
            d = d.type_style(theme.type_scale.style(spec.role), None);
        }
        let color = match (self.tone, self.ink) {
            (Some(t), _) => Some(t.color(p)),
            (None, Some(i)) => i.color(p),
            (None, None) if self.inherit => None,
            (None, None) => spec.ink.color(p),
        };
        if let Some(c) = color {
            d = d.text_color(c);
        }
        if let Some(r) = self.size {
            d = d.text_size(theme.type_scale.style(r).size);
        }
        if let Some(r) = self.leading {
            d = d.line_height(relative(r));
        }
        if let Some(w) = self.weight.map(Weight::font_weight).or(spec.weight.filter(|_| !self.inherit)) {
            d = d.font_weight(w);
        }
        if spec.mono && !self.inherit {
            d = d.font_family(theme.fonts.mono);
        }
        if spec.tabular && !self.inherit {
            d = d.tabular();
        }
        d
    }
}

impl RenderOnce for Text {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, spec) = (*k.palette(), self.variant.spec());
        let frame = self.frame(&k.theme, &p);
        let selectable = self.selectable.unwrap_or(self.variant.selectable());
        let balanced = self.balanced.unwrap_or(self.variant.balanced());
        let id = if selectable { Some(self.id.clone().unwrap_or_else(|| self.default_id())) } else { None };
        let text: SharedString = if spec.upper { self.text.to_uppercase().into() } else { self.text };
        let text_for_probe = text.clone();
        let content = match id {
            // SelectableText non espone il suo layout: a ispettore acceso si disegna il testo semplice, identico.
            Some(id) if !crate::inspect::is_active() => SelectableText::new(id, text).selection_color(p.soft(p.accent)).into_any_element(),
            None if balanced => BalancedText::new(text).into_any_element(),
            _ => crate::inspect::text(text),
        };
        let mut d = frame.child(content);
        if let Some(level) = self.variant.heading_level() {
            let title = text_for_probe.clone();
            d = d.probe(|| Probe::new(Role::Heading).text(title).level(level));
        }
        if let Some(n) = self.lines {
            d = d.text_ellipsis().line_clamp(n);
        }
        d.style().refine(&self.style);
        d
    }
}

#[cfg(test)]
mod tests {
    use super::{Ink, TextVariant};
    use gpui_kit::Styled;
    use crate::tokens::TypeRole;
    use crate::presets;

    #[test]
    fn eyebrow_is_an_alias_of_overline() {
        assert_eq!(TextVariant::Eyebrow, TextVariant::Overline);
    }

    #[test]
    fn variants_map_to_the_right_roles() {
        assert_eq!(TextVariant::H1.spec().role, TypeRole::Heading);
        assert_eq!(TextVariant::H2.spec().role, TypeRole::Title);
        assert_eq!(TextVariant::Caption.spec().role, TypeRole::Small);
        assert_eq!(TextVariant::Detail.spec().role, TypeRole::Caption);
        assert_eq!(TextVariant::BodyCompact.spec().role, TypeRole::BodyCompact);
        let o = TextVariant::Overline.spec();
        assert!(o.upper && o.role == TypeRole::Eyebrow && o.ink == Ink::Fg3);
        assert!(TextVariant::Numeric.spec().tabular && TextVariant::Code.spec().mono);
    }

    #[test]
    fn mono_has_the_11_5_and_12_5_roles() {
        let s = crate::presets::riftgate_mono().type_scale;
        assert_eq!((f32::from(s.caption.size), f32::from(s.body_compact.size)), (11.5, 12.5));
        assert_eq!(s.style(TypeRole::Caption), s.caption);
        assert_eq!(s.style(TypeRole::BodyCompact), s.body_compact);
    }

    #[test]
    fn micro_and_nano_roles_in_both_presets() {
        let (a, m) = (presets::athena().type_scale, presets::riftgate_mono().type_scale);
        assert_eq!((f32::from(m.nano.size), f32::from(m.micro.size)), (10., 11.));
        assert_eq!((f32::from(a.nano.size), f32::from(a.micro.size)), (10.5, 11.));
        for s in [a, m] {
            assert!(s.nano.size < s.micro.size && s.micro.size < s.caption.size);
            assert!(s.nano.line_height < s.micro.line_height && s.micro.line_height < s.caption.line_height);
        }
        assert_eq!(TextVariant::Micro.spec().role, TypeRole::Micro);
        assert_eq!(TextVariant::Nano.spec().role, TypeRole::Nano);
        assert_eq!(m.style(TypeRole::Nano), m.nano);
    }

    #[test]
    fn inherit_leaves_size_color_and_leading_empty() {
        for t in [presets::athena(), presets::riftgate_mono()] {
            let p = t.palette(true);
            let st = |x: super::Text| x.frame(&t, p).style().clone();
            let a = st(super::Text::inherit("x"));
            assert!(a.text.font_size.is_none() && a.text.line_height.is_none() && a.text.color.is_none() && a.text.font_weight.is_none());
            assert_eq!(st(super::Text::inherit("x").weight(super::Weight::Semibold)).text.font_weight, Some(gpui_kit::FontWeight::SEMIBOLD));
            assert!(st(super::Text::inherit("x").ink(Ink::Fg2)).text.color.is_some());
            let r = st(super::Text::detail("x").ink(Ink::Inherit));
            assert!(r.text.font_size.is_some() && r.text.line_height.is_some() && r.text.color.is_none());
            assert!(st(super::Text::detail("x")).text.color.is_some());
        }
    }

    #[test]
    fn role_size_sets_only_the_size_of_the_step() {
        for t in [presets::athena(), presets::riftgate_mono()] {
            let p = t.palette(true);
            let st = |x: super::Text| x.frame(&t, p).style().clone();
            let a = st(super::Text::inherit("x").role_size(TypeRole::Small));
            assert_eq!(a.text.font_size.map(|s| s.to_pixels(gpui_kit::px(16.))), Some(t.type_scale.small.size));
            assert!(a.text.line_height.is_none() && a.text.color.is_none() && a.text.font_weight.is_none());
        }
    }

    #[test]
    fn leading_overrides_the_role_line_height() {
        let t = super::Text::detail("x").leading(1.3);
        assert_eq!(t.leading, Some(1.3));
        assert_eq!(super::Text::detail("x").leading, None);
    }

    #[test]
    fn scale_is_monotonic_in_both_presets() {
        for t in [presets::athena(), presets::riftgate_mono()] {
            let s = t.type_scale;
            let sizes = [s.eyebrow, s.caption, s.small, s.body_compact, s.body, s.lead, s.title, s.heading, s.display, s.hero].map(|x| f32::from(x.size));
            assert!(sizes.windows(2).all(|w| w[0] < w[1]), "{}: {sizes:?}", t.name);
            // Il salto corpo→titolo non è mai quasi invisibile.
            assert!(f32::from(s.title.size) - f32::from(s.body.size) >= 2.5, "{}", t.name);
        }
    }
}
