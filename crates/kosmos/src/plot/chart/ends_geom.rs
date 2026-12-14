//! Calcolo puro delle etichette di fine serie di `AreaChart`/`LineChart`: posizione verticale senza sovrapposizioni.

/// Centri verticali delle etichette, alti `height`, distanziati di almeno `height` e dentro `[lo, hi]`, il più vicino
/// possibile ai centri voluti `want` (l'ordine dell'uscita è quello dell'ingresso). Le etichette si ordinano per
/// posizione, si spingono verso il basso quando si toccano e, se l'ultima esce da `hi`, si risale dal fondo.
pub fn spread(want: &[f32], height: f32, lo: f32, hi: f32) -> Vec<f32> {
    let mut order: Vec<usize> = (0..want.len()).collect();
    order.sort_by(|&a, &b| want[a].total_cmp(&want[b]));
    let mut out = vec![0.; want.len()];
    let mut prev = f32::NEG_INFINITY;
    for &i in &order {
        prev = want[i].max(lo).max(prev + height);
        out[i] = prev;
    }
    let mut next = f32::INFINITY;
    for &i in order.iter().rev() {
        next = out[i].min(hi).min(next - height);
        out[i] = next;
    }
    out
}

/// Margine destro che fa posto a un'etichetta larga `label_w`: scarto dal grafico, etichetta, respiro a destra.
pub fn margin_for(label_w: f32, min: f32) -> f32 {
    (label_w + END_GAP + END_PAD).max(min)
}

/// Spazio fra l'ultimo punto e l'etichetta.
pub const END_GAP: f32 = 10.;
const END_PAD: f32 = 4.;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn far_apart_labels_stay_put() {
        assert_eq!(spread(&[20., 60., 100.], 14., 0., 200.), vec![20., 60., 100.]);
    }

    #[test]
    fn close_labels_are_pushed_apart_in_input_order() {
        let out = spread(&[50., 52., 49.], 14., 0., 200.);
        // ordine verticale 49, 50, 52 → 49, 63, 77; poi nessuno esce da hi
        assert_eq!(out, vec![63., 77., 49.]);
        let mut s = out.clone();
        s.sort_by(f32::total_cmp);
        assert!(s.windows(2).all(|w| w[1] - w[0] >= 14. - 1e-4));
    }

    #[test]
    fn the_stack_climbs_back_when_it_hits_the_bottom() {
        let out = spread(&[190., 195., 198.], 14., 0., 200.);
        assert_eq!(out, vec![172., 186., 200.]);
    }

    #[test]
    fn margin_has_a_floor() {
        assert_eq!(margin_for(10., 18.), 24.);
        assert_eq!(margin_for(0., 18.), 18.);
    }
}
