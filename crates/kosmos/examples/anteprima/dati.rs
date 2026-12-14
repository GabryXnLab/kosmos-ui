//! Dati finti condivisi dalle schermate (le stesse materie dell'anteprima) e la lista delle materie nella rail.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

pub struct Subject {
    pub name: &'static str,
    pub progress: f32,
    pub exam: &'static str,
    pub icon: IconName,
}

/// Ordine = indice del colore in `Palette::series` (il colore di una materia è `palette.series(i)`).
pub const SUBJECTS: [Subject; 4] = [
    Subject { name: "Analisi 1", progress: 0.68, exam: "Esame 14 gen", icon: IconName::Infinity },
    Subject { name: "Fisica 1", progress: 0.54, exam: "Esame 18 dic", icon: IconName::Atom },
    Subject { name: "Geometria e algebra", progress: 0.71, exam: "Esame 2 feb", icon: IconName::LayoutGrid },
    Subject { name: "Chimica generale", progress: 0.32, exam: "Da pianificare", icon: IconName::FlaskConical },
];

pub fn rail_subjects(cx: &App) -> impl IntoElement {
    let k = *Kosmos::get(cx);
    let (p, s) = (*k.palette(), k.theme.shape);
    div().flex().flex_col().gap_0p5().children(SUBJECTS.iter().enumerate().map(|(i, sub)| {
        div()
            .id(("rail-subject", i))
            .flex()
            .items_center()
            .gap_2()
            .h(s.control_h)
            .px_2()
            .rounded(s.control_radius())
            .text_color(p.fg2)
            .cursor_pointer()
            .hover(move |st| st.bg(p.hover))
            .child(div().size_2().rounded_full().bg(p.series(i)))
            .child(div().flex_1().truncate().child(sub.name))
            .child(div().font_family(k.theme.fonts.mono).text_color(p.fg3).child(format!("{:.0}%", sub.progress * 100.)))
    }))
}
