use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::{Kosmos, tokens::qr_colors};

/// Codice QR già calcolato (`cells[riga][colonna]`, vero = modulo scuro; lo genera l'app con la libreria che preferisce)
/// su fondo chiaro con la zona di rispetto di 4 moduli. Moduli scuri sempre su bianco, anche nel tema scuro: altrimenti
/// il lettore non lo legge. Si disegna un riquadro per tratto di moduli contigui, non uno per modulo.
#[derive(IntoElement)]
pub struct QrCode {
    cells: Vec<Vec<bool>>,
    module: Option<Pixels>,
}

impl QrCode {
    pub fn new(cells: Vec<Vec<bool>>) -> Self {
        Self { cells, module: None }
    }

    /// Lato di un modulo (`s1` di partenza).
    pub fn module(mut self, side: Pixels) -> Self {
        self.module = Some(side);
        self
    }

    /// Per ogni riga i tratti di moduli scuri contigui `(inizio, lunghezza)`.
    pub fn runs(cells: &[Vec<bool>]) -> Vec<Vec<(usize, usize)>> {
        cells
            .iter()
            .map(|row| {
                let mut out = Vec::new();
                let mut start = None;
                for (x, &dark) in row.iter().enumerate() {
                    match (dark, start) {
                        (true, None) => start = Some(x),
                        (false, Some(s)) => {
                            out.push((s, x - s));
                            start = None;
                        }
                        _ => {}
                    }
                }
                if let Some(s) = start {
                    out.push((s, row.len() - s));
                }
                out
            })
            .collect()
    }
}

impl RenderOnce for QrCode {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let (ink, paper) = qr_colors();
        let r = Kosmos::get(cx).theme.shape.r_sm;
        let m = self.module.unwrap_or(Kosmos::get(cx).theme.space.s1);
        let rows = Self::runs(&self.cells).into_iter().map(|runs| {
            runs.into_iter().fold(div().relative().w_full().h(m), |row, (start, len)| {
                row.child(div().absolute().left(m * start as f32).top(Pixels::ZERO).w(m * len as f32).h(m).bg(ink))
            })
        });
        let side = m * self.cells.len() as f32;
        div().rounded(r).bg(paper).p(m * 4.).child(div().flex().flex_col().w(side).h(side).children(rows))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // `gpui_kit::*` esporta un attributo `test` che nasconde quello di std.
    use core::prelude::v1::test;

    #[test]
    fn runs_merge_contiguous_dark_modules() {
        let row = |s: &str| s.chars().map(|c| c == '#').collect::<Vec<_>>();
        let runs = QrCode::runs(&[row("##.#"), row("...."), row(".###")]);
        assert_eq!(runs, [vec![(0, 2), (3, 1)], vec![], vec![(1, 3)]]);
    }
}
