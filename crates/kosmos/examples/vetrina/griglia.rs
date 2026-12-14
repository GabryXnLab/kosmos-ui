//! Pagina «Griglia»: `CellGrid`, celle con testo mostrato e testo in modifica, errori, righe derivate e completamento.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::Text;
use kosmos::*;

pub struct GrigliaPage {
    grid: Entity<CellGrid>,
    data: Vec<(SharedString, SharedString)>,
    last: SharedString,
}

/// Valore mostrato di un testo: numero com'è, `=a/0` errore, altra formula un risultato finto.
fn show(text: &str) -> GridCell {
    if text.contains("/0") {
        GridCell::new("#DIV/0").edit(text.to_owned()).error("Divisione per zero: controlla il denominatore")
    } else if text.starts_with('=') {
        GridCell::new("42,0").edit(text.to_owned())
    } else {
        GridCell::new(text.to_owned())
    }
}

fn rows(data: &[(SharedString, SharedString)]) -> Vec<GridRow> {
    data.iter().enumerate().map(|(i, (name, text))| {
        let row = GridRow::new([GridCell::new(name.clone()), show(text), GridCell::new("")]);
        if i == 1 { row.derived(["", "x₁ = 2", "radice derivata"]).derived(["", "x₂ = −3", "radice derivata"]) } else { row }
    }).collect()
}

impl GrigliaPage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let data: Vec<(SharedString, SharedString)> = vec![("massa".into(), "12".into()), ("equazione".into(), "=risolvi(x^2+x-6)".into()), ("rapporto".into(), "=a/0".into())];
        let grid = cx.new(|cx| CellGrid::new(window, cx));
        let page = cx.entity();
        grid.update(cx, |g, cx| {
            g.set_columns([GridColumn::new("Grandezza").width(40.), GridColumn::new("Valore").numeric(), GridColumn::new("Nota")], cx);
            g.set_rows(rows(&data), cx);
            g.set_completions(["risolvi", "radice", "seno", "somma", "sqrt"], cx);
            g.on_commit(move |r, c, text, _, cx| {
                page.update(cx, |t, cx| {
                    if c < 2 {
                        let slot = &mut t.data[r];
                        if c == 0 { slot.0 = text.clone() } else { slot.1 = text.clone() }
                    }
                    t.last = format!("on_commit({r}, {c}, «{text}»)").into();
                    let data = t.data.clone();
                    t.grid.update(cx, |g, cx| g.set_rows(rows(&data), cx));
                    cx.notify();
                });
            });
        });
        Self { grid, data, last: "—".into() }
    }
}

impl Render for GrigliaPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let _ = &self.data;
        Page::new("Griglia").headless().child(
            div().flex().flex_col().gap_3()
                .child(Text::caption("Frecce e Tab muovono, Invio o F2 o doppio clic modificano (o digita), Esc annulla. Passa sopra #DIV/0 per il suggerimento; scrivi «ri» per il completamento."))
                .child(self.grid.clone())
                .child(Text::caption(format!("ultimo commit: {}", self.last))),
        )
    }
}
