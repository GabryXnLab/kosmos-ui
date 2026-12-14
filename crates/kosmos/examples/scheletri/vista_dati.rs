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
