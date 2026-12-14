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
