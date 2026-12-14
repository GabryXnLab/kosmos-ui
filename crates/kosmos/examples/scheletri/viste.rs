//! Gli scheletri costruiti per la vetrina e per l'esempio `scheletri`: ognuno è il file che `scripts/nuova-schermata.sh`
//! copia in un'app. Qui solo il collegamento (cornice, istanze di prova); il codice dello scheletro non si cambia.

#![allow(dead_code)]

#[path = "banco_strumenti.rs"]
mod banco_strumenti;
#[path = "guscio.rs"]
mod guscio;
#[path = "impostazioni.rs"]
mod impostazioni;
#[path = "master_detail.rs"]
mod master_detail;
#[path = "pagina_dashboard.rs"]
mod pagina_dashboard;
#[path = "stati.rs"]
mod stati;
#[path = "vista_dati.rs"]
mod vista_dati;

use kosmos::prelude::*;
use stati::Dati;

/// Una vista dentro una cornice di altezza fissa (il guscio riempie il genitore).
struct Cornice {
    view: AnyView,
    h: u16,
}

impl Render for Cornice {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Frame::new().h(Extent::Units(self.h)).child(self.view.clone())
    }
}

/// Le quattro facce della ricetta stati, due per riga.
struct StatiGriglia(Vec<Entity<stati::Scheletro>>);

impl Render for StatiGriglia {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let cella = |i: usize| Frame::new().h(Extent::Units(80)).grow().child(self.0[i].clone());
        Stack::new().child(Row::new().gap(Spacing::S4).child(cella(0)).child(cella(1))).child(Row::new().gap(Spacing::S4).child(cella(2)).child(cella(3)))
    }
}

/// Il guscio riempie il genitore: nella vetrina sta in una cornice, a finestra piena no.
pub fn guscio(window: &mut Window, cx: &mut App, cornice: bool) -> AnyView {
    let view: AnyView = cx.new(|cx| guscio::Scheletro::new(window, cx)).into();
    if cornice { cx.new(|_| Cornice { view, h: 170 }).into() } else { view }
}

pub fn pagina_dashboard(cx: &mut App) -> AnyView {
    cx.new(pagina_dashboard::Scheletro::new).into()
}

pub fn master_detail(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| master_detail::Scheletro::new(window, cx)).into()
}

pub fn banco_strumenti(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| banco_strumenti::Scheletro::new(window, cx)).into()
}

pub fn vista_dati(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| vista_dati::Scheletro::new(window, cx)).into()
}

pub fn impostazioni(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| impostazioni::Scheletro::new(window, cx)).into()
}

pub fn stati(cx: &mut App) -> AnyView {
    let facce = [Dati::Caricamento, Dati::Fallito("Il servizio non risponde".into()), Dati::Pronto(vec![]), Dati::Pronto(vec!["Elemento Alfa", "Elemento Beta"])];
    let viste = facce.into_iter().map(|d| cx.new(|_| stati::Scheletro::new(d))).collect();
    cx.new(|_| StatiGriglia(viste)).into()
}

/// Per l'esempio `scheletri`: la vista di una ricetta dal suo nome.
pub fn per_nome(nome: &str, window: &mut Window, cx: &mut App) -> AnyView {
    match nome {
        "pagina-dashboard" => pagina_dashboard(cx),
        "master-detail" => master_detail(window, cx),
        "banco-strumenti" => banco_strumenti(window, cx),
        "vista-dati" => vista_dati(window, cx),
        "impostazioni" => impostazioni(window, cx),
        "stati" => stati(cx),
        _ => guscio(window, cx, false),
    }
}
