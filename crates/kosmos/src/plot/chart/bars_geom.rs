//! Calcolo puro di `BarChart`: impilamento, larghezze di gruppo, rettangoli in pixel e hit-test.

/// Come si affiancano le serie in una categoria.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Grouped,
    Stacked,
}

/// Tratto di una barra sull'asse dei valori, in unità dei dati: `(da, a)`.
pub type Span = (f64, f64);

fn finite(v: f64) -> f64 {
    if v.is_finite() { v } else { 0. }
}

/// Tratti `[serie][categoria]`. Affiancate: ognuna parte da zero. Impilate: i valori positivi salgono, i negativi
/// scendono dallo zero, ciascun segno sul proprio mucchio. Un valore ignoto (NaN) vale zero; le serie spente (`hidden`)
/// restano a zero e non occupano posto.
pub fn stack(values: &[&[f64]], hidden: &[bool], mode: Mode) -> Vec<Vec<Span>> {
    let cats = values.iter().map(|v| v.len()).max().unwrap_or(0);
    let (mut up, mut down) = (vec![0f64; cats], vec![0f64; cats]);
    values
        .iter()
        .enumerate()
        .map(|(s, vs)| {
            (0..cats)
                .map(|c| {
                    let v = if hidden.get(s).copied().unwrap_or(false) { 0. } else { finite(vs.get(c).copied().unwrap_or(0.)) };
                    match mode {
                        Mode::Grouped => (0., v),
                        Mode::Stacked if v >= 0. => {
                            let from = up[c];
                            up[c] += v;
                            (from, up[c])
                        }
                        Mode::Stacked => {
                            let from = down[c];
                            down[c] += v;
                            (from, down[c])
                        }
                    }
                })
                .collect()
        })
        .collect()
}

/// Estremi dell'asse dei valori: sempre include lo zero.
pub fn value_extent(spans: &[Vec<Span>]) -> (f64, f64) {
    spans.iter().flatten().fold((0f64, 0f64), |(lo, hi), &(a, b)| (lo.min(a).min(b), hi.max(a).max(b)))
}

/// Passo fra due categorie e larghezza di una barra, in pixel, lungo l'asse delle categorie.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub pitch: f32,
    pub bar: f32,
    /// Spazio fra due barre dello stesso gruppo.
    pub gap: f32,
    pub slots: usize,
}

const GROUP_FILL: f32 = 0.72;
pub const MAX_BAR: f32 = 34.;
const SLOT_GAP: f32 = 3.;
/// Fessura fra due classi contigue di un istogramma.
pub const HIST_GAP: f32 = 1.;

/// `extent` px divisi in `cats` categorie; `slots` barre per gruppo (1 se impilate). Il gruppo occupa il 72 % del
/// passo, ogni barra al più `MAX_BAR` px.
pub fn layout(extent: f32, cats: usize, slots: usize) -> Layout {
    let slots = slots.max(1);
    let pitch = extent / cats.max(1) as f32;
    let gap = if slots > 1 { SLOT_GAP } else { 0. };
    let bar = ((pitch * GROUP_FILL - gap * (slots - 1) as f32) / slots as f32).clamp(1., MAX_BAR);
    Layout { pitch, bar, gap, slots }
}

/// Come [`layout`] ma per un istogramma: le barre riempiono il passo lasciando solo `HIST_GAP` px fra una classe e
/// l'altra, senza tetto di larghezza; le serie affiancate si dividono la classe senza fessura.
pub fn histogram_layout(extent: f32, cats: usize, slots: usize) -> Layout {
    let slots = slots.max(1);
    let pitch = extent / cats.max(1) as f32;
    Layout { pitch, bar: ((pitch - HIST_GAP) / slots as f32).max(1.), gap: 0., slots }
}

impl Layout {
    /// Pixel di una posizione categoriale frazionaria: 0 è l'inizio della prima categoria, 1 la sua fine (e l'inizio
    /// della seconda), `cats` la fine dell'ultima. Serve ai marcatori (il p95 di un istogramma a 6,2 classi).
    pub fn at(&self, pos: f64) -> f32 {
        pos as f32 * self.pitch
    }

    /// Inizio e lunghezza della barra `slot` della categoria `cat`, centrata nel suo passo.
    pub fn bar_span(&self, cat: usize, slot: usize) -> (f32, f32) {
        let group = self.bar * self.slots as f32 + self.gap * (self.slots - 1) as f32;
        let start = self.pitch * (cat as f32 + 0.5) - group * 0.5;
        (start + (self.bar + self.gap) * slot as f32, self.bar)
    }

    /// Categoria sotto la coordinata `pos` (px dall'inizio dell'asse delle categorie).
    pub fn category_at(&self, pos: f32, cats: usize) -> Option<usize> {
        if pos < 0. || self.pitch <= 0. {
            return None;
        }
        Some((pos / self.pitch) as usize).filter(|c| *c < cats)
    }
}

/// Rettangolo in pixel locali all'area.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// Una etichetta ogni quante categorie perché, larghe `longest` px e separate da `gap`, non si tocchino: la prima c'è sempre.
pub fn label_step(longest: f32, gap: f32, pitch: f32) -> usize {
    if pitch <= 0. { 1 } else { ((longest + gap) / pitch).ceil().max(1.) as usize }
}

/// Rettangolo di un tratto. `along` = (inizio, lunghezza) sull'asse delle categorie; `a`,`b` = pixel dei due estremi del
/// tratto sull'asse dei valori. Verticale: categorie su x, valori su y; orizzontale: scambiati. Lunghezza minima 2 px
/// per un tratto non nullo (un valore piccolo resta visibile).
pub fn rect(vertical: bool, along: (f32, f32), a: f32, b: f32) -> Rect {
    let (lo, len) = (a.min(b), (a - b).abs().max(if a == b { 0. } else { 2. }));
    if vertical { Rect { x: along.0, y: lo, w: along.1, h: len } } else { Rect { x: lo, y: along.0, w: len, h: along.1 } }
}

/// Il rettangolo con l'estensione sull'asse dei valori scalata di `k` (0..1) attorno allo zero (`zero_px`): l'ingresso
/// fa crescere le barre dalla linea di base senza ricostruire nulla.
pub fn grow(r: Rect, vertical: bool, zero_px: f32, k: f32) -> Rect {
    let scale = |start: f32, len: f32| (zero_px + (start - zero_px) * k, len * k);
    if vertical {
        let (y, h) = scale(r.y, r.h);
        Rect { y, h, ..r }
    } else {
        let (x, w) = scale(r.x, r.w);
        Rect { x, w, ..r }
    }
}

/// Sposta lungo un asse l'etichetta `[start, start+len]` se la linea di riferimento a `line` la attraversa: verso la
/// fine dell'asse (`after`, oltre la linea) o verso l'inizio (prima della linea), con `pad` di respiro.
pub fn clear_of_line(start: f32, len: f32, line: f32, after: bool, pad: f32) -> f32 {
    // Una linea ignota (NaN) non sta nell'intervallo: l'etichetta resta dov'è.
    if !(start - pad..=start + len + pad).contains(&line) {
        return start;
    }
    if after { line + pad } else { line - len - pad }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_step_thins_until_labels_do_not_touch() {
        assert_eq!(label_step(14., 8., 70.), 1);
        // 14 etichette da 3 caratteri (~22 px) in 280 px: passo 20 → una ogni 2.
        assert_eq!(label_step(22., 8., 20.), 2);
        assert_eq!(label_step(60., 8., 20.), 4);
        assert_eq!(label_step(60., 8., 0.), 1);
    }

    #[test]
    fn stacked_accumulates_and_skips_hidden() {
        let (a, b, c) = ([10., 20.], [5., f64::NAN], [1., 2.]);
        let s = stack(&[&a, &b, &c], &[false, false, false], Mode::Stacked);
        assert_eq!(s[0], vec![(0., 10.), (0., 20.)]);
        assert_eq!(s[1], vec![(10., 15.), (20., 20.)]);
        assert_eq!(s[2], vec![(15., 16.), (20., 22.)]);
        let s = stack(&[&a, &b, &c], &[false, true, false], Mode::Stacked);
        assert_eq!(s[2][0], (10., 11.));
        assert_eq!(value_extent(&s), (0., 22.));
    }

    #[test]
    fn negatives_stack_downwards_on_their_own() {
        let (a, b, c) = ([4.], [-3.], [-2.]);
        let s = stack(&[&a, &b, &c], &[], Mode::Stacked);
        assert_eq!((s[0][0], s[1][0], s[2][0]), ((0., 4.), (0., -3.), (-3., -5.)));
        assert_eq!(value_extent(&s), (-5., 4.));
    }

    #[test]
    fn grouped_starts_at_zero_and_pads_short_series() {
        let (a, b) = ([3., 4.], [7.]);
        let s = stack(&[&a, &b], &[], Mode::Grouped);
        assert_eq!(s[1], vec![(0., 7.), (0., 0.)]);
    }

    #[test]
    fn layout_centres_group_and_caps_bar_width() {
        let l = layout(700., 7, 1);
        assert_eq!((l.pitch, l.bar), (100., MAX_BAR));
        assert_eq!(l.bar_span(0, 0), (50. - MAX_BAR / 2., MAX_BAR));
        let g = layout(700., 7, 3);
        assert!((g.bar - (72. - 6.) / 3.).abs() < 1e-4, "{g:?}");
        let (s0, _) = g.bar_span(2, 0);
        let (s2, w) = g.bar_span(2, 2);
        assert!(((s0 + s2 + w) * 0.5 - 250.).abs() < 1e-3, "il gruppo è centrato nel passo");
        assert!(s0 >= 200. && s2 + w <= 300.);
        assert_eq!(layout(10., 100, 1).bar, 1., "mai sotto 1 px");
    }

    #[test]
    fn histogram_bars_are_contiguous_with_one_pixel_gap() {
        let h = histogram_layout(330., 11, 1);
        assert_eq!((h.pitch, h.bar, h.gap), (30., 30. - HIST_GAP, 0.));
        let (s0, w0) = h.bar_span(0, 0);
        let (s1, _) = h.bar_span(1, 0);
        assert!((s1 - (s0 + w0) - HIST_GAP).abs() < 1e-4, "fra due classi c'è solo la fessura");
        assert!((s0 - HIST_GAP * 0.5).abs() < 1e-4);
        assert!(histogram_layout(3300., 11, 1).bar > MAX_BAR, "nessun tetto di larghezza");
        let g = histogram_layout(330., 11, 2);
        let ((a, wa), (b, wb)) = (g.bar_span(3, 0), g.bar_span(3, 1));
        assert!((b - (a + wa)).abs() < 1e-4 && (wa - wb).abs() < 1e-4, "serie affiancate senza fessura");
        assert_eq!(histogram_layout(5., 100, 1).bar, 1., "mai sotto 1 px");
    }

    #[test]
    fn fractional_position_is_in_category_units() {
        let h = histogram_layout(330., 11, 1);
        assert!((h.at(6.2) - 186.).abs() < 1e-3, "p95 a 6,2 classi");
        assert_eq!((h.at(0.), h.at(11.)), (0., 330.));
        assert_eq!(layout(300., 3, 1).at(1.5), 150., "vale anche fuori dall'istogramma: 1,5 è il centro della seconda");
    }

    #[test]
    fn category_hit_test() {
        let l = layout(300., 3, 1);
        assert_eq!(l.category_at(0., 3), Some(0));
        assert_eq!(l.category_at(150., 3), Some(1));
        assert_eq!(l.category_at(299.9, 3), Some(2));
        assert_eq!((l.category_at(300., 3), l.category_at(-1., 3)), (None, None));
    }

    #[test]
    fn grow_scales_around_the_baseline() {
        let r = Rect { x: 0., y: 40., w: 10., h: 60. };
        assert_eq!(grow(r, true, 100., 0.5), Rect { x: 0., y: 70., w: 10., h: 30. });
        assert_eq!(grow(r, true, 100., 1.), r);
        assert_eq!(grow(r, true, 100., 0.).h, 0.);
        let neg = Rect { x: 0., y: 100., w: 10., h: 20. };
        assert_eq!(grow(neg, true, 100., 0.5), Rect { x: 0., y: 100., w: 10., h: 10. });
        assert_eq!(grow(Rect { x: 10., y: 0., w: 50., h: 8. }, false, 10., 0.5), Rect { x: 10., y: 0., w: 25., h: 8. });
    }

    #[test]
    fn rect_orientation_and_minimum() {
        assert_eq!(rect(true, (10., 20.), 100., 40.), Rect { x: 10., y: 40., w: 20., h: 60. });
        assert_eq!(rect(false, (10., 20.), 0., 50.), Rect { x: 0., y: 10., w: 50., h: 20. });
        assert_eq!(rect(true, (0., 5.), 100., 99.).h, 2.);
        assert_eq!(rect(true, (0., 5.), 100., 100.).h, 0.);
    }

    #[test]
    fn etichetta_sposta_oltre_la_linea_solo_se_la_taglia() {
        use super::clear_of_line;
        // verticale: etichetta [40, 53], linea a 46 -> sopra la linea
        assert_eq!(clear_of_line(40., 13., 46., false, 3.), 46. - 13. - 3.);
        // lontana: invariata
        assert_eq!(clear_of_line(40., 13., 80., false, 3.), 40.);
        assert_eq!(clear_of_line(40., 13., 10., false, 3.), 40.);
        // orizzontale: etichetta [100, 130], linea a 110 -> a destra della linea
        assert_eq!(clear_of_line(100., 30., 110., true, 3.), 113.);
        // sul bordo (entro il respiro) si sposta
        assert_eq!(clear_of_line(40., 13., 55., false, 3.), 55. - 13. - 3.);
    }

    #[test]
    fn un_riferimento_ignoto_non_sposta_le_etichette() {
        assert_eq!(clear_of_line(40., 13., f32::NAN, false, 3.), 40.);
        assert_eq!(clear_of_line(40., 13., f32::NAN, true, 3.), 40.);
    }

    #[test]
    fn infinito_e_serie_vuote_valgono_zero() {
        let s = stack(&[&[f64::INFINITY, f64::NEG_INFINITY, f64::NAN], &[]], &[], Mode::Stacked);
        assert_eq!(value_extent(&s), (0., 0.));
        assert!(stack(&[], &[], Mode::Grouped).is_empty());
    }
}
