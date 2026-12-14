//! Pagina «Banco v2» della vetrina (K-12): disequazione con dati finti nel `Workbench` v2 (barra compatta, pannelli in griglia,
//! guida «Come si usa», ispettore comprimibile). Il motore non c'è: i numeri sono scritti a mano.

use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;
use kosmos::Text;

const EXAMPLE: &str = "x^2 - 4 > 0";

struct ResultCard;

impl Render for ResultCard {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Kosmos::get(cx).palette();
        let chip = |t: &'static str| Pill::new(t).mono(true).tone(Tone::Info);
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(div().flex().items_center().gap_3().child(Text::display("x < −2")).child(div().role(TypeRole::Heading, cx).text_color(p.accent).child("∨")).child(Text::display("x > 2")))
            .child(div().flex().gap_2().child(chip("(−∞ , −2)")).child(chip("(2 , +∞)")))
            .child(NumberLine::new([Interval::below(-2., false), Interval::above(2., false)]))
            .child(Text::caption("Estremi esclusi: la disuguaglianza è stretta. Il motore ha controllato il risultato con tre valori di prova."))
    }
}

struct Considerations;

impl Render for Considerations {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let rows = [
            (IconName::Globe, 0, "Dominio: tutti i reali", "nessuna frazione o radice che lo limiti"),
            (IconName::ArrowUp, 1, "Segno: positiva fuori da [−2 , 2]", "negativa all'interno, nulla agli estremi"),
            (IconName::Check, 2, "Zeri: x = −2 e x = 2", "esclusi, perché la disuguaglianza è stretta"),
            (IconName::ArrowDown, 3, "Vertice: V(0 , −4), un minimo", "concavità verso l'alto, Δ = 16"),
        ];
        div().flex().flex_col().gap_3().children(rows.map(|(ic, i, t, d)| {
            div().flex().items_center().gap_3().child(IconTile::new(ic).series(i)).child(div().flex().flex_col().child(Text::body_strong(t)).child(Text::caption(d).ink(Ink::Fg3)))
        }))
    }
}

pub struct BancoV2Page {
    wb: Entity<Workbench>,
    inspector: Entity<ParamInspector>,
    _sub: Subscription,
}

impl BancoV2Page {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let inspector = cx.new(|_| ParamInspector::new());
        inspector.update(cx, |i, cx| {
            i.add_group("", vec![
                ParamSpec::text("expr", "Disequazione")
                    .default(EXAMPLE)
                    .mono()
                    .required()
                    .placeholder("es. x^2 - 4 > 0")
                    .example("(x-1)/(x+3) >= 0")
                    .description("Scrivi >, <, >= o <= ; l'elevamento a potenza è ^.")
                    .info(FieldInfo::new("Un'espressione con un segno di disuguaglianza. Può contenere polinomi, frazioni, radici, valori assoluti ed esponenziali.").unit("nessuna (adimensionale)").domain("numeri reali, salvo diverso avviso del motore").example("(x-1)/(x+3) >= 0")),
                ParamSpec::text("var", "Variabile").default("x").mono().placeholder("x").description("L'incognita rispetto a cui risolvere.").info(FieldInfo::new("La lettera da trovare. Se la lasci vuota la riconosco io quando c'è un solo simbolo.").domain("una lettera, anche greca").example("t")),
                ParamSpec::text("range", "Intervallo del grafico").default("-5 ; 5").mono().placeholder("es. -10 ; 10").unit("x").description("Solo per il disegno: non cambia le soluzioni.").info(FieldInfo::new("Estremi dell'asse orizzontale, separati da punto e virgola.").domain("minimo < massimo").example("-10 ; 10")),
                ParamSpec::text("extra", "Vincolo aggiuntivo")
                    .default("x > 3 e")
                    .mono()
                    .optional()
                    .placeholder("es. x > 0")
                    .invalid("Dopo «e» manca la seconda condizione. Scrivi per esempio x > 3 e x < 8.")
                    .info(FieldInfo::new("Una condizione in più da rispettare insieme alla disequazione, per restringere le soluzioni.").example("x > 0 e x < 10")),
            ], window, cx);
        });
        let console = cx.new(|cx| Console::new(window, cx));
        let plot = cx.new(|_| {
            let xs: Arc<[f64]> = (0..=200).map(|i| -5. + i as f64 * 0.05).collect();
            let fx: Arc<[f64]> = xs.iter().map(|x| x * x - 4.).collect();
            let zero: Arc<[f64]> = xs.iter().map(|_| 0.).collect();
            let mut p = PlotState::new();
            p.labels("x", "y");
            p.set_series(vec![Series::new("f(x) = x² − 4", xs.clone(), fx), Series::new("g(x) = 0", xs, zero).dashed()]);
            p
        });
        let guide = Guide::new("Come si usa")
            .what("Risolve una disuguaglianza in una variabile e ti dà le soluzioni come intervalli, con il grafico e i passaggi.")
            .when_to_use(["Studio del segno di un polinomio o di una frazione.", "Dominio di una funzione con radici o logaritmi.", "Per controllare un esercizio svolto a mano."])
            .example("Per quali x la parabola sta sopra l'asse?", EXAMPLE)
            .limits(["Una sola variabile alla volta.", "Con i parametri letterali dà i casi principali, non tutti.", "I valori approssimati sono segnati con «≈»."]);
        let wb = cx.new(|cx| {
            Workbench::new("Disequazioni", inspector.clone(), console, cx)
                .description("Trova per quali valori una disuguaglianza è vera")
                .icon(IconName::Sigma)
                .category("Algebra")
                .back(|_, _| {})
                .breadcrumb([Crumb::new("tools", "Strumenti"), Crumb::new("algebra", "Algebra"), Crumb::new("ineq", "Disequazioni")], |_, _, _| {})
                .settings(|_, cx| {
                    let p = *Kosmos::get(cx).palette();
                    let row = |label: &'static str, on| div().flex().items_center().justify_between().gap_6().text_color(p.fg).child(label).child(Switch::new(label, on, label));
                    div().flex().flex_col().gap_3().child(Text::body_strong("Impostazioni dello strumento")).child(row("Verifica numerica", true)).child(row("Mostra i passaggi", true)).child(row("Griglia nel grafico", true)).into_any_element()
                })
                .command("export", "Esporta il risultato")
                .command("copy", "Copia in LaTeX")
                .inspector_placement(InspectorPlacement::Top)
                .guide(guide)
                .guide_open(std::env::var("KOSMOS_GUIDE").is_ok())
                .console_open(false)
        });
        wb.update(cx, |w, cx| {
            let steps = vec![
                Step::new("Porta tutto a sinistra", "x² − 4 > 0").verified(true),
                Step::new("Scomponi", "(x − 2)(x + 2) > 0").verified(true),
                Step::new("Studia il segno", "positivo per x < −2 oppure x > 2").verified(true),
            ];
            w.set_panels(
                [
                    Panel::new("Risultato", ResultView::Custom(cx.new(|_| ResultCard).into())).icon(IconSource::lucide("check-check")).badge("verificato", Tone::Ok).badge_icon(IconName::Check).span(Span::new(12).lg(5)),
                    Panel::new("Grafico", ResultView::Plot(plot)).icon(IconName::ChartPie).note("le soluzioni sull'asse").span(Span::new(12).lg(7)).body_height(px(360.)),
                    Panel::new("Considerazioni", ResultView::Custom(cx.new(|_| Considerations).into())).icon(IconName::Info).note("dal motore").span(Span::new(12).lg(5)),
                    Panel::new("Passaggi", ResultView::Steps(steps)).icon(IconName::FileText).span(Span::new(12).lg(7)),
                ],
                cx,
            );
        });
        let sub = cx.subscribe_in(&wb, window, |this, _, ev: &WorkbenchEvent, window, cx| {
            if let WorkbenchEvent::UseExample(code) = ev {
                this.inspector.update(cx, |i, cx| i.set("expr", ParamValue::from(code.clone()), window, cx));
            }
        });
        Self { wb, inspector, _sub: sub }
    }
}

impl Render for BancoV2Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let _ = &self.inspector;
        div().h(px(1120.)).child(self.wb.clone())
    }
}
