//! Pagina «Moduli» della vetrina: `Page` con i suoi stati e `CardGrid` adattiva. L'`AppShell` è la radice della
//! finestra e ha un esempio proprio: `cargo run --features examples --example guscio`.

use gpui_kit::{Styled, div};
use kosmos::prelude::*;

pub struct ModuliPage {
    state: usize,
    elenco: Entity<MasterDetail>,
    cartelle: Entity<MasterDetail>,
    colonne: Entity<MasterDetail>,
}

impl ModuliPage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self { state: 0, elenco: super::elenco_app::build(window, cx), cartelle: super::elenco_cartelle::build(window, cx), colonne: super::elenco_colonne::build(window, cx) }
    }
}

impl Render for ModuliPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let choose = Segmented::new("modules-state", ["Pronta", "Caricamento", "Vuota", "Errore"], self.state).on_select(move |i, _, cx| {
            this.update(cx, |t, cx| {
                t.state = i;
                cx.notify();
            })
        });
        let state = match self.state {
            1 => PageState::Loading,
            2 => PageState::empty("Nessun esercizio").detail("Gli esercizi compaiono dopo la prima sessione"),
            3 => PageState::error("Non riesco a caricare").detail("Controlla la connessione"),
            _ => PageState::Ready,
        };
        let topics = ["Analisi 1", "Fisica 1", "Algebra lineare", "Chimica", "Probabilità"]
            .map(|t| div().flex().flex_col().gap_3().child(SectionHeader::new(t).eyebrow("Materia")).child(ProgressBar::new(Some(0.4))));
        Page::new("Materie").eyebrow("Page + CardGrid").subtitle("Ridimensiona la finestra: le colonne seguono").action(choose).state(state)
            .child(Card::new().child(SectionHeader::new("MasterDetail ad albero").eyebrow("Cartelle, trascinamento, Alt+frecce, ←/→")).child(div().h(gpui_kit::px(380.)).child(self.cartelle.clone())))
            .child(Card::new().child(SectionHeader::new("MasterDetail a colonne").eyebrow("Intestazione, stato con etichetta, azioni di riga, divisore trascinabile")).child(div().h(gpui_kit::px(340.)).child(self.colonne.clone())))
            .child(Card::new().child(PageHeader::new("Intestazione sola").eyebrow("PageHeader").subtitle("Per una pagina che non è una Page").action(Button::new("ph-act", "Azione").primary())))
            .child(CardGrid::new().items(topics))
            .child(Card::new().child(SectionHeader::new("MasterDetail con righe dell'app").eyebrow("Cartella, Ctrl e Maiusc, tasto destro, barra di gruppo")).child(div().h(gpui_kit::px(300.)).child(self.elenco.clone())))
    }
}
