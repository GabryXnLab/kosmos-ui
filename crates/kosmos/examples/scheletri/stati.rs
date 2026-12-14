use kosmos::prelude::*;

// --- schermata
/// Ogni ramo ha la sua schermata: mai una pagina vuota durante il caricamento o dopo un errore.
pub enum Dati {
    Caricamento,
    Pronto(Vec<&'static str>),
    Fallito(SharedString),
}

pub struct Scheletro {
    dati: Dati,
}

impl Scheletro {
    // DATI: all'avvio parte la richiesta; all'esito `self.dati = Dati::Pronto(..)` o `Dati::Fallito(..)` e `cx.notify()`
    pub fn new(dati: Dati) -> Self {
        Self { dati }
    }
}

impl Render for Scheletro {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pagina = Page::new("Elementi");
        match &self.dati {
            Dati::Caricamento => pagina.state(PageState::Loading),
            Dati::Fallito(causa) => pagina.state(PageState::error("Non riesco a caricare").detail(causa.clone()).action(
                Button::new("riprova", "Riprova").on_click(cx.listener(|t, _, _, cx| { t.dati = Dati::Caricamento; cx.notify(); })),
            )),
            Dati::Pronto(v) if v.is_empty() => pagina.state(PageState::empty("Nessun elemento").detail("Aggiungi il primo per iniziare").action(Button::new("nuovo", "Aggiungi").primary())),
            Dati::Pronto(v) => pagina.child(Stack::new().children(v.iter().map(|n| ListRow::new(*n, *n).trailing(Pill::new("—").tone(Tone::Unknown))))),
        }
    }
}
// --- fine schermata
