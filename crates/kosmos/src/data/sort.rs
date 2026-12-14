use std::cmp::Ordering;

use super::{Cell, TableSource};

/// Chiave di confronto estratta una volta per riga: il confronto non tocca più la sorgente.
enum Key {
    Num(f64),
    Text(String),
    Unknown,
}

fn key(cell: Cell) -> Key {
    match cell {
        Cell::Number { value: Some(v), .. } if !v.is_nan() => Key::Num(v),
        Cell::Number { .. } | Cell::Empty => Key::Unknown,
        Cell::Text(s) | Cell::Status(_, s) => Key::Text(s.to_lowercase()),
    }
}

fn cmp_known(a: &Key, b: &Key) -> Ordering {
    match (a, b) {
        (Key::Num(x), Key::Num(y)) => x.total_cmp(y),
        (Key::Text(x), Key::Text(y)) => x.cmp(y),
        (Key::Num(_), _) => Ordering::Less,
        _ => Ordering::Greater,
    }
}

/// Permutazione delle righe per la colonna `col`: `result[posizione] = riga originale`. Gli ignoti (numeri
/// `None`/NaN, celle vuote) stanno sempre in fondo, in entrambi i versi; l'ordinamento è stabile e i testi
/// si confrontano senza distinguere le maiuscole.
pub fn sort_order(source: &dyn TableSource, col: usize, ascending: bool) -> Vec<usize> {
    let keys: Vec<Key> = (0..source.rows()).map(|r| key(source.cell(r, col))).collect();
    let mut order: Vec<usize> = (0..keys.len()).collect();
    order.sort_by(|&a, &b| match (&keys[a], &keys[b]) {
        (Key::Unknown, Key::Unknown) => Ordering::Equal,
        (Key::Unknown, _) => Ordering::Greater,
        (_, Key::Unknown) => Ordering::Less,
        (x, y) => {
            let o = cmp_known(x, y);
            if ascending { o } else { o.reverse() }
        }
    });
    order
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;

    struct Rows(Vec<Cell>);

    impl TableSource for Rows {
        fn rows(&self) -> usize {
            self.0.len()
        }
        fn cell(&self, row: usize, _: usize) -> Cell {
            self.0[row].clone()
        }
    }

    fn nums(v: &[Option<f64>]) -> Rows {
        Rows(v.iter().map(|&value| Cell::Number { value, unit: None }).collect())
    }

    #[test]
    fn numbers_ascending_with_unknown_last() {
        let r = nums(&[Some(3.), None, Some(1.), Some(2.)]);
        assert_eq!(sort_order(&r, 0, true), vec![2, 3, 0, 1]);
    }

    #[test]
    fn numbers_descending_keep_unknown_last() {
        let r = nums(&[Some(3.), None, Some(1.), Some(2.)]);
        assert_eq!(sort_order(&r, 0, false), vec![0, 3, 2, 1]);
    }

    #[test]
    fn nan_counts_as_unknown() {
        let r = nums(&[Some(f64::NAN), Some(1.), Some(0.)]);
        assert_eq!(sort_order(&r, 0, true), vec![2, 1, 0]);
    }

    #[test]
    fn stable_on_ties_in_both_directions() {
        let r = nums(&[Some(1.), Some(1.), Some(0.), Some(1.)]);
        assert_eq!(sort_order(&r, 0, true), vec![2, 0, 1, 3]);
        assert_eq!(sort_order(&r, 0, false), vec![0, 1, 3, 2]);
    }

    #[test]
    fn text_is_case_insensitive() {
        let r = Rows(vec![Cell::text("beta"), Cell::text("Alfa"), Cell::text("ALFA2"), Cell::Empty]);
        assert_eq!(sort_order(&r, 0, true), vec![1, 2, 0, 3]);
    }

    #[test]
    fn is_a_permutation() {
        let r = nums(&[Some(5.), None, Some(-1.), Some(5.), None]);
        let mut o = sort_order(&r, 0, false);
        o.sort_unstable();
        assert_eq!(o, vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn empty_source() {
        assert!(sort_order(&nums(&[]), 0, true).is_empty());
    }

    #[test]
    fn sorts_100k_numeric_rows() {
        let n = 100_000usize;
        let vals: Vec<Option<f64>> = (0..n)
            .map(|i| if i % 97 == 0 { None } else { Some(((i * 7919) % 100_003) as f64 - 50_000.) })
            .collect();
        let r = nums(&vals);
        for asc in [true, false] {
            let t = Instant::now();
            let o = sort_order(&r, 0, asc);
            eprintln!("ordinamento 1e5 righe (asc={asc}): {:?}", t.elapsed());
            let known = vals.iter().flatten().count();
            assert_eq!(o.len(), n);
            assert!(o[known..].iter().all(|&i| vals[i].is_none()));
            assert!(o[..known].windows(2).all(|w| {
                let (a, b) = (vals[w[0]].unwrap(), vals[w[1]].unwrap());
                if asc { a <= b } else { a >= b }
            }));
        }
    }
}
