# Ricetta: banco strumenti (Workbench + ParamInspector + Plot + Console)

**Parti da**: `scripts/nuova-schermata.sh banco-strumenti <app> <nome>` (lo scheletro compilato è più sotto, incluso dal file: non lo riscrivere).

**Quando**: schermata di calcolo/simulazione: parametri a sinistra → risultato (grafico, tabella, passaggi) + letture + console. Modello completo:
`examples/vetrina/banco.rs`; scheletro compilato: `examples/catalogo.rs` (`instruments()`, `workbench()`, `workbench_events()`).

```rust
struct Banco { wb: Entity<Workbench>, inspector: Entity<ParamInspector>, plot: Entity<PlotState>, _sub: Subscription }

impl Banco {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let inspector = cx.new(|_| ParamInspector::new());
        inspector.update(cx, |i, cx| i.add_group("Sistema", vec![
            Param::new("m", "Massa", 0.1, 10., 1.).unit("kg").step(0.1),
            Param::new("k", "Rigidità", 1., 1e4, 100.).unit("N/m").log(),
        ], window, cx));
        let console = cx.new(|cx| Console::new(window, cx));
        let plot = cx.new(|_| { let mut p = PlotState::new(); p.labels("tempo", "x"); p });
        let wb = cx.new(|cx| Workbench::new("Oscillatore", inspector.clone(), console, cx)
            .description("m·x'' + k·x = 0").command("export", "Esporta").explanation("ω₀ = √(k/m)"));
        let sub = cx.subscribe(&wb, |this, _, ev: &WorkbenchEvent, cx| {
            match ev { WorkbenchEvent::Param(_) | WorkbenchEvent::Run => this.recompute(cx), _ => {} }
        });
        let mut b = Self { wb, inspector, plot, _sub: sub };
        b.recompute(cx);
        b
    }

    fn recompute(&mut self, cx: &mut Context<Self>) {
        let k = self.inspector.read(cx).value("k", cx).unwrap_or(1.);
        // ... il MOTORE calcola; qui solo mostrare:
        self.plot.update(cx, |p, _| p.set_series(vec![Series::new("x(t)", vec![0., 1.], vec![0., k])]));
        self.wb.update(cx, |w, cx| {
            w.set_results([ResultView::Plot(self.plot.clone()).titled("x(t)"),
                           ResultView::Steps(vec![Step::new("Equazione", "m·x'' + k·x = 0").verified(true)]).into()], cx);
            w.set_readouts(vec![Readout::new("Periodo", Some(0.63), "s"), Readout::new("Smorzamento", None, "")], cx);
        });
    }
}
// render: Frame::new().h(Extent::Units(180)).child(self.wb.clone())
```

- **Parametri non numerici**: `ParamSpec::text("expr","f(x)").mono().placeholder("x^2").required()`, `ParamSpec::choice(..)`, `ParamSpec::bool(..)` nello stesso `add_group` (i `Param` con `.into()`). Metti tutti i parametri nell'ispettore, non in card sopra il banco: il pulsante «Esegui» resta nell'intestazione. Al `Run` leggi `inspector.values(cx)` (e `missing(cx)` per i obbligatori); `ParamEvent::Value` segnala il cambio dei non numerici (`Changed` i cursori). Un lancio programmato usa `inspector.set(id, ParamValue, window, cx)` e la riga segue.
- Letture testuali: `Readout::text("Minimo", "min (−1, −1/e)", "")`; tabella pronta: `ResultView::strings(["x","y"], righe, window, cx)` (aggiorna con `DataTable::set_source(StringRows::new(righe), cx)`).
- Le letture non calcolate: `Readout::new(.., None, ..)` → «—». Errore del calcolo: `w.set_state(PageState::error("Calcolo fallito").detail(..), cx)`.
- Grafico da solo: `Frame::new().h(Extent::Units(80)).child(Plot::new(&state))`; serie `xs` crescenti, `NaN` interrompe la linea.
- Console: evento `WorkbenchEvent::Console(ConsoleEvent::Submit(cmd))`; rispondi con `console.update(cx, |c, cx| c.push(Line::output(..), cx))`.

**Simulazioni** (2D/3D, animazioni a fotogrammi)
- La scena è `ResultView::Custom(view)`; sopra o dentro la vista metti `Transport::new("sim").playing(..).time(..).duration(..).unit("s").on_toggle(..).on_seek(..)`: lo stato (tempo, `playing`) sta nella tua entità, il `Transport` lo ridisegna a ogni render.
- Al cambio di modello `inspector.replace_group("Modello", nuovi_parametri, window, cx)`: gli altri gruppi restano e `values`/`missing` vedono subito le righe nuove.
- A ogni tick aggiorna le letture con `set_readouts` solo se i valori sono cambiati (confronto con le precedenti), non a ogni fotogramma.

**Scheletro** (`examples/scheletri/banco_strumenti.rs`, compilato a ogni `verify.sh`; `scripts/nuova-schermata.sh banco-strumenti <app> <nome>` lo copia in un'app: i dati finti sono le righe `// DATI:`).

<!-- scheletro: banco_strumenti -->
```rust
use kosmos::prelude::*;

// --- schermata
pub struct Scheletro {
    banco: Entity<Workbench>,
    ispettore: Entity<ParamInspector>,
    grafico: Entity<PlotState>,
    _sub: Subscription,
}

impl Scheletro {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let ispettore = cx.new(|_| ParamInspector::new());
        // DATI: i parametri (id, nome, minimo, massimo, valore)
        ispettore.update(cx, |i, cx| i.add_group("Parametri", vec![
            Param::new("amp", "Ampiezza", 0.5, 10., 2.5).unit("u").step(0.5),
            Param::new("freq", "Frequenza", 0.1, 5., 1.2).unit("Hz").step(0.1),
        ], window, cx));
        let console = cx.new(|cx| Console::new(window, cx));
        let grafico = cx.new(|_| {
            let mut p = PlotState::new();
            p.labels("tempo", "y");
            p
        });
        let banco = cx.new(|cx| Workbench::new("Simulazione", ispettore.clone(), console, cx).description("y(t) = A·sin(2π f t)").command("export", "Esporta").console_open(false));
        let _sub = cx.subscribe(&banco, |this, _, ev: &WorkbenchEvent, cx| {
            if matches!(ev, WorkbenchEvent::Param(_) | WorkbenchEvent::Run) {
                this.ricalcola(cx);
            }
        });
        let mut s = Self { banco, ispettore, grafico, _sub };
        s.ricalcola(cx);
        s
    }

    /// Il motore calcola altrove; qui si mostra l'esito.
    fn ricalcola(&mut self, cx: &mut Context<Self>) {
        let amp = self.ispettore.read(cx).value("amp", cx).unwrap_or(1.);
        // DATI: l'esito del calcolo; `None` nelle letture = non calcolato, si disegna «—»
        let xs: Vec<f64> = (0..100).map(|i| i as f64 * 0.05).collect();
        let ys: Vec<f64> = xs.iter().map(|t| amp * (t * 7.5).sin()).collect();
        self.grafico.update(cx, |p, _| p.set_series(vec![Series::new("y(t)", xs, ys)]));
        let (grafico, steps) = (self.grafico.clone(), vec![Step::new("Equazione", "y(t) = A·sin(2π f t)").verified(true)]);
        self.banco.update(cx, |w, cx| {
            w.set_results([ResultView::Plot(grafico).titled("Risposta y(t)"), ResultView::Steps(steps).into()], cx);
            w.set_readouts(vec![Readout::new("Picco", Some(amp), "u"), Readout::new("Scarto residuo", None, "u")], cx);
        });
    }
}

impl Render for Scheletro {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Frame::new().h(Extent::Units(180)).child(self.banco.clone())
    }
}
// --- fine schermata
```
<!-- /scheletro -->

**Errori tipici**
- `Plot` senza altezza fissa nel genitore: non si vede. Il `Workbench` stesso vuole un genitore con altezza.
- Creare `ParamInspector`/`Console`/`PlotState` dentro `render`: si azzerano. Vanno nei campi, creati una volta.
- Ricalcolare in `render`: ricalcola negli handler degli eventi e aggiorna le entità.
- Calcoli fatti con numeri dell'LLM o a mano nella UI: la UI mostra, il motore calcola.

**Banco v2: barra compatta, pannelli, guida** (K-12; modello: `examples/vetrina/banco_v2.rs`, mockup `docs/mockup/athena-v2/banco.html`)
```rust
Workbench::new("Disequazioni", inspector.clone(), console, cx)
    .icon(IconName::Sigma).category("Algebra").description("Trova per quali valori …")
    .back(|w, cx| history.back(w, cx))
    .breadcrumb([Crumb::new("tools", "Strumenti"), Crumb::new("ineq", "Disequazioni")], |id, w, cx| ..)
    .settings(|w, cx| /* contenuto del Popover dell'ingranaggio */ Stack::new().into_any_element())
    .command("export", "Esporta")                       // finisce nel menu ⋯
    .guide(Guide::new("Come si usa").what("..").when_to_use(["..", ".."]).example("Per quali x …?", "x^2 - 4 > 0").limits([".."]))
    .console_open(false)
// poi, dopo il calcolo:
wb.update(cx, |w, cx| w.set_panels([
    Panel::new("Risultato", ResultView::Custom(view)).icon(..).note("verificato").span(Span::new(12).lg(5)),
    Panel::new("Grafico", ResultView::Plot(plot)).icon(IconName::ChartPie).span(Span::new(12).lg(7)).body_height(px(360.)),
    Panel::new("Passaggi", ResultView::Steps(steps)),
], cx));
// evento: WorkbenchEvent::UseExample(code) => inspector.update(cx, |i, cx| i.set("expr", ParamValue::from(code), w, cx))
```
- Le tre cose sono indipendenti: senza `.back/.icon/.category/.guide/.settings` il banco resta quello classico (titolo grande, «Esegui» e azioni a destra); senza `set_panels` restano le schede di `set_results`.
- Pannelli: uno slot = un `ResultView` con titolo, icona, nota e span. Sotto `compact_below` diventano schede (stesso ordine). Una scena 3D è `ResultView::Custom` con `.body_height(..)` (le viste proprie sono alte quanto il contenuto, senza altezza non si vedono se riempiono il genitore).
- Guida: col «?» o `.guide_open(true)`; in colonna solo se ai risultati restano due colonne di pannelli, altrimenti scheda sopra a destra (`workbench_plan`). Ispettore: pulsante in testa alla colonna; sotto `compact_below` parte chiuso.
- Parametri **in colonna a sinistra**, non nella card in testa del mockup (due colonne di campi): l'ispettore resta uno solo.
- Campi in alto (`InspectorPlacement::Top`): al lancio chiama `w.set_state(PageState::Loading, cx)` e la card si riduce da sola a una striscia col riepilogo (l'esito prende l'altezza); un errore la riapre. Pannelli affiancati: dai span che sommano 12 alla stessa soglia (es. passaggi `Span::new(12).md(5)` + grafico `.md(7)`), due span da 7 vanno sempre su righe diverse.

**Campi arricchiti e retta reale** (K-20; modello: `examples/vetrina/banco_v2.rs`)
```rust
inspector.update(cx, |i, cx| i.add_group("", vec![            // titolo vuoto = card di soli campi, senza intestazione
    ParamSpec::text("expr", "Disequazione").mono().required().placeholder("es. x^2 - 4 > 0")
        .example("(x-1)/(x+3) >= 0").description("Scrivi >, <, >= o <=.")
        .info(FieldInfo::new("Un'espressione con un segno di disuguaglianza.").domain("reali").example("x > 0")),
    ParamSpec::text("range", "Intervallo").unit("x").optional(),
], window, cx));
// dopo il calcolo: errore sotto il campo (bordo rosso); None lo toglie
inspector.update(cx, |i, cx| i.set_error("expr", Some("Manca la seconda condizione.".into()), cx));
// nel pannello del risultato:
NumberLine::new([Interval::below(-2., false), Interval::above(2., false)])
```
- Un form tutto tuo al posto dell'ispettore: `Workbench::fields(|w, cx| mio_form.clone().into_any_element())`; resta la stessa card a sinistra.
- «Esegui» parte anche con Ctrl+Invio (focus dentro il banco); il pulsante mostra la scorciatoia da `WorkbenchLabels::run_shortcut`.
- «Usa l'esempio» scrive nel campo ed emette `ParamEvent::Value` come una modifica dell'utente.
