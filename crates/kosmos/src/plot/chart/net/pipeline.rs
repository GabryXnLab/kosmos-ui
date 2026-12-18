//! `PipelineFlow`: una catena di fasi (una «pipeline di regole») con il percorso di un pacchetto. Le fasi attraversate
//! si accendono d'accento e un punto le percorre in ordine, una fase per `Motion::slow`; dove il percorso si ferma c'è
//! una staffa (nel tono dato, o `fg3` se non valutabile). Con il movimento ridotto il punto sta già alla fine. I nomi
//! delle fasi li dà l'app. Geometria in `pipeline_geom`.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::pipeline_geom::{Cell, Slot, dot_at, slots, waypoints};
use crate::{Kosmos, Palette, Tone, TypeStyled};

/// Altezza dell'area, raggio del punto, spessori dei tratti, spessore della staffa (px).
const HEIGHT: f32 = 190.;
const DOT_R: f32 = 5.;
const SKELETON_W: f32 = 1.;
const WALKED_W: f32 = 2.5;
const BAR_W: f32 = 4.;

/// Una fase: nome e cella di griglia (`col` verso destra, `row` verso il basso).
#[derive(Clone, Debug)]
pub struct PipelineStage {
    pub label: SharedString,
    pub col: u8,
    pub row: u8,
}

impl PipelineStage {
    pub fn new(label: impl Into<SharedString>, col: u8, row: u8) -> Self {
        Self { label: label.into(), col, row }
    }
}

/// Come finisce il percorso.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PipelineEnd {
    /// Arriva in fondo.
    #[default]
    Completed,
    /// Si ferma sull'ultima fase, con la staffa nel tono (es. `Tone::Danger` per uno scarto).
    Stopped(Tone),
    /// Non valutabile: staffa `fg3` sull'ultima fase.
    Unknown,
}

/// Diagramma di una catena di fasi con il percorso di un pacchetto.
#[derive(IntoElement)]
pub struct PipelineFlow {
    id: ElementId,
    stages: Vec<PipelineStage>,
    links: Vec<(usize, usize)>,
    path: Vec<usize>,
    end: PipelineEnd,
    run: u64,
}

impl PipelineFlow {
    pub fn new(id: impl Into<ElementId>, stages: Vec<PipelineStage>) -> Self {
        Self { id: id.into(), stages, links: Vec::new(), path: Vec::new(), end: PipelineEnd::Completed, run: 0 }
    }

    /// Arco dello scheletro: ciò che la catena può fare, accanto a ciò che il pacchetto ha fatto.
    pub fn link(mut self, from: usize, to: usize) -> Self {
        self.links.push((from, to));
        self
    }

    /// Indici delle fasi attraversate, in ordine. Vuoto: solo lo scheletro, fermo.
    pub fn path(mut self, stages: impl IntoIterator<Item = usize>) -> Self {
        self.path = stages.into_iter().filter(|&i| i < self.stages.len()).collect();
        self
    }

    pub fn end(mut self, e: PipelineEnd) -> Self {
        self.end = e;
        self
    }

    /// Cambia a ogni nuova prova: il punto riparte.
    pub fn run(mut self, n: u64) -> Self {
        self.run = n;
        self
    }
}

fn frame_point(b: Bounds<Pixels>, (x, y): (f32, f32)) -> Point<Pixels> {
    point(b.origin.x + b.size.width * x, b.origin.y + b.size.height * y)
}

type Seg = ((f32, f32), (f32, f32));

fn stroke(b: Bounds<Pixels>, segs: &[Seg], width: f32, color: Hsla, w: &mut Window) {
    let mut pb = PathBuilder::stroke(px(width));
    for (from, to) in segs {
        pb.move_to(frame_point(b, *from));
        pb.line_to(frame_point(b, *to));
    }
    if let Ok(path) = pb.build() {
        w.paint_path(path, color);
    }
}

fn lines(b: Bounds<Pixels>, slots: &[Slot], links: &[(usize, usize)], walked: &[(usize, usize)], p: &Palette, w: &mut Window) {
    let seg = |&(a, z): &(usize, usize)| Some((slots.get(a)?.exit(), slots.get(z)?.entry()));
    let all: Vec<_> = links.iter().filter_map(seg).collect();
    let on: Vec<_> = walked.iter().filter_map(seg).collect();
    stroke(b, &all, SKELETON_W, p.line_strong, w);
    stroke(b, &on, WALKED_W, p.accent, w);
}

fn dot(b: Bounds<Pixels>, at: (f32, f32), color: Hsla, w: &mut Window) {
    let c = frame_point(b, at);
    let r = px(DOT_R);
    w.paint_quad(quad(Bounds::new(point(c.x - r, c.y - r), size(r * 2., r * 2.)), DOT_R, color, px(0.), color, BorderStyle::Solid));
}

fn canvas_dot(at: (f32, f32), color: Hsla) -> impl IntoElement {
    canvas(|_, _, _| (), move |b, _, w, _| dot(b, at, color, w)).size_full().absolute()
}

impl RenderOnce for PipelineFlow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, r_md) = (*k.palette(), k.theme.shape.r_md);
        let cells: Vec<Cell> = self.stages.iter().map(|s| Cell { col: s.col, row: s.row }).collect();
        let grid = slots(&cells);
        let way = waypoints(&grid, &self.path);
        let walked: Vec<(usize, usize)> = self.path.windows(2).map(|w| (w[0], w[1])).collect();
        let last = self.path.last().copied();
        let stop_color = match self.end {
            PipelineEnd::Stopped(t) => Some(t.color(&p)),
            PipelineEnd::Unknown => Some(p.fg3),
            PipelineEnd::Completed => None,
        };

        let mut area = div().relative().w_full().h(px(HEIGHT)).rounded(r_md).bg(p.surface).border_1().border_color(p.line).overflow_hidden();
        let (g, links) = (grid.clone(), self.links.clone());
        area = area.child(canvas(|_, _, _| (), move |b, _, w, _| lines(b, &g, &links, &walked, &p, w)).size_full().absolute());

        for (i, (s, slot)) in self.stages.iter().zip(&grid).enumerate() {
            let visited = self.path.contains(&i);
            area = area.child(
                div()
                    .type_style(k.theme.type_scale.small, None)
                    .absolute()
                    .left(relative(slot.x - slot.w / 2.))
                    .top(relative(slot.y - slot.h / 2.))
                    .w(relative(slot.w))
                    .h(relative(slot.h))
                    .rounded(r_md)
                    .border_1()
                    .border_color(if visited { p.accent } else { p.line_strong })
                    .bg(p.raised)
                    .flex()
                    .justify_center()
                    .pt_1()
                    .when(visited, |d| d.font_weight(FontWeight::SEMIBOLD))
                    .text_color(if visited { p.fg } else { p.fg3 })
                    .child(s.label.clone()),
            );
            if let (Some(color), true) = (stop_color, last == Some(i)) {
                let bar = div().absolute().left(relative(slot.x + slot.w / 2.)).ml_1().top(relative(slot.y - slot.h / 2.)).w(px(BAR_W)).h(relative(slot.h)).rounded(px(BAR_W / 2.)).bg(color);
                area = area.child(bar);
            }
        }

        let n = self.path.len();
        if n == 0 {
            return area;
        }
        if n == 1 || cx.reduce_motion() {
            return area.child(canvas_dot(way.last().copied().unwrap_or_default(), p.accent));
        }
        let total = k.theme.motion.slow.mul_f32((n - 1) as f32);
        area.child(div().absolute().size_full().with_animation((self.id, SharedString::from(self.run.to_string())), Animation::new(total), move |el, delta| {
            el.child(canvas_dot(dot_at(&way, delta * (n - 1) as f32), p.accent))
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::{PipelineEnd, PipelineFlow, PipelineStage};
    use crate::Tone;

    fn flow() -> PipelineFlow {
        PipelineFlow::new("p", vec![PipelineStage::new("a", 0, 0), PipelineStage::new("b", 1, 0)])
    }

    #[test]
    fn the_path_drops_unknown_stages_and_the_defaults_are_a_completed_still_chain() {
        let f = flow();
        assert!(f.path.is_empty() && f.links.is_empty() && f.end == PipelineEnd::Completed && f.run == 0);
        let f = flow().link(0, 1).path([0, 7, 1]).end(PipelineEnd::Stopped(Tone::Err)).run(3);
        assert_eq!((f.path.clone(), f.links.clone(), f.run), (vec![0, 1], vec![(0, 1)], 3));
        assert_eq!(f.end, PipelineEnd::Stopped(Tone::Err));
    }
}
