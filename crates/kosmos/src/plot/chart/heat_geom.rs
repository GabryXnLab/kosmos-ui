//! Calcolo puro di `CalendarHeatmap`: date del calendario gregoriano (senza dipendenze), griglia settimane × giorni,
//! etichette dei mesi, livelli di intensità e misure delle celle.

/// Una data civile `(anno, mese 1-12, giorno 1-31)`.
pub type Ymd = (i32, u32, u32);

/// `CalDate` (mese e giorno `u8`) come `Ymd`: `CalendarHeatmap` prende l'una o l'altra senza conversioni a mano.
impl From<crate::CalDate> for Ymd {
    fn from(d: crate::CalDate) -> Self {
        (d.y, u32::from(d.m), u32::from(d.d))
    }
}

/// Giorni dal 1970-01-01 (algoritmo di Howard Hinnant, calendario gregoriano proletticco).
pub fn days_from_civil((y, m, d): Ymd) -> i64 {
    let y = i64::from(y) - i64::from(m <= 2);
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = (i64::from(m) + 9) % 12;
    let doy = (153 * mp + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Inverso di `days_from_civil`.
pub fn civil_from_days(z: i64) -> Ymd {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    ((yoe + era * 400 + i64::from(m <= 2)) as i32, m, d)
}

/// Giorno della settimana, 0 = lunedì … 6 = domenica.
pub fn weekday(days: i64) -> usize {
    (days + 3).rem_euclid(7) as usize
}

/// La data esiste nel calendario (30 febbraio e 31 aprile no, il 29 febbraio solo negli anni bisestili).
pub fn is_valid(date: Ymd) -> bool {
    (1..=12).contains(&date.1) && civil_from_days(days_from_civil(date)) == date
}

/// Griglia a colonne = settimane (da lunedì), righe = giorni lun-dom, dal primo all'ultimo giorno incluso.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid {
    /// Il lunedì della prima settimana (può precedere `first`).
    pub start: i64,
    pub first: i64,
    pub last: i64,
    pub weeks: usize,
}

impl Grid {
    pub fn new(first: i64, last: i64) -> Option<Grid> {
        if last < first {
            return None;
        }
        let start = first - weekday(first) as i64;
        Some(Grid { start, first, last, weeks: ((last - start) / 7 + 1) as usize })
    }

    /// Colonna e riga di un giorno dell'intervallo.
    pub fn cell(&self, day: i64) -> Option<(usize, usize)> {
        (self.first..=self.last).contains(&day).then(|| (((day - self.start) / 7) as usize, weekday(day)))
    }

    /// Il giorno di una cella, `None` se cade fuori dall'intervallo (i giorni prima del primo e dopo l'ultimo).
    pub fn day_at(&self, col: usize, row: usize) -> Option<i64> {
        let day = self.start + (col * 7 + row) as i64;
        (col < self.weeks && row < 7 && (self.first..=self.last).contains(&day)).then_some(day)
    }

    /// Etichette dei mesi `(colonna, mese 1-12)`: sulla colonna in cui cade il giorno 1, con almeno `MIN_GAP`
    /// colonne dall'etichetta precedente; la prima colonna porta sempre il suo mese (come il mockup) e il mese nuovo troppo
    /// vicino cede.
    pub fn month_labels(&self) -> Vec<(usize, u32)> {
        let starts: Vec<(usize, u32)> = (1..self.weeks)
            .filter_map(|col| (0..7).find_map(|r| self.day_at(col, r).map(civil_from_days).filter(|d| d.2 == 1)).map(|d| (col, d.1)))
            .collect();
        let mut out = vec![(0, civil_from_days(self.first).1)];
        let mut last = 0;
        for (col, month) in starts {
            if col - last >= MIN_GAP {
                out.push((col, month));
                last = col;
            }
        }
        out
    }
}

const MIN_GAP: usize = 3;

/// Soglie dei livelli 2, 3 e 4 sono i quartili dei valori positivi; sotto la prima il livello è 1. Senza valori positivi
/// le soglie sono tutte 0 (ogni positivo sarebbe livello 4).
pub fn quantile_levels(values: impl Iterator<Item = f64>) -> [f64; 3] {
    let mut v: Vec<f64> = values.filter(|v| v.is_finite() && *v > 0.).collect();
    if v.is_empty() {
        return [0.; 3];
    }
    v.sort_by(f64::total_cmp);
    let q = |f: f64| v[((v.len() - 1) as f64 * f).round() as usize];
    [q(0.25), q(0.5), q(0.75)]
}

/// Livello 0 (nessuna attività) … 4: `v <= 0` → 0; sotto `t[0]` → 1; sotto `t[1]` → 2; sotto `t[2]` → 3; altrimenti 4.
pub fn level_of(v: f64, t: &[f64; 3]) -> u8 {
    if v <= 0. {
        0
    } else if v < t[0] {
        1
    } else if v < t[1] {
        2
    } else if v < t[2] {
        3
    } else {
        4
    }
}

const LEFT: f32 = 30.;
const TOP: f32 = 20.;
/// Lato massimo di una cella quando l'altezza segue la larghezza (`CalendarHeatmap::fit_width`).
pub const MAX_CELL: f32 = 40.;

/// Misure della griglia in pixel locali al riquadro.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metrics {
    pub cell: f32,
    pub gap: f32,
    pub left: f32,
    pub top: f32,
}

impl Metrics {
    /// Celle quadrate che stanno in `w × h` con `weeks` colonne e 7 righe; più colonne = interstizio più stretto.
    pub fn fit(w: f32, h: f32, weeks: usize) -> Metrics {
        let gap = if weeks <= 30 { 4. } else if weeks <= 60 { 2. } else { 1. };
        let by_w = (w - LEFT - weeks.saturating_sub(1) as f32 * gap) / weeks.max(1) as f32;
        let by_h = (h - TOP - 6. * gap) / 7.;
        Metrics { cell: by_w.min(by_h).max(1.), gap, left: LEFT, top: TOP }
    }

    /// Altezza che fa riempire la larghezza `w` a `weeks` colonne di celle quadrate (lato non oltre `MAX_CELL`).
    pub fn natural_height(w: f32, weeks: usize) -> f32 {
        let m = Metrics::fit(w, f32::INFINITY, weeks);
        let cell = m.cell.min(MAX_CELL);
        TOP + 7. * cell + 6. * m.gap
    }

    /// Angolo in alto a sinistra della cella.
    pub fn origin(&self, col: usize, row: usize) -> (f32, f32) {
        (self.left + col as f32 * (self.cell + self.gap), self.top + row as f32 * (self.cell + self.gap))
    }

    /// La cella sotto il punto `(x, y)` locale (negli interstizi non c'è nessuna cella).
    pub fn cell_at(&self, x: f32, y: f32, weeks: usize) -> Option<(usize, usize)> {
        let (dx, dy, pitch) = (x - self.left, y - self.top, self.cell + self.gap);
        if dx < 0. || dy < 0. {
            return None;
        }
        let (col, row) = ((dx / pitch) as usize, (dy / pitch) as usize);
        (col < weeks && row < 7 && dx - col as f32 * pitch <= self.cell && dy - row as f32 * pitch <= self.cell).then_some((col, row))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn natural_height_fills_the_width_with_square_cells() {
        // 26 colonne in 1000 px: lato (1000 - 30 - 25 * 4) / 26 = 33,46
        let h = Metrics::natural_height(1000., 26);
        let m = Metrics::fit(1000., h, 26);
        assert!((m.cell - 870. / 26.).abs() < 1e-3 && (h - (20. + 7. * m.cell + 24.)).abs() < 1e-3);
        // Il tetto vale: 4 colonne in 1000 px non fanno celle da 240.
        assert_eq!(Metrics::natural_height(1000., 4), 20. + 7. * MAX_CELL + 24.);
    }

    #[test]
    fn civil_roundtrip_and_known_dates() {
        assert_eq!(days_from_civil((1970, 1, 1)), 0);
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(weekday(days_from_civil((2026, 11, 12))), 3, "giovedì");
        assert_eq!(weekday(days_from_civil((2024, 2, 29))), 3, "giovedì");
        for z in (-800_000..800_000).step_by(997) {
            assert_eq!(days_from_civil(civil_from_days(z)), z);
        }
    }

    #[test]
    fn leap_years() {
        assert!(is_valid((2024, 2, 29)) && is_valid((2000, 2, 29)));
        assert!(!is_valid((2023, 2, 29)) && !is_valid((1900, 2, 29)) && !is_valid((2026, 4, 31)) && !is_valid((2026, 13, 1)));
        assert_eq!(days_from_civil((2025, 3, 1)) - days_from_civil((2024, 3, 1)), 365);
        assert_eq!(days_from_civil((2024, 3, 1)) - days_from_civil((2023, 3, 1)), 366);
    }

    #[test]
    fn grid_starting_mid_week_has_empty_leading_cells() {
        // mer 18 nov 2026 → ven 20 nov: una settimana, righe 2..=4
        let g = Grid::new(days_from_civil((2026, 11, 18)), days_from_civil((2026, 11, 20))).unwrap();
        assert_eq!(g.weeks, 1);
        assert_eq!(civil_from_days(g.start), (2026, 11, 16));
        assert_eq!((g.day_at(0, 1), g.day_at(0, 5)), (None, None));
        assert_eq!(g.day_at(0, 2), Some(g.first));
        assert_eq!(g.cell(g.last), Some((0, 4)));
        assert_eq!(g.cell(g.last + 1), None);
        assert!(Grid::new(5, 4).is_none());
    }

    #[test]
    fn grid_weeks_over_a_leap_year() {
        // 2024 intero: 366 giorni, da lun 1 gen a mar 31 dic → 53 colonne; la domenica 31 dic 2023 non c'è
        let g = Grid::new(days_from_civil((2024, 1, 1)), days_from_civil((2024, 12, 31))).unwrap();
        assert_eq!((g.weeks, g.cell(g.first)), (53, Some((0, 0))));
        assert_eq!(g.cell(days_from_civil((2024, 2, 29))), Some((8, 3)));
        assert_eq!(g.cell(g.last), Some((52, 1)));
        let days: usize = (0..g.weeks).flat_map(|c| (0..7).map(move |r| (c, r))).filter(|&(c, r)| g.day_at(c, r).is_some()).count();
        assert_eq!(days, 366);
        let g5 = Grid::new(days_from_civil((2021, 11, 13)), days_from_civil((2026, 11, 12))).unwrap();
        assert_eq!(g5.weeks, 262);
    }

    #[test]
    fn month_labels_sit_on_the_first_of_the_month_and_keep_distance() {
        let g = Grid::new(days_from_civil((2026, 5, 18)), days_from_civil((2026, 11, 12))).unwrap();
        let labels = g.month_labels();
        assert_eq!(labels[0], (0, 5), "il primo mese visibile resta, giugno (colonna 2) cede");
        assert!(labels.windows(2).all(|w| w[1].0 - w[0].0 >= 3));
        let months: Vec<u32> = labels.iter().map(|l| l.1).collect();
        assert_eq!(months, vec![5, 7, 8, 9, 10, 11]);
        for &(col, m) in &labels[1..] {
            assert!((0..7).any(|r| g.day_at(col, r).map(civil_from_days).is_some_and(|d| d == (2026, m, 1))));
        }
    }

    #[test]
    fn first_label_wins_over_a_close_month_start() {
        // parte la domenica 25 ott: il 1 nov è in colonna 1, troppo vicino, quindi resta ottobre
        let g = Grid::new(days_from_civil((2026, 10, 25)), days_from_civil((2026, 12, 20))).unwrap();
        let labels = g.month_labels();
        assert_eq!(labels[0], (0, 10));
        assert_eq!(labels.iter().filter(|l| l.1 == 11).count(), 0);
        assert_eq!(labels[1], (6, 12));
    }

    #[test]
    fn levels_quartiles_and_thresholds() {
        let t = quantile_levels([0., 10., 20., 30., 40., 50., 60., 70., f64::NAN].into_iter());
        assert_eq!(t, [30., 40., 60.]);
        assert_eq!([0., -1., 5., 20., 39., 40., 49., 50., 99.].map(|v| level_of(v, &t)), [0, 0, 1, 1, 2, 3, 3, 3, 4]);
        assert_eq!(quantile_levels(std::iter::empty()), [0.; 3]);
        assert_eq!(level_of(45., &[45., 90., 150.]), 2, "soglie del mockup");
    }

    #[test]
    fn metrics_fit_and_hit_test() {
        let m = Metrics::fit(900., 300., 26);
        assert_eq!(m.gap, 4.);
        assert!(m.left + 26. * m.cell + 25. * m.gap <= 900.01 && m.top + 7. * m.cell + 6. * m.gap <= 300.01);
        let (x, y) = m.origin(3, 2);
        assert_eq!(m.cell_at(x + 1., y + 1., 26), Some((3, 2)));
        assert_eq!(m.cell_at(x + m.cell + m.gap * 0.5, y + 1., 26), None, "interstizio");
        assert_eq!(m.cell_at(5., 5., 26), None);
        assert_eq!(m.cell_at(x + 1., m.top + 7. * (m.cell + m.gap) + 2., 26), None);
        assert!(Metrics::fit(1000., 300., 262).cell >= 1.);
    }
}
