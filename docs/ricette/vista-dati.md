# Ricetta: vista dati (DataView / DataTable)

**Parti da**: `scripts/nuova-schermata.sh vista-dati <app> <nome>` (lo scheletro compilato è più sotto, incluso dal file: non lo riscrivere).

**Quando**: elenco tabellare con ricerca, filtri a chip e dettaglio della riga (`DataView`); la sola tabella virtualizzata, ordinabile (`DataTable`).
Scheletro compilato: `examples/catalogo.rs` (`Fonti`, `table()`, `data_view()`, `sources_page()`); vetrina: `examples/vetrina/viste.rs`, `dati.rs`.

```rust
struct Fonti;   // la sorgente: righe e celle, nell'ordine dell'app
impl TableSource for Fonti {
    fn rows(&self) -> usize { 2 }
    fn cell(&self, row: usize, col: usize) -> Cell {
        match (row, col) {
            (_, 0) => Cell::text(["Dispense", "Appunti"][row]),
            (0, 1) => Cell::Number { value: Some(12.5), unit: Some("MB".into()) },
            (_, 1) => Cell::unknown(),                                  // «—», mai 0
            _ => Cell::Status(if row == 0 { Tone::Ok } else { Tone::Warn }, ["letto", "da verificare"][row].into()),
        }
    }
}

let cols = vec![Column::text("Fonte"), Column::number("Peso", 1), Column::status("Stato")];
let view = cx.new(|cx| {
    DataView::new("fonti", cols, Fonti, window, cx)
        .chips(vec![FilterChip::new("ok", "Lette"), FilterChip::new("dubbio", "Da verificare")])
        // true se la riga passa: la ricerca E ogni chip acceso (`chips` = indici; 0 = «Lette», cioè la riga 0)
        .filter(|row, query, chips| (query.is_empty() || ["Dispense", "Appunti"][row].contains(query)) && chips.iter().all(|c| (*c == 0) == (row == 0)))
        .detail(|row, _, _| SectionHeader::new(format!("Riga {row}")).into_any_element())
});
// stati: view.update(cx, |v, cx| v.set_state(PageState::Loading, cx));  PageState::error("..").detail("..");  PageState::Ready
// dati nuovi: v.set_source(NuovaSorgente, cx)
```

- Senza `.filter(..)` la ricerca cerca nelle celle di testo (`text_matches`). Nel filtro `row` è l'indice originale della sorgente.
- Solo tabella: `cx.new(|cx| DataTable::new(cols, Fonti, window, cx))` + `cx.subscribe(&t, |_, _, ev: &DataTableEvent, _| ..)` (`Selected(riga)`).
- Colonne: `Column::number(titolo, decimali)` allinea e usa cifre tabulari; `Column::status` mostra la pillola del `Tone`.

**Scheletro** (`examples/scheletri/vista_dati.rs`, compilato a ogni `verify.sh`; `scripts/nuova-schermata.sh vista-dati <app> <nome>` lo copia in un'app: i dati finti sono le righe `// DATI:`).

<!-- scheletro: vista_dati -->
```rust
use kosmos::prelude::*;

// --- schermata
/// La sorgente: righe e celle nell'ordine dell'app; la tabella è virtualizzata.
struct Dati;

// DATI: nome, gruppo, valore (None = non misurato), tono e testo dello stato
const RIGHE: [(&str, &str, Option<f64>, Tone, &str); 4] = [
    ("Elemento 01", "Gruppo A", Some(42.5), Tone::Ok, "attivo"),
    ("Elemento 02", "Gruppo B", Some(18.), Tone::Warn, "in verifica"),
    ("Elemento 03", "Gruppo A", None, Tone::Unknown, "—"),
    ("Elemento 04", "Gruppo C", Some(91.2), Tone::Ok, "attivo"),
];

impl TableSource for Dati {
    fn rows(&self) -> usize {
        RIGHE.len()
    }

    fn cell(&self, row: usize, col: usize) -> Cell {
        let (nome, gruppo, valore, tono, stato) = RIGHE[row];
        match col {
            0 => Cell::text(nome),
            1 => Cell::text(gruppo),
            2 => valore.map_or_else(Cell::unknown, |v| Cell::Number { value: Some(v), unit: Some("u".into()) }),
            _ => Cell::Status(tono, stato.into()),
        }
    }
}

pub struct Scheletro {
    vista: Entity<DataView>,
}

impl Scheletro {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let colonne = vec![Column::text("Elemento"), Column::text("Gruppo"), Column::number("Valore", 1), Column::status("Stato")];
        let vista = cx.new(|cx| {
            DataView::new("registro", colonne, Dati, window, cx)
                .chips(vec![FilterChip::new("ok", "Attivi"), FilterChip::new("ignoto", "Non misurati")])
                // `riga` è l'indice nella sorgente; `chips` gli indici dei filtri accesi
                .filter(|riga, query, chips| (query.is_empty() || RIGHE[riga].0.contains(query)) && chips.iter().all(|c| (*c == 0) == (RIGHE[riga].3 == Tone::Ok)))
                .detail(|riga, _, _| SectionHeader::new(RIGHE[riga].0).eyebrow(RIGHE[riga].1).into_any_element())
        });
        // parte con la prima riga aperta nel dettaglio (indice della sorgente)
        vista.update(cx, |v, cx| v.select(0, cx));
        // stati: vista.update(cx, |v, cx| v.set_state(PageState::Loading, cx)); PageState::error("..").detail("..")
        Self { vista }
    }
}

impl Render for Scheletro {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Page::new("Registro").subtitle("Elenco filtrabile con dettaglio della riga")
            .action(Button::new("esporta", "Esporta").ghost().icon(IconName::Download))
            .child(Frame::new().h(Extent::Units(100)).child(self.vista.clone()))
    }
}
// --- fine schermata
```
<!-- /scheletro -->

**Errori tipici**
- Da non fare: tabella disegnata con `div()` per righe: non è virtualizzata (1e5 righe = app ferma). Usa sempre `TableSource`.
- Da non fare: contenitore senza altezza (`div().h(px(300.)).child(view.clone())` o `flex_1`).
- Celle `Cell::number(0.)` per «non misurato»: usa `Cell::unknown()`; testo di stato con `Tone` sbagliato (`Err` solo per errori veri).
- `set_source` creando una nuova entità invece di aggiornare quella esistente.
