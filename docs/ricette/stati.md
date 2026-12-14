# Ricetta: stati (vuoto, caricamento, errore, ignoto «—»)

**Parti da**: `scripts/nuova-schermata.sh stati <app> <nome>` (lo scheletro compilato è più sotto, incluso dal file: non lo riscrivere).

**Quando**: sempre, per ogni schermata che dipende da dati: non esiste «solo il caso felice». I moduli hanno gli stati già dentro.
Scheletro compilato: `examples/catalogo.rs` (`page_states()`, `states()`, `unknown_value()`, `sources_page()`).

| Dove | Vuoto | Caricamento | Errore |
|---|---|---|---|
| `Page` | `.state(PageState::empty("Nessuna fonte").detail("Aggiungi un PDF").action(Button::new("add", "Aggiungi")))` | `.state(PageState::Loading)` | `.state(PageState::error("Non raggiungibile").detail("Riprova fra poco").action(Button::new("retry", "Riprova")))` |
| `DataView` | tabella con 0 righe (messaggio integrato) o `set_state(PageState::empty(..).detail(..), cx)` | `set_state(PageState::Loading, cx)` | `set_state(PageState::error(..).detail(..), cx)` (l'azione di `PageState` qui non si disegna) |
| `Workbench` | — | `set_state(PageState::Loading, cx)` | `set_state(PageState::error(..), cx)` (azione «Riprova» → `WorkbenchEvent::Run`) |
| `CardGrid` | `.empty(EmptyState::new("Nessuna materia"))` | — | — |
| pezzo di pagina | `EmptyState::new(t).icon(..).detail(..).action(..)` | `Skeleton::new("sk").w(px(200.)).h(px(16.))` | `ErrorState::new(t).detail(..).action(..)` |

```rust
let page = match &self.data {                       // un enum nell'app: Loading / Ready(Vec<..>) / Failed(String)
    Data::Loading => Page::new("Studio").state(PageState::Loading),
    Data::Failed(e) => Page::new("Studio").state(PageState::error("Non riesco a caricare").detail(e.clone())
        .action(Button::new("retry", "Riprova").on_click(cx.listener(|t, _, _, cx| t.reload(cx))))),
    Data::Ready(v) if v.is_empty() => Page::new("Studio").state(PageState::empty("Nessuna fonte")),
    Data::Ready(v) => Page::new("Studio").child(/* contenuto */),
};
```

**Ignoto (non misurato)**: il valore che non si conosce si passa come `None`: `MetricTile::new("Temp", None, "°C")`, `Readout::new(.., None, ..)`,
`Cell::unknown()`, `Tone::Unknown`, `ProgressBar::new(None)`. Si disegna «—» in `fg3`. Mai `0`, mai `Ok`/`Warn`/`Err` per un dato assente.

**Scheletro** (`examples/scheletri/stati.rs`, compilato a ogni `verify.sh`; `scripts/nuova-schermata.sh stati <app> <nome>` lo copia in un'app: i dati finti sono le righe `// DATI:`).

<!-- scheletro: stati -->
```rust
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
```
<!-- /scheletro -->

**Errori tipici**
- Mostrare una pagina vuota bianca mentre carica o dopo un errore: ogni ramo dell'enum ha il suo stato.
- Errore senza azione: dai sempre «Riprova» (o la causa in `.detail`).
- Spinner o testo «Caricamento...» a mano: `PageState::Loading` / `Skeleton`.
- `0` al posto dell'ignoto, o colore di stato scritto a mano per un errore (`Tone::Err` o `ErrorState`).
