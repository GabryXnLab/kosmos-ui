//! Scorrimento orizzontale del campo: calcolo puro dell'offset che tiene visibile il cursore.

/// Distanza minima del cursore dai bordi visibili.
pub(super) const EDGE: f32 = 12.;

/// Nuovo offset (px scorsi a sinistra) dato quello precedente, la x del cursore e le larghezze del contenuto e dell'area
/// visibile. Se il contenuto sta nell'area, 0; altrimenti il cursore resta dentro `[offset + EDGE, offset + view - EDGE]`
/// e l'offset non esce da `[0, contenuto - area]`.
pub(super) fn scroll_to_caret(prev: f32, caret_x: f32, content_w: f32, view_w: f32) -> f32 {
    if content_w <= view_w {
        return 0.;
    }
    let edge = EDGE.min(view_w / 2.);
    let mut off = prev;
    if caret_x < off + edge {
        off = caret_x - edge;
    } else if caret_x > off + view_w - edge {
        off = caret_x - view_w + edge;
    }
    off.clamp(0., content_w - view_w)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fits_means_no_scroll() {
        assert_eq!(scroll_to_caret(30., 50., 100., 120.), 0.);
    }

    #[test]
    fn caret_beyond_the_right_edge_scrolls_just_enough() {
        let off = scroll_to_caret(0., 190., 300., 100.);
        assert_eq!(off, 190. - 100. + EDGE);
        // un cursore già visibile non muove nulla
        assert_eq!(scroll_to_caret(off, 150., 300., 100.), off);
    }

    #[test]
    fn caret_back_to_the_left_scrolls_back() {
        let off = scroll_to_caret(100., 60., 300., 100.);
        assert_eq!(off, 60. - EDGE);
        assert_eq!(scroll_to_caret(off, 0., 300., 100.), 0.);
    }

    #[test]
    fn offset_never_leaves_the_content() {
        assert_eq!(scroll_to_caret(0., 300., 300., 100.), 200.);
        // un offset precedente fuori misura segue il cursore e rientra nei limiti
        assert_eq!(scroll_to_caret(500., 150., 300., 100.), 150. - EDGE);
    }
}
