//! I valori del preset athena scuro di Kosmos (crates/kosmos/src/presets/athena.rs, `TypeScale::athena`),
//! copiati a mano: Rune ha il suo sistema di temi (`rune::tok`), qui serve solo lo stesso aspetto.

use rune::{Color, TextStyle};

fn h(s: &str) -> Color { rune::color::hex(s).unwrap_or(Color::BLACK) }

pub struct Tok {
    pub bg: Color, pub surface: Color, pub raised: Color, pub line: Color, pub line_strong: Color,
    pub fg: Color, pub fg2: Color, pub fg3: Color, pub primary: Color, pub on_primary: Color, pub accent: Color,
    pub highlight: Color, pub ok: Color, pub series: [Color; 8], pub top_highlight: Color, pub aura: f32,
    pub r_lg: f32, pub page_pad: f32, pub gutter: f32,
}

pub fn tok() -> Tok {
    Tok {
        bg: h("#0E1117"), surface: h("#151922"), raised: h("#1C222E"), line: h("#FFFFFF12"), line_strong: h("#FFFFFF22"),
        fg: h("#EEF1F7"), fg2: h("#A7AEBD"), fg3: h("#7E8698"), primary: h("#86B8FF"), on_primary: h("#0B1730"),
        accent: h("#86B8FF"), highlight: h("#E2BC63"), ok: h("#5DD6A2"),
        series: ["#86B8FF", "#FF9F70", "#6FD8C6", "#E596DA", "#E2BC63", "#A99BFF", "#FF8DA1", "#9AD66C"].map(h),
        top_highlight: h("#FFFFFF1E"), aura: 0.22, r_lg: 20.0, page_pad: 20.0, gutter: 16.0,
    }
}

/// Un gradino della scala tipografica: dimensione, interlinea, peso, tracking in em.
pub struct T(f32, f32, f32, f32);

impl T {
    pub const EYEBROW: T = T(11.5, 16.0, 600.0, 0.06);
    pub const SMALL: T = T(13.0, 18.0, 400.0, 0.0);
    pub const BODY: T = T(14.5, 22.0, 400.0, -0.005);
    pub const LEAD: T = T(16.5, 26.0, 400.0, -0.01);
    pub const TITLE: T = T(19.0, 26.0, 600.0, -0.015);
    pub const HEADING: T = T(24.0, 30.0, 600.0, -0.02);
    pub const DISPLAY: T = T(30.0, 36.0, 650.0, -0.025);
    pub const HERO: T = T(38.0, 44.0, 700.0, -0.03);

    pub const fn style(&self) -> TextStyle { self.font(self.2) }
    pub const fn font(&self, weight: f32) -> TextStyle { TextStyle::new(self.0, weight).lh(self.1).tracking(self.3 * self.0) }
}
