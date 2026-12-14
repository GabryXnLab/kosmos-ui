//! Espansione animata dell'albero (P-12) senza altezze variabili nell'elenco virtualizzato: le righe che entrano (o
//! escono) restano nella loro linea e si scoprono dall'alto, quelle sotto scorrono di `(1 − r)·n` righe. Le righe che
//! escono non ci sono più in `rows`: se ne tiene una copia (`ghosts`) finché la corsa finisce. Puro, senza GPUI.

use std::time::Instant;

use super::Row;

/// Righe che entrano (`open`) o escono sotto la linea `line`.
#[derive(Clone, Debug)]
pub(crate) struct Unfold {
    /// Prima linea delle righe che entrano o escono.
    pub line: u32,
    pub n: u32,
    pub open: bool,
    /// Righe che escono (vuoto in apertura).
    pub ghosts: Vec<Row>,
    pub since: Instant,
}

/// Cosa si disegna in una linea dell'elenco durante la corsa.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Slot {
    /// La linea `l` dello stato attuale.
    Line(usize),
    /// La riga che esce `i` di `ghosts`.
    Ghost(usize),
}

/// Linea disegnata `l`: sorgente, spostamento verticale in righe e parte visibile (0-1, dall'alto) della riga.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Placed {
    pub slot: Slot,
    pub dy_rows: f32,
    pub shown: f32,
}

impl Unfold {
    /// Linee disegnate con `lines` linee nello stato attuale: in chiusura restano anche quelle che escono.
    pub fn len(&self, lines: usize) -> usize {
        lines + if self.open { 0 } else { self.n as usize }
    }

    /// Dove sta la linea disegnata `l` quando l'apertura vale `t` (0 = chiuso, 1 = aperto, curva già applicata).
    pub fn place(&self, l: usize, t: f32) -> Placed {
        let (a, n) = (self.line as usize, self.n as usize);
        let r = t.clamp(0., 1.);
        if l < a {
            return Placed { slot: Slot::Line(l), dy_rows: 0., shown: 1. };
        }
        if l < a + n {
            let j = l - a;
            let slot = if self.open { Slot::Line(l) } else { Slot::Ghost(j) };
            return Placed { slot, dy_rows: 0., shown: (r * n as f32 - j as f32).clamp(0., 1.) };
        }
        let src = if self.open { l } else { l - n };
        Placed { slot: Slot::Line(src), dy_rows: -(1. - r) * n as f32, shown: 1. }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fold(open: bool) -> Unfold {
        Unfold { line: 2, n: 3, open, ghosts: Vec::new(), since: Instant::now() }
    }

    #[test]
    fn opening_reveals_from_the_top_and_pushes_the_rest_down() {
        let f = fold(true);
        assert_eq!(f.len(10), 10);
        // A metà corsa: una riga e mezza scoperta, le righe sotto ancora su di una e mezza.
        assert_eq!(f.place(1, 0.5), Placed { slot: Slot::Line(1), dy_rows: 0., shown: 1. });
        assert_eq!(f.place(2, 0.5).shown, 1.);
        assert_eq!(f.place(3, 0.5).shown, 0.5);
        assert_eq!(f.place(4, 0.5).shown, 0.);
        assert_eq!(f.place(5, 0.5), Placed { slot: Slot::Line(5), dy_rows: -1.5, shown: 1. });
        // Fine corsa: tutto al suo posto.
        assert_eq!(f.place(5, 1.), Placed { slot: Slot::Line(5), dy_rows: 0., shown: 1. });
        assert_eq!(f.place(4, 1.).shown, 1.);
    }

    #[test]
    fn closing_keeps_the_leaving_rows_until_the_end() {
        let f = fold(false);
        assert_eq!(f.len(7), 10);
        // Inizio chiusura (t = 1): uguale all'albero aperto.
        assert_eq!(f.place(3, 1.), Placed { slot: Slot::Ghost(1), dy_rows: 0., shown: 1. });
        assert_eq!(f.place(5, 1.), Placed { slot: Slot::Line(2), dy_rows: 0., shown: 1. });
        // Fine chiusura (t = 0): righe uscite invisibili, le successive alla loro linea finale.
        assert_eq!(f.place(2, 0.).shown, 0.);
        assert_eq!(f.place(5, 0.), Placed { slot: Slot::Line(2), dy_rows: -3., shown: 1. });
    }
}
