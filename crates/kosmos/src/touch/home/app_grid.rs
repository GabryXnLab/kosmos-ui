use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::AppIcon;
use crate::components::interact::FocusGroup;
use crate::tokens::AppMetrics;
use crate::touch::{MIN_TARGET, PageView};
use crate::{Kosmos, WidthClass};

type OnPage = Box<dyn Fn(usize, &mut Window, &mut App)>;

/// Griglia di [`AppIcon`] a celle uguali divisa in pagine: colonne, spazi e margini dalla classe di larghezza della
/// finestra ([`AppMetrics`]), tante righe quante ne stanno nel contenitore, che deve avere un'altezza. Le pagine si
/// sfogliano come in [`PageView`], che costruisce solo quelle in vista; dentro una pagina le icone sono una sola fermata
/// di Tab, percorsa con le frecce in ordine di lettura.
///
/// Una pagina sola sta al centro in verticale; con più pagine tutte hanno le stesse righe, così le icone non cambiano
/// altezza da una all'altra. La pagina corrente è dell'app (`page`, `on_page`).
#[derive(IntoElement)]
pub struct AppGrid {
    id: ElementId,
    apps: Rc<[AppIcon]>,
    page: usize,
    on_page: Option<OnPage>,
}

impl AppGrid {
    pub fn new(id: impl Into<ElementId>, apps: impl IntoIterator<Item = AppIcon>) -> Self {
        Self { id: id.into(), apps: apps.into_iter().collect(), page: 0, on_page: None }
    }

    pub fn page(mut self, i: usize) -> Self {
        self.page = i;
        self
    }

    /// Chiamata con la pagina scelta, mai con la corrente.
    pub fn on_page(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_page = Some(Box::new(f));
        self
    }
}

/// Righe per pagina e numero di pagine di `len` icone in `area`. Con più pagine i segni di [`PageView`] tolgono altezza,
/// una riga di segni alla volta se vanno a capo.
fn arrange_with(len: usize, area: Size<Pixels>, m: &AppMetrics, cell_height: Pixels) -> (usize, usize) {
    let (cell, gap) = (f32::from(cell_height), f32::from(m.row_gap));
    let free = f32::from(area.height - m.pad_y * 2.);
    let fit = |h: f32| (((h + gap) / (cell + gap)).floor() as usize).max(1);
    let rows = fit(free);
    if len <= rows * m.columns {
        return (rows, 1);
    }
    let per_line = ((f32::from(area.width) / f32::from(MIN_TARGET)).floor() as usize).max(1);
    let mut lines = 1;
    loop {
        let rows = fit(free - lines as f32 * f32::from(MIN_TARGET));
        let pages = len.div_ceil(rows * m.columns);
        let needed = pages.div_ceil(per_line);
        if needed <= lines {
            return (rows, pages);
        }
        lines = needed;
    }
}

#[cfg(test)]
fn arrange(len: usize, area: Size<Pixels>, m: &AppMetrics) -> (usize, usize) {
    arrange_with(len, area, m, m.cell_height())
}

impl RenderOnce for AppGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let m = AppMetrics::of(WidthClass::of_window(window)).scaled(Kosmos::get(cx).text_scale);
        let cell_h = if self.apps.iter().any(AppIcon::uses_two_lines) { m.cell_height() + m.label.line_height } else { m.cell_height() };
        // La misura del contenitore arriva dal disegno: prima non si sa quante righe stanno, e non si mostra nulla.
        let measured = window.use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "size".into()), cx, |_, _| Size::<Pixels>::default());
        let area = *measured.read(cx);
        let measure = canvas(
            move |bounds, _, cx| {
                if *measured.read(cx) != bounds.size {
                    cx.defer(move |cx| {
                        measured.update(cx, |s, cx| {
                            *s = bounds.size;
                            cx.notify();
                        })
                    });
                }
            },
            |_, _, _, _| {},
        );
        let root = div().relative().size_full().child(measure.absolute().top_0().left_0().size_full());
        if area.height <= Pixels::ZERO {
            return root;
        }

        let (rows, pages) = arrange_with(self.apps.len(), area, &m, cell_h);
        let shown = if pages > 1 { rows } else { self.apps.len().div_ceil(m.columns) };
        let (id, apps) = (self.id.clone(), self.apps);
        let view = PageView::new(ElementId::NamedChild(self.id.into(), "pages".into()), pages, self.page, move |page, _, _| {
            let first = page * rows * m.columns;
            FocusGroup::new(ElementId::NamedChild(id.clone().into(), format!("page-{page}").into()))
                .wrapping()
                .size_full()
                .flex()
                .flex_col()
                .justify_center()
                .gap(m.row_gap)
                .px(m.pad_x)
                .py(m.pad_y)
                .children((0..shown).map(|row| {
                    // Anche i posti vuoti: le celle restano uguali.
                    div().flex().flex_none().w_full().h(cell_h).gap(m.col_gap).children((0..m.columns).map(|column| {
                        div().flex_1().min_w_0().flex().flex_col().children(apps.get(first + row * m.columns + column).cloned())
                    }))
                }))
        });
        root.child(match self.on_page {
            Some(f) => view.on_change(f),
            None => view,
        })
    }
}

#[cfg(test)]
#[path = "app_grid_tests.rs"]
mod tests;
