//! Geometria pura di `PipelineFlow`: caselle su una griglia, spezzata che il punto percorre, punto a progresso dato.
//! Tutte le coordinate sono frazioni dell'area (0..1), così la larghezza è quella del contenitore.

/// Una fase: cella di griglia (`col` verso destra, `row` verso il basso).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    pub col: u8,
    pub row: u8,
}

/// Centro e dimensioni (frazioni) di una casella.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slot {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// Quota della cella occupata dalla casella: il resto è il passo fra una casella e l'altra.
const FILL: f32 = 0.7;
/// Altezza massima di una casella (frazione dell'area): con una sola riga non diventa una fascia.
const MAX_H: f32 = 0.34;

/// Caselle di una griglia di `cols` × `rows` celle: ognuna centrata nella sua cella.
pub fn slots(cells: &[Cell]) -> Vec<Slot> {
    let cols = cells.iter().map(|c| c.col).max().map_or(1, |m| m as usize + 1) as f32;
    let rows = cells.iter().map(|c| c.row).max().map_or(1, |m| m as usize + 1) as f32;
    cells
        .iter()
        .map(|c| Slot { x: (c.col as f32 + 0.5) / cols, y: (c.row as f32 + 0.5) / rows, w: FILL / cols, h: (FILL / rows).min(MAX_H) })
        .collect()
}

impl Slot {
    /// Punto d'appoggio del punto dentro la casella: sotto l'etichetta, che sta in alto.
    pub fn center(&self) -> (f32, f32) {
        (self.x, self.y + self.h * 0.22)
    }

    /// Dove un arco esce (bordo destro) e dove entra (bordo sinistro), all'altezza del punto d'appoggio.
    pub fn exit(&self) -> (f32, f32) {
        (self.x + self.w / 2., self.center().1)
    }

    pub fn entry(&self) -> (f32, f32) {
        (self.x - self.w / 2., self.center().1)
    }
}

/// La spezzata del percorso: parte dal centro della prima fase e per ogni fase dopo esce dalla precedente, entra nella
/// successiva e arriva al suo centro (3 segmenti per fase). Un indice fuori dalle fasi si salta.
pub fn waypoints(slots: &[Slot], path: &[usize]) -> Vec<(f32, f32)> {
    let ok: Vec<&Slot> = path.iter().filter_map(|&i| slots.get(i)).collect();
    let Some(first) = ok.first() else { return Vec::new() };
    let mut out = vec![first.center()];
    for w in ok.windows(2) {
        out.extend([w[0].exit(), w[1].entry(), w[1].center()]);
    }
    out
}

/// Il punto alla tappa frazionaria `at` (0 = prima fase, `n - 1` = ultima) sulla spezzata di `waypoints`.
pub fn dot_at(stops: &[(f32, f32)], at: f32) -> (f32, f32) {
    let Some(last) = stops.len().checked_sub(1) else { return (0., 0.) };
    let at = (at * 3.).max(0.);
    let i = (at.floor() as usize).min(last);
    let (a, b) = (stops[i], stops[(i + 1).min(last)]);
    let t = (at - i as f32).clamp(0., 1.);
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid() -> Vec<Cell> {
        vec![Cell { col: 0, row: 1 }, Cell { col: 1, row: 1 }, Cell { col: 2, row: 0 }, Cell { col: 2, row: 1 }, Cell { col: 3, row: 1 }]
    }

    #[test]
    fn slots_stay_inside_the_area_and_never_overlap() {
        let s = slots(&grid());
        for a in &s {
            assert!(a.x - a.w / 2. >= 0. && a.x + a.w / 2. <= 1. && a.y - a.h / 2. >= 0. && a.y + a.h / 2. <= 1.);
        }
        for (i, a) in s.iter().enumerate() {
            for b in &s[i + 1..] {
                let apart = (a.x - b.x).abs() >= (a.w + b.w) / 2. || (a.y - b.y).abs() >= (a.h + b.h) / 2.;
                assert!(apart, "{a:?} {b:?}");
            }
        }
        assert_eq!(slots(&[Cell { col: 0, row: 0 }])[0].h, MAX_H, "una sola riga: altezza limitata");
        assert!(slots(&[]).is_empty());
    }

    #[test]
    fn the_polyline_leaves_one_slot_enters_the_next_and_ends_at_the_last_center() {
        let s = slots(&grid());
        let w = waypoints(&s, &[0, 1, 3]);
        assert_eq!(w.len(), 7, "il centro del primo e tre punti per ogni fase dopo");
        assert_eq!(w[0], s[0].center());
        assert_eq!(w[6], s[3].center());
        assert!(w[1].0 > w[0].0 && w[2].0 > w[1].0);
        assert!(waypoints(&s, &[]).is_empty());
        assert_eq!(waypoints(&s, &[9, 1]).len(), 1, "un indice fuori dalle fasi si salta");
    }

    #[test]
    fn the_dot_sits_on_the_stops_and_between_them() {
        let s = slots(&grid());
        let w = waypoints(&s, &[0, 1]);
        assert_eq!(dot_at(&w, 0.), w[0]);
        assert_eq!(dot_at(&w, 1.), w[3]);
        assert_eq!(dot_at(&w, 9.), w[3], "oltre l'ultima fase resta lì");
        let mid = dot_at(&w, 1. / 6.);
        assert!((mid.0 - (w[0].0 + w[1].0) / 2.).abs() < 1e-6);
        assert_eq!(dot_at(&[], 1.), (0., 0.));
    }
}
