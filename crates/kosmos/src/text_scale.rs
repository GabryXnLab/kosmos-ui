//! Scala del testo dell'utente (P-10): un fattore (1,25 = «testo più grande» del sistema) che ingrandisce la scala
//! tipografica, le altezze dei controlli e la spaziatura insieme, così il testo non esce dal suo controllo.

use crate::theme::Theme;
use crate::tokens::{TypeScale, TypeStyle};

fn style(s: TypeStyle, k: f32) -> TypeStyle {
    TypeStyle { size: s.size * k, line_height: s.line_height * k, ..s }
}

impl Theme {
    /// Il tema con testo e misure legate al testo moltiplicati per `k` (1 = invariato). Raggi, larghezze di colonna e
    /// breakpoint restano: sono geometria della finestra, non del corpo del testo; così gli spessori `hairline`, `stroke`, `bar`.
    pub fn scaled(mut self, k: f32) -> Theme {
        if (k - 1.).abs() < 1e-3 {
            return self;
        }
        let t = self.type_scale;
        self.type_scale = TypeScale {
            nano: style(t.nano, k), micro: style(t.micro, k), eyebrow: style(t.eyebrow, k), caption: style(t.caption, k), small: style(t.small, k), body_compact: style(t.body_compact, k), body: style(t.body, k), lead: style(t.lead, k),
            title: style(t.title, k), heading: style(t.heading, k), display: style(t.display, k), hero: style(t.hero, k),
        };
        let s = &mut self.shape;
        for p in [&mut s.control_h, &mut s.control_h_sm, &mut s.control_h_lg, &mut s.control_h_xs, &mut s.row_h, &mut s.icon, &mut s.icon_xs, &mut s.icon_sm] {
            *p *= k;
        }
        let sp = &mut self.space;
        for p in [&mut sp.s0_5, &mut sp.s1, &mut sp.s1_5, &mut sp.s2, &mut sp.s2_5, &mut sp.s3, &mut sp.s3_5, &mut sp.s4, &mut sp.s5, &mut sp.s6, &mut sp.s8, &mut sp.s10, &mut sp.s12] {
            *p *= k;
        }
        let c = &mut self.controls;
        // Geometria che non segue il corpo del testo (anello di focus, bersaglio minimo, margine della tabella): il test
        // `scaling_covers_every_pixel_field` ne tiene l'elenco, ogni altro campo `Pixels` va qui sotto.
        for p in [&mut c.switch_h, &mut c.progress_h, &mut c.card_pad] {
            *p *= k;
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use crate::presets;

    /// Campi `Pixels` di `Controls` che la scala non tocca, con il perché.
    const FIXED: &[&str] = &[
        "focus_ring_w",      // l'alto contrasto lo fissa a parte
        "table_outer_pad_x", // geometria di finestra
        "min_target",        // WCAG 2.5.8 in px, non segue il testo
    ];

    /// Per ogni campo di `Controls` il suo testo `Debug` (le righe di primo livello dell'albero stampato).
    fn fields(c: &crate::tokens::Controls) -> Vec<(String, String)> {
        let dump = format!("{c:#?}");
        let mut out: Vec<(String, String)> = Vec::new();
        for line in dump.lines().skip(1) {
            match line.strip_prefix("    ").filter(|r| !r.starts_with(' ')) {
                Some(r) if r.contains(": ") => {
                    let (n, v) = r.split_once(": ").unwrap();
                    out.push((n.to_string(), v.to_string()));
                }
                _ => {
                    if let Some(last) = out.last_mut() {
                        last.1.push_str(line.trim());
                    }
                }
            }
        }
        out
    }

    /// Un campo `Pixels` nuovo di `Controls` che non entra in `Theme::scaled` (né in `FIXED`) rompe l'1,25 sui preset che lo usano.
    #[test]
    fn scaling_covers_every_pixel_field() {
        for t in [presets::athena(), presets::riftgate_mono()] {
            let (base, scaled) = (fields(&t.controls), fields(&t.scaled(1.25).controls));
            for ((n, a), (_, b)) in base.iter().zip(&scaled) {
                let has_px = a.contains("px");
                let all_zero = !has_px || !a.chars().any(|ch| ('1'..='9').contains(&ch));
                assert!(all_zero || a != b || FIXED.contains(&n.as_str()), "Controls::{n} ({a}) non è scalato da Theme::scaled né in FIXED");
            }
        }
    }
}
