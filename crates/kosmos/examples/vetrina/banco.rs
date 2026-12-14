//! Pagina «Banco» della vetrina: oscillatore armonico smorzato nel `Workbench` (parametri → grafico, letture, passaggi, console).

use std::sync::Arc;

use gpui_kit::{Styled, div, px};
use kosmos::prelude::*;

// BEGIN schermata
pub struct BancoPage {
    wb: Entity<Workbench>,
    inspector: Entity<ParamInspector>,
    plot: Entity<PlotState>,
    table: Entity<DataTable>,
    _sub: Subscription,
}

impl BancoPage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let inspector = cx.new(|_| ParamInspector::new());
        inspector.update(cx, |i, cx| {
            i.add_group("Sistema", vec![Param::new("m", "Massa", 0.1, 10., 1.).unit("kg").step(0.1), Param::new("k", "Costante elastica", 1., 100., 20.).unit("N/m").step(0.5)], window, cx);
            i.add_group("Condizioni", vec![Param::new("c", "Smorzamento", 0., 10., 0.6).unit("Ns/m").step(0.05), Param::new("x0", "Posizione iniziale", -2., 2., 1.).unit("m").step(0.05)], window, cx);
        });
        inspector.update(cx, |i, cx| {
            i.add_group("Analisi", vec![
                ParamSpec::text("etichetta", "Titolo del grafico").placeholder("x(t)").description("Facoltativo: compare nella scheda del grafico."),
                ParamSpec::choice("integratore", "Integratore", ["Eulero", "Verlet", "RK4"]).default("Verlet"),
                ParamSpec::bool("tabella", "Tabella dei valori", true).description("Una riga ogni 0,25 s, per controllare i numeri del grafico."),
            ], window, cx);
        });
        let console = cx.new(|cx| Console::new(window, cx));
        console.update(cx, |c, cx| {
            c.push(Line::info("Prova «k = 5» per impostare un parametro."), cx);
            c.push(Line::output("simulazione: 2000 passi di 5 ms, integratore Verlet"), cx);
        });
        let plot = cx.new(|_| PlotState::new());
        plot.update(cx, |p, _| { p.labels("tempo", "x"); p.units(Some("s".into()), Some("m".into())); });
        let wb = cx.new(|cx| Workbench::new("Oscillatore armonico smorzato", inspector.clone(), console.clone(), cx).description("m·x'' + c·x' + k·x = 0").command("export", "Esporta").explanation("Lo smorzamento relativo ζ = c / (2·√(k·m)) decide il regime: ζ < 1 oscilla e si spegne, ζ ≥ 1 rientra senza oscillare."));
        let sub = cx.subscribe_in(&wb, window, move |this, _, ev: &WorkbenchEvent, window, cx| {
            match ev {
                WorkbenchEvent::Console(ConsoleEvent::Submit(cmd)) => {
                    let set = cmd.split_once('=').and_then(|(id, v)| Some((id.trim(), parse_number(v)?)));
                    let ok = set.is_some_and(|(id, v)| this.inspector.update(cx, |i, cx| i.set_value(id, v, window, cx)));
                    console.update(cx, |c, cx| c.push(if ok { Line::output("ok") } else { Line::error(format!("comando non valido: {cmd}")) }, cx));
                }
                WorkbenchEvent::Command(a) => eprintln!("[banco] azione {a}"),
                _ => {}
            }
            this.recompute(cx);
        });
        let table = cx.new(|cx| DataTable::from_strings(["t [s]", "x [m]"], Vec::<Vec<String>>::new(), window, cx));
        let mut page = Self { wb, inspector, plot, table, _sub: sub };
        page.recompute(cx);
        page
    }

    fn recompute(&mut self, cx: &mut Context<Self>) {
        let v = |id| self.inspector.read(cx).value(id, cx).unwrap_or(0.);
        let (m, k, c, x0) = (v("m"), v("k"), v("c"), v("x0"));
        let (ts, xs) = simulate(m, k, c, x0);
        self.plot.update(cx, |p, _| p.set_series(vec![Series::new("x(t)", ts.clone(), xs.clone())]));
        let (zeta, w0) = (c / (2. * (k * m).sqrt()), (k / m).sqrt());
        let steps = vec![
            Step::new("Equazione", "m·x'' + c·x' + k·x = 0").verified(true),
            Step::new("Pulsazione propria", format!("ω₀ = √(k/m) = {w0:.3} rad/s")).verified(true),
            Step::new("Regime", format!("ζ = {zeta:.3}: {}", if zeta < 1. { "sottosmorzato" } else { "sovrasmorzato" })),
        ];
        let rows: Vec<Vec<String>> = ts.iter().zip(xs.iter()).step_by(50).map(|(t, x)| vec![format!("{t:.2}"), format!("{x:.4}")]).collect();
        self.table.update(cx, |t, cx| t.set_source(StringRows::new(rows), cx));
        let title = self.inspector.read(cx).get("etichetta", cx).and_then(|v| v.as_str().filter(|s| !s.is_empty()).map(str::to_string)).unwrap_or_else(|| "x(t)".into());
        let with_table = self.inspector.read(cx).get("tabella", cx).and_then(|v| v.as_bool()).unwrap_or(true);
        let mut tabs = vec![ResultView::Plot(self.plot.clone()).titled(title)];
        if with_table {
            tabs.push(ResultView::Table(self.table.clone()).titled("Valori"));
        }
        tabs.push(ResultView::Steps(steps).into());
        self.wb.update(cx, |w, cx| {
            w.set_results(tabs, cx);
            w.set_readouts(vec![Readout::new("Periodo", Some(std::f64::consts::TAU / w0), "s"), Readout::new("Smorzamento relativo ζ", Some(zeta), ""), Readout::text("Regime", if zeta < 1. { "sottosmorzato" } else { "sovrasmorzato" }, "")], cx);
        });
    }
}

impl Render for BancoPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().h(px(880.)).child(self.wb.clone())
    }
}
// END schermata

/// Passo semi-implicito: stabile e abbastanza esatto per un grafico.
fn simulate(m: f64, k: f64, c: f64, x0: f64) -> (Arc<[f64]>, Arc<[f64]>) {
    let (dt, n) = (0.005, 2000);
    let (mut x, mut v) = (x0, 0.);
    let (mut ts, mut xs) = (Vec::with_capacity(n), Vec::with_capacity(n));
    for i in 0..n {
        ts.push(i as f64 * dt);
        xs.push(x);
        v += (-k * x - c * v) / m * dt;
        x += v * dt;
    }
    (ts.into(), xs.into())
}
