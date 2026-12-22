//! Geometria pura del calendario: griglia del mese, sovrapposizioni in colonne, pixel ↔ minuti, trascinamento.

use super::date::{CalDate, CalMoment, CalRange, DAY_MIN};

/// Le 42 date (6 settimane da lunedì) che coprono il mese di `anchor`.
pub fn month_grid(anchor: CalDate) -> [CalDate; 42] {
    let first = anchor.month_start().week_start();
    std::array::from_fn(|i| first.add_days(i as i64))
}

/// Minuto più vicino multiplo di `snap`.
pub fn snap_round(minute: i32, snap: i32) -> i32 {
    let s = snap.max(1);
    (minute + s / 2).div_euclid(s) * s
}

pub fn snap_floor(minute: i32, snap: i32) -> i32 {
    minute.div_euclid(snap.max(1)) * snap.max(1)
}

pub fn snap_ceil(minute: i32, snap: i32) -> i32 {
    -snap_floor(-minute, snap)
}

/// Minuti (non agganciati) di una coordinata y nel corpo della griglia che parte da `from_h`.
pub fn y_to_minutes(y: f32, hour_h: f32, from_h: i32) -> f32 {
    from_h as f32 * 60. + y / hour_h * 60.
}

pub fn minutes_to_y(minute: i32, hour_h: f32, from_h: i32) -> f32 {
    (minute as f32 / 60. - from_h as f32) * hour_h
}

/// Posizione di un evento affiancato: colonna `col` su `cols` (larghezza `1/cols`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lane {
    pub col: usize,
    pub cols: usize,
}

/// Affianca gli eventi che si sovrappongono: `spans` = (inizio, fine) in minuti, esito nello stesso ordine.
/// Ogni gruppo di eventi concatenati dalle sovrapposizioni condivide il numero di colonne.
pub fn layout_overlaps(spans: &[(i32, i32)]) -> Vec<Lane> {
    let mut order: Vec<usize> = (0..spans.len()).collect();
    order.sort_by_key(|&i| (spans[i].0, std::cmp::Reverse(spans[i].1)));
    let mut out = vec![Lane { col: 0, cols: 1 }; spans.len()];
    let mut group: Vec<usize> = Vec::new();
    let mut ends: Vec<i32> = Vec::new();
    let mut group_end = i32::MIN;
    let flush = |group: &mut Vec<usize>, ends: &mut Vec<i32>, out: &mut Vec<Lane>| {
        for &i in group.iter() {
            out[i].cols = ends.len();
        }
        group.clear();
        ends.clear();
    };
    for i in order {
        let (s, e) = spans[i];
        if s >= group_end {
            flush(&mut group, &mut ends, &mut out);
        }
        let col = ends.iter().position(|&end| end <= s).unwrap_or_else(|| {
            ends.push(0);
            ends.len() - 1
        });
        ends[col] = e.max(s + 1);
        out[i].col = col;
        group.push(i);
        group_end = group_end.max(e.max(s + 1));
    }
    flush(&mut group, &mut ends, &mut out);
    out
}

/// Altezze (px) a cui la scheda guadagna righe: sotto `CARD_TINY` niente icona; da `CARD_TWO` il titolo va su due righe
/// (un evento di 60 min a 40 px/ora è alto 38); l'ora ha bisogno di titolo a due righe più la propria (3 righe).
pub const CARD_TINY: f32 = 30.;
pub const CARD_TWO: f32 = 36.;
pub const CARD_TIME: f32 = 56.;
pub const CARD_SUB: f32 = 74.;
/// Con eventi affiancati il carattere è più piccolo e l'ora è solo quella d'inizio: bastano 2 righe + ora.
const CARD_TIME_NARROW: f32 = 48.;

/// Come si compone la scheda di un evento nella settimana, dato il numero di colonne e l'altezza: più eventi affiancati
/// lasciano poco spazio al titolo, che perde l'icona, il sottotitolo, l'ora di fine e metà del margine laterale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct CardFit {
    pub icon: bool,
    pub title_lines: usize,
    pub time: bool,
    /// Solo l'ora d'inizio (eventi affiancati).
    pub start_only: bool,
    pub subtitle: bool,
    /// Carattere ridotto (eyebrow) e margine laterale minimo (`s0_5`) per gli eventi affiancati.
    pub compact: bool,
}

pub(super) fn card_fit(cols: usize, h: f32) -> CardFit {
    let narrow = cols > 1;
    CardFit {
        icon: !narrow && h >= CARD_TINY,
        // Mezza colonna (~60 px): una parola di due righe non entra e il taglio cadrebbe a metà glifo; una riga con ellissi no.
        title_lines: if h >= CARD_TWO && !narrow { 2 } else { 1 },
        time: h >= if narrow { CARD_TIME_NARROW } else { CARD_TIME },
        start_only: narrow,
        subtitle: !narrow && h >= CARD_SUB,
        compact: narrow,
    }
}

fn single_day(r: &CalRange) -> bool {
    r.start.date == r.end.date || (r.end.minute == 0 && r.end.date == r.start.date.add_days(1))
}

/// Sposta un intervallo di `days` giorni e `minutes` minuti (già agganciati). Un evento di un solo giorno resta
/// dentro il suo giorno: l'ora cambia al più fino a mezzanotte, la durata non cambia.
pub fn move_range(r: CalRange, days: i64, minutes: i64) -> CalRange {
    if days == 0 && minutes == 0 {
        return r;
    }
    let dur = r.minutes();
    if single_day(&r) && dur <= i64::from(DAY_MIN) {
        let start = (i64::from(r.start.minute) + minutes).clamp(0, i64::from(DAY_MIN) - dur) as i32;
        let date = r.start.date.add_days(days);
        return CalRange::new(CalMoment::new(date, start), CalMoment::new(date, start + dur as i32));
    }
    CalRange::new(r.start.shifted(days * i64::from(DAY_MIN) + minutes), r.end.shifted(days * i64::from(DAY_MIN) + minutes))
}

/// Porta la fine a `end_minute` (grezzo, sul giorno dell'inizio): aggancio, durata minima `snap`, non oltre mezzanotte.
pub fn resize_range(r: CalRange, end_minute: i32, snap: i32) -> CalRange {
    let end = snap_round(end_minute, snap).clamp(r.start.minute + snap, DAY_MIN.max(r.start.minute + snap));
    CalRange::new(r.start, CalMoment::new(r.start.date, end.min(DAY_MIN)))
}

/// Intervallo creato sul vuoto di un giorno: da `a` a `b` minuti grezzi. Un clic (distanza < `snap`) dà `default_len`.
pub fn create_range(date: CalDate, a: i32, b: i32, snap: i32, default_len: i32) -> CalRange {
    let (lo, hi) = (a.min(b), a.max(b));
    if hi - lo < snap {
        let len = default_len.max(snap);
        let start = snap_floor(lo, snap).clamp(0, (DAY_MIN - len).max(0));
        return CalRange::on_day(date, start, start + len);
    }
    let start = snap_floor(lo, snap).clamp(0, DAY_MIN - snap);
    let end = snap_ceil(hi, snap).clamp(start + snap, DAY_MIN);
    CalRange::on_day(date, start, end)
}

#[cfg(test)]
#[path = "geom_tests.rs"]
mod tests;
