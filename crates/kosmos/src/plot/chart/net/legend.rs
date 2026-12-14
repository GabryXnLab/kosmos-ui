//! Legenda di `NetGraph`: una riga per forma di nodo e per stile d'arco, con il glifo disegnato come nella vista.
//! I nomi li dà l'app (`NetLegend`); qui non c'è testo.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::model::{LegendItem, NetLegend, SHAPES};
use crate::{Kosmos, Palette, TypeRole, TypeStyled, mono_number};

const GLYPH: f32 = 14.;
const LINE_W: f32 = 24.;

/// Glifo di una forma di nodo (`index` come `NetNode::shape`).
fn shape_glyph(index: u8, p: Palette) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, _, w, _| {
            let (c, r) = (b.center(), GLYPH * 0.36);
            let pt = |x: f32, y: f32| point(c.x + px(x * r), c.y + px(y * r));
            match index % SHAPES {
                0 => w.paint_quad(quad(Bounds::new(pt(-1., -1.), size(px(2. * r), px(2. * r))), r, p.fg2, px(0.), p.fg2, BorderStyle::Solid)),
                1 => w.paint_quad(quad(Bounds::new(pt(-1., -1.), size(px(2. * r), px(2. * r))), r * 0.28, p.fg2, px(0.), p.fg2, BorderStyle::Solid)),
                2 => fill_poly(w, &[pt(0., -1.3), pt(1.3, 0.), pt(0., 1.3), pt(-1.3, 0.)], p.fg2),
                _ => fill_poly(w, &[pt(0., -1.2), pt(1.1, 0.9), pt(-1.1, 0.9)], p.fg2),
            }
        },
    )
    .w(px(GLYPH))
    .h(px(GLYPH))
}

fn fill_poly(w: &mut Window, pts: &[Point<Pixels>], color: Hsla) {
    let mut b = PathBuilder::fill();
    b.add_polygon(pts, true);
    if let Ok(path) = b.build() {
        w.paint_path(path, color);
    }
}

/// Campione di uno stile d'arco: stesso tratteggio e spessore della vista.
fn style_glyph(index: u8, p: Palette) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, _, w, _| {
            let y = b.center().y;
            let mut pb = PathBuilder::stroke(px(if index == 3 { 2.2 } else { 1.4 }));
            match index {
                1 => pb = pb.dash_array(&[px(5.), px(3.)]),
                2 => pb = pb.dash_array(&[px(1.5), px(3.)]),
                _ => {}
            }
            pb.move_to(point(b.left() + px(1.), y));
            pb.line_to(point(b.right() - px(1.), y));
            if let Ok(path) = pb.build() {
                w.paint_path(path, p.fg3);
            }
        },
    )
    .w(px(LINE_W))
    .h(px(GLYPH))
}

fn row(glyph: impl IntoElement, item: &LegendItem, p: &Palette, mono: &'static str, cx: &App) -> Div {
    div()
        .role(TypeRole::Small, cx) // componente: TypeStyled::role (stile del testo, non accessibilità)
        .flex()
        .items_center()
        .gap_2()
        .text_color(p.fg2)
        .child(glyph)
        .child(div().flex_1().child(item.label.clone()))
        .children(item.count.map(|n| div().text_color(p.fg3).child(mono_number(&n.to_string(), mono))))
}

/// `None` se l'app non ha dato voci.
pub fn legend(l: &NetLegend, cx: &App) -> Option<Div> {
    if l.shapes.is_empty() && l.styles.is_empty() {
        return None;
    }
    let k = *Kosmos::get(cx);
    let (p, mono) = (*k.palette(), k.theme.fonts.mono);
    let rows = l.shapes.iter().enumerate().map(|(i, it)| row(shape_glyph(i as u8, p), it, &p, mono, cx));
    let styles = l.styles.iter().enumerate().map(|(i, it)| row(style_glyph(i as u8, p), it, &p, mono, cx));
    Some(
        div()
            .absolute()
            .left_3()
            .bottom_3()
            .min_w(px(132.))
            .p_2()
            .flex()
            .flex_col()
            .gap_1()
            .rounded(k.theme.shape.r_md)
            .border_1()
            .border_color(p.line)
            .bg(p.float)
            .children(rows)
            .when(!l.shapes.is_empty() && !l.styles.is_empty(), |d| d.child(div().h(px(1.)).my_1().bg(p.line)))
            .children(styles),
    )
}
