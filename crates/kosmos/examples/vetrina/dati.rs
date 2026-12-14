//! Pagina «Dati» della vetrina: tabella da 100 000 righe e pannello variabili (K3).

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

const ROWS: usize = 100_000;

struct Synthetic;

impl TableSource for Synthetic {
    fn rows(&self) -> usize {
        ROWS
    }

    fn cell(&self, row: usize, col: usize) -> kosmos::Cell {
        let h = (row as u64).wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407) >> 20;
        match col {
            0 => Cell::text(format!("campione-{row:05}")),
            1 if row.is_multiple_of(13) => Cell::unknown(),
            1 => Cell::Number { value: Some((h % 2_000_000) as f64 / 100. - 10_000.), unit: Some("m".into()) },
            2 => Cell::number((h % 1000) as f64 * 1e-7),
            _ => match h % 4 {
                0 => Cell::Status(Tone::Ok, "valido".into()),
                1 => Cell::Status(Tone::Warn, "incerto".into()),
                2 => Cell::Status(Tone::Err, "scartato".into()),
                _ => Cell::Status(Tone::Neutral, "in coda".into()),
            },
        }
    }
}

struct Strumenti;

impl TableSource for Strumenti {
    fn rows(&self) -> usize {
        6
    }

    fn cell(&self, row: usize, col: usize) -> Cell {
        match col {
            0 => Cell::text(["Integrale", "Derivata", "Limite", "Matrice", "Serie", "Fourier"][row]),
            1 => Cell::text(["analisi", "analisi", "analisi", "algebra", "analisi", "segnali"][row]),
            _ => Cell::number((row as f64 + 1.) * 12.5),
        }
    }

    // Colonna Nome con icona e testo in grassetto: `cell` resta il valore su cui si ordina.
    fn element(&self, row: usize, col: usize) -> Option<AnyElement> {
        (col == 0).then(|| {
            let name = match self.cell(row, 0) {
                Cell::Text(s) => s,
                _ => SharedString::default(),
            };
            div().flex().items_center().gap_2().child(icon(IconName::Calculator)).child(div().font_weight(FontWeight::SEMIBOLD).child(name)).into_any_element()
        })
    }
}

pub struct DatiPage {
    table: Entity<DataTable>,
    multi: Entity<DataTable>,
    vars: Entity<VariablesPanel>,
    selected: Option<usize>,
}

fn var(name: &'static str, value: Cell, kind: &'static str, shape: &'static str) -> Variable {
    Variable { name: name.into(), value, kind: kind.into(), shape: shape.into() }
}

impl DatiPage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let cols = vec![Column::text("Campione"), Column::number("Quota", 2), Column::number("Residuo", 3), Column::status("Stato")];
        let table = cx.new(|cx| DataTable::new(cols, Synthetic, window, cx));
        cx.subscribe(&table, |this, _, ev: &DataTableEvent, cx| {
            let DataTableEvent::Selected(row) = ev;
            this.selected = Some(*row);
            cx.notify();
        })
        .detach();
        let multi = cx.new(|cx| {
            let cols = vec![Column::text("Nome").grow(), Column::text("Area").width(px(110.)), Column::number("Tempo (ms)", 1).width(px(110.)).sortable(false)];
            let rows = RowOptions::new()
                .on_primary(|key, _, _| println!("apri {key}"))
                .menu(|key, sel| {
                    let n = sel.len();
                    vec![
                        MenuItemSpec::new(format!("Apri {key}")).icon(IconName::Eye).on_click(|_, _| {}).into(),
                        MenuItemSpec::new(if n > 1 { format!("Elimina {n} righe") } else { "Elimina".to_string() }).icon(IconName::Trash).danger().on_click(|_, _| {}).into(),
                    ]
                })
                .actions(|_| vec![IconButton::new("copia", IconName::Copy, "Copia").into_any_element()])
                .background(RowBackground::new("sfondo-tabella", || vec![MenuItemSpec::new("Nuovo").icon(IconName::Plus).on_click(|_, _| {}).into()]));
            DataTable::new(cols, Strumenti, window, cx).rows(rows)
        });
        let vars = cx.new(|cx| {
            VariablesPanel::new(
                vec![
                    var("A", Cell::unknown(), "double", "3×3"),
                    var("g", Cell::number(9.81), "double", "1×1"),
                    var("lambda", Cell::number(2.5e-7), "double", "1×1"),
                    var("n", Cell::number(42.), "int", "1×1"),
                    var("risultato", Cell::Number { value: Some(-0.0), unit: Some("J".into()) }, "double", "1×1"),
                    var("nome", Cell::text("prova"), "string", "1×5"),
                    var("tempi", Cell::Empty, "double", "1×1000"),
                ],
                window,
                cx,
            )
        });
        Self { table, multi, vars, selected: None }
    }
}

impl Render for DatiPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Le altezze delle tabelle seguono la scala del testo come le loro righe: stesse righe visibili a ogni scala.
        let z = Kosmos::get(cx).text_scale;
        let title = format!("Tabella dati, {ROWS} righe");
        let sub = self.selected.map_or("Nessuna riga selezionata".to_string(), |r| format!("Riga originale {r}"));
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                Card::new()
                    .fill()
                    .child(SectionHeader::new(title))
                    .child(div().pt_3().h(px(420.) * z).child(self.table.clone()))
                    .child(div().pt_2().child(Pill::new(sub))),
            )
            .child(
                Card::new()
                    .fill()
                    .child(SectionHeader::new("Righe interattive: Ctrl/Shift, doppio clic, tasto destro, azioni al passaggio"))
                    .child(div().pt_3().h(px(340.) * z).child(self.multi.clone())),
            )
            .child(Card::new().fill().child(SectionHeader::new("Variabili")).child(div().pt_3().h(px(300.) * z).child(self.vars.clone())))
    }
}
