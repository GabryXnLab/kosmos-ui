//! Parte pura della barra degli strumenti: quale strumento rappresenta un gruppo, quale gruppo è attivo e quali
//! gruppi stanno nella larghezza data. Le misure sono stime (px per carattere), perché il componente non misura il
//! testo: l'app dà la larghezza disponibile e la barra degrada da sola.

use gpui_kit::Pixels;

use crate::tokens::{Controls, Shape, Space};

/// Larghezza di un carattere dell'etichetta in rapporto al corpo del testo (peso medio).
const CHAR_EM: f32 = 0.55;

/// Misure dei gruppi, ricavate dai token del tema: la barra le stima senza misurare il testo, e restano allineate a ciò
/// che `render` disegna solo se vengono dagli stessi token.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metrics {
    /// Spazio fra due gruppi.
    pub gap: f32,
    /// Larghezza di un gruppo a sola icona (bordi compresi).
    pub icon_w: f32,
    /// Lato del pulsante «altro».
    pub more_w: f32,
    /// Larghezza stimata di un carattere dell'etichetta.
    pub char_w: f32,
    /// Icona, spazi e bordi di un gruppo con etichetta, senza il testo.
    pub label_pad: f32,
    /// Freccia della tendina con il suo filetto.
    pub drop_w: f32,
}

impl Metrics {
    /// Le misure che `render` usa: pulsanti di `control_h_sm`, pillola di `control_h`, spazi di `Space`.
    pub fn from_tokens(sp: &Space, s: &Shape, controls: &Controls, small: Pixels) -> Self {
        let edges = f32::from(s.hairline) * 2.;
        Self {
            gap: f32::from(sp.s2),
            icon_w: f32::from(s.control_h_sm) + edges,
            more_w: f32::from(s.control_h),
            char_w: f32::from(small) * CHAR_EM,
            label_pad: f32::from(s.icon + sp.s2_5 * 2. + sp.s1_5) + edges,
            drop_w: f32::from(controls.min_target + s.hairline),
        }
    }
}

/// Cosa serve a misurare un gruppo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Measure {
    pub label_chars: usize,
    /// Ha la tendina (più di uno strumento).
    pub split: bool,
}

/// Quante etichette si mostrano.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabelMode {
    All,
    /// Solo quella del gruppo attivo: le altre sono a sola icona (con il tooltip).
    ActiveOnly,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fit {
    pub labels: LabelMode,
    /// Per ogni gruppo: sta in barra (`true`) o va nel menu «altro» (`false`).
    pub visible: Vec<bool>,
}

impl Fit {
    pub fn has_overflow(&self) -> bool {
        self.visible.iter().any(|v| !v)
    }
}

pub fn group_width(m: Measure, with_label: bool, k: &Metrics) -> f32 {
    let main = if with_label { k.label_pad + m.label_chars as f32 * k.char_w } else { k.icon_w };
    main + if m.split { k.drop_w } else { 0. }
}

fn row_width(widths: impl Iterator<Item = f32>, k: &Metrics) -> f32 {
    let (sum, n) = widths.fold((0., 0usize), |(s, n), w| (s + w, n + 1));
    sum + k.gap * n.saturating_sub(1) as f32
}

/// Indice dello strumento che rappresenta un gruppo: quello attivo se è del gruppo, poi l'ultimo scelto dall'app
/// (`remembered`), poi il primo. `None` solo per un gruppo vuoto.
pub fn representative(ids: &[&str], active: Option<&str>, remembered: Option<&str>) -> Option<usize> {
    let find = |id: Option<&str>| id.and_then(|id| ids.iter().position(|i| *i == id));
    find(active).or(find(remembered)).or((!ids.is_empty()).then_some(0))
}

/// Indice del gruppo che contiene lo strumento attivo (`groups` = gli id degli strumenti di ogni gruppo).
pub fn active_group(groups: &[Vec<&str>], active: Option<&str>) -> Option<usize> {
    let a = active?;
    groups.iter().position(|g| g.contains(&a))
}

/// Scelta in tre passi: tutte le etichette; solo quella del gruppo attivo; gruppi a sola icona e quelli che non
/// stanno nel menu «altro». Il gruppo attivo resta in barra finché c'è posto per lui, gli altri si tolgono dalla
/// coda (il primo che non entra ferma l'elenco: l'ordine in barra non si salta).
pub fn fit(groups: &[Measure], active: Option<usize>, avail: f32, k: &Metrics) -> Fit {
    let all = |labels| Fit { labels, visible: vec![true; groups.len()] };
    if row_width(groups.iter().map(|m| group_width(*m, true, k)), k) <= avail {
        return all(LabelMode::All);
    }
    let compact = |i: usize, m: &Measure| group_width(*m, active == Some(i), k);
    if row_width(groups.iter().enumerate().map(|(i, m)| compact(i, m)), k) <= avail {
        return all(LabelMode::ActiveOnly);
    }
    let mut left = avail - k.more_w - k.gap;
    let mut visible = vec![false; groups.len()];
    if let Some(a) = active.filter(|a| *a < groups.len()) {
        let w = compact(a, &groups[a]);
        if w <= left {
            visible[a] = true;
            left -= w + k.gap;
        }
    }
    for (i, m) in groups.iter().enumerate() {
        if visible[i] {
            continue;
        }
        let w = compact(i, m);
        if w > left {
            break;
        }
        visible[i] = true;
        left -= w + k.gap;
    }
    Fit { labels: LabelMode::ActiveOnly, visible }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Le misure stimate dei preset prima dei token (gap 8, bottone 34, 7,2 px per carattere).
    const K: Metrics = Metrics { gap: 8., icon_w: 34., more_w: 34., char_w: 7.2, label_pad: 43., drop_w: 25. };

    fn m(chars: usize, split: bool) -> Measure {
        Measure { label_chars: chars, split }
    }

    fn sample() -> Vec<Measure> {
        vec![m(6, false), m(5, true), m(7, true), m(8, true), m(6, true)]
    }

    #[test]
    fn representative_prefers_active_then_remembered_then_first() {
        let ids = ["a", "b", "c"];
        assert_eq!(representative(&ids, Some("c"), Some("b")), Some(2));
        assert_eq!(representative(&ids, Some("x"), Some("b")), Some(1));
        assert_eq!(representative(&ids, None, Some("x")), Some(0));
        assert_eq!(representative(&[], Some("a"), None), None);
    }

    #[test]
    fn only_one_group_is_active() {
        let groups = vec![vec!["move"], vec!["point", "mid"], vec!["zero", "area"]];
        assert_eq!(active_group(&groups, Some("area")), Some(2));
        assert_eq!(active_group(&groups, Some("move")), Some(0));
        assert_eq!(active_group(&groups, Some("nope")), None);
        assert_eq!(active_group(&groups, None), None);
    }

    #[test]
    fn wide_bar_shows_everything_with_labels() {
        let f = fit(&sample(), Some(0), 2000., &K);
        assert_eq!(f.labels, LabelMode::All);
        assert!(!f.has_overflow());
    }

    #[test]
    fn medium_bar_keeps_only_the_active_label() {
        let g = sample();
        let full = row_width(g.iter().map(|m| group_width(*m, true, &K)), &K);
        let f = fit(&g, Some(0), full - 1., &K);
        assert_eq!(f.labels, LabelMode::ActiveOnly);
        assert!(!f.has_overflow());
    }

    #[test]
    fn narrow_bar_overflows_from_the_tail_and_reserves_the_more_button() {
        let g = sample();
        let f = fit(&g, Some(0), 260., &K);
        assert_eq!(f.labels, LabelMode::ActiveOnly);
        assert!(f.has_overflow());
        let shown: Vec<_> = f.visible.iter().copied().take_while(|v| *v).collect();
        assert!(!shown.is_empty() && f.visible[shown.len()..].iter().all(|v| !v));
        let used = row_width(g.iter().enumerate().filter(|(i, _)| f.visible[*i]).map(|(i, m)| group_width(*m, i == 0, &K)), &K);
        assert!(used + K.gap + K.more_w <= 260.);
    }

    #[test]
    fn active_group_stays_visible_when_it_was_at_the_tail() {
        let g = sample();
        let f = fit(&g, Some(4), 200., &K);
        assert!(f.visible[4], "{f:?}");
        assert!(f.has_overflow());
    }

    #[test]
    fn nothing_fits_when_the_bar_is_tiny() {
        let f = fit(&sample(), None, 40., &K);
        assert!(f.visible.iter().all(|v| !v));
    }

    #[test]
    fn empty_bar_is_never_overflowing() {
        let f = fit(&[], None, 0., &K);
        assert!(!f.has_overflow());
    }
}
