//! Dal misurato (dimensioni e scostamenti relativi) alle coordinate assolute di ogni riga.

use super::layout::{ItemBox, Rect, RowBox};
use super::measure::{ItemKind, RowM};

/// `x`: bordo sinistro della riga; `base`: ordinata della linea di base (y verso il basso).
pub(super) fn place(rm: &RowM, x: f32, base: f32, path: &mut Vec<(usize, usize)>, out: &mut Vec<RowBox>) {
    let at = out.len();
    out.push(RowBox {
        path: path.clone(),
        rect: Rect { x, y: base - rm.asc, w: rm.w, h: rm.asc + rm.desc },
        baseline: base,
        size: rm.size,
        carets: vec![],
        items: vec![],
    });
    let mut cx = x;
    let mut carets = vec![if rm.items.is_empty() { x + rm.w / 2. } else { x }];
    let mut items = Vec::with_capacity(rm.items.len());
    for (i, it) in rm.items.iter().enumerate() {
        let rect = Rect { x: cx + it.lead, y: base - it.asc, w: it.w - it.lead, h: it.asc + it.desc };
        items.push(ItemBox { rect, glyph: it.glyph });
        if let ItemKind::Shape(slots) = &it.kind {
            for s in slots {
                path.push((i, s.idx));
                place(&s.row, cx + s.dx, base - s.up, path, out);
                path.pop();
            }
        }
        cx += it.w;
        carets.push(cx);
    }
    out[at].carets = carets;
    out[at].items = items;
}
