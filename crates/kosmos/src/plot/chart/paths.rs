//! Path GPUI di una serie (linea, area sotto la linea), costruiti una volta quando cambiano dati o dimensioni.

use gpui_kit::*;

use super::super::render::drawable;
use super::geom::monotone_controls;

/// Una serie pronta da disegnare: i path stanno in coordinate finestra, il fotogramma li clona e basta.
pub struct Built {
    pub index: usize,
    pub lines: Vec<Path>,
    pub fills: Vec<Path>,
    /// Ultimo punto della serie, dove si disegna il pallino finale.
    pub end: Option<Point<Pixels>>,
}

/// Una sola curva ogni 3 px di larghezza è liscia; di più (dati decimati) è già una polilinea fitta.
fn is_smooth(run: &[(f32, f32)], width: f32) -> bool {
    run.len() as f32 * 3. <= width
}

fn trace(pb: &mut PathBuilder, abs: &[Point<Pixels>], local: &[(f32, f32)], origin: Point<Pixels>, smooth: bool) {
    if smooth {
        let at = |p: (f32, f32)| point(origin.x + px(p.0), origin.y + px(p.1));
        for (i, [c1, c2]) in monotone_controls(local).into_iter().enumerate() {
            // Fra x quasi uguali la pendenza può superare `f32`: un controllo non finito manda in panico lyon.
            let (c1, c2) = (at(c1), at(c2));
            if drawable(c1) && drawable(c2) {
                pb.cubic_bezier_to(abs[i + 1], c1, c2);
            } else {
                pb.line_to(abs[i + 1]);
            }
        }
    } else {
        for q in &abs[1..] {
            pb.line_to(*q);
        }
    }
}

fn absolute(run: &[(f32, f32)], origin: Point<Pixels>) -> Vec<Point<Pixels>> {
    run.iter().map(|&(x, y)| point(origin.x + px(x), origin.y + px(y))).collect()
}

/// Tracciato della linea di un tratto (`run` in pixel locali all'area, `origin` = angolo dell'area nella finestra).
pub fn line_path(run: &[(f32, f32)], origin: Point<Pixels>, width: f32, stroke: f32) -> Option<Path> {
    if run.len() < 2 {
        return None;
    }
    let abs = absolute(run, origin);
    let mut pb = PathBuilder::stroke(px(stroke));
    pb.move_to(abs[0]);
    trace(&mut pb, &abs, run, origin, is_smooth(run, width));
    pb.build().ok()
}

/// Area fra la linea e `baseline` (y locale), chiusa con due lati verticali.
pub fn fill_path(run: &[(f32, f32)], origin: Point<Pixels>, width: f32, baseline: f32) -> Option<Path> {
    if run.len() < 2 {
        return None;
    }
    let abs = absolute(run, origin);
    let base_y = origin.y + px(baseline);
    let mut pb = PathBuilder::fill();
    pb.move_to(point(abs[0].x, base_y));
    pb.line_to(abs[0]);
    trace(&mut pb, &abs, run, origin, is_smooth(run, width));
    pb.line_to(point(abs[abs.len() - 1].x, base_y));
    pb.close();
    pb.build().ok()
}

/// Banda fra il bordo superiore `hi` e quello inferiore `lo` (stessa x per indice), chiusa: i due bordi seguono la stessa
/// curva liscia o spezzata della linea centrale.
pub fn band_path(hi: &[(f32, f32)], lo: &[(f32, f32)], origin: Point<Pixels>, width: f32) -> Option<Path> {
    if hi.len() < 2 || lo.len() < 2 {
        return None;
    }
    let top = absolute(hi, origin);
    let back: Vec<(f32, f32)> = lo.iter().rev().copied().collect();
    let bottom = absolute(&back, origin);
    let mut pb = PathBuilder::fill();
    pb.move_to(top[0]);
    trace(&mut pb, &top, hi, origin, is_smooth(hi, width));
    pb.line_to(bottom[0]);
    trace(&mut pb, &bottom, &back, origin, is_smooth(&back, width));
    pb.close();
    pb.build().ok()
}
