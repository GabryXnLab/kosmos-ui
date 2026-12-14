//! Pagina «Lotto K-23 (c)»: intestazione di sezione con azione breve/larga a più larghezze, legenda sotto le chip del
//! calendario, nodi del grafo larghi quanto l'etichetta, retta con lo 0, sottotitolo a destra e anello con legenda a lato in card stretta.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::Text;
use kosmos::*;

pub struct NovitaK23cPage {
    grafo: Entity<GraphMap>,
    anelli: Entity<RadialBar>,
    calendario: Entity<Calendar>,
    livelli: Entity<GraphMap>,
}

impl NovitaK23cPage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let n = |id: &str, label: &str, v: f32, t: Tone| GraphNode::new(id.to_string(), label.to_string()).value(v).tone(t);
        let grafo = cx.new(|_| {
            GraphMap::new()
                .min_height(200.)
                .nodes(vec![
                    n("lim", "Limiti", 0.9, Tone::Ok),
                    n("ser", "Serie numeriche e successioni", 0.4, Tone::Warn),
                    n("der", "Derivate", 0.7, Tone::Ok),
                    n("int", "Integrali impropri", 0.2, Tone::Err),
                ])
                .edges(vec![GraphEdge::new("lim", "ser"), GraphEdge::new("lim", "der"), GraphEdge::new("der", "int"), GraphEdge::new("ser", "int")])
        });
        let anelli = cx.new(|_| {
            RadialBar::new()
                .rings(vec![Ring::new("Analisi matematica 1", 52., 94.), Ring::new("Fisica generale 1", 28., 78.), Ring::new("Geometria e algebra lineare", 33., 66.)])
                .centre("27", "giorni")
                .legend_beside(px(170.))
        });
        let calendario = cx.new(|cx| Calendar::new(window, cx));
        calendario.update(cx, |c, cx| {
            let cats = ["Analisi 1", "Fisica 1", "Geometria", "Chimica generale", "Informatica", "Statistica", "Algebra lineare", "Probabilità"];
            c.set_categories(cats.iter().enumerate().map(|(i, l)| CalCategory::new(*l, i).count(3)).collect(), cx);
            c.set_legend(vec![CalLegendItem::new("Lezione", EventKind::Block), CalLegendItem::new("Studio", EventKind::Outline), CalLegendItem::new("Esame", EventKind::Emphasis)], cx);
        });
        let livelli = cx.new(|_| {
            GraphMap::new()
                .nodes(vec![
                    n("lim", "Limiti", 0.9, Tone::Ok),
                    n("con", "Continuità", 0.8, Tone::Ok),
                    n("der", "Derivate", 0.7, Tone::Ok),
                    n("stu", "Studio di funzione completo", 0.5, Tone::Warn),
                    n("ser", "Serie numeriche e successioni", 0.4, Tone::Warn),
                    n("int", "Integrali", 0.2, Tone::Err),
                ])
                .edges(vec![GraphEdge::new("lim", "con"), GraphEdge::new("con", "der"), GraphEdge::new("der", "stu"), GraphEdge::new("stu", "int"), GraphEdge::new("lim", "ser"), GraphEdge::new("ser", "int")])
        });
        Self { grafo, anelli, calendario, livelli }
    }
}

fn chips() -> Cluster {
    Cluster::new().children([
        LegendChip::new("Analisi 1").series(0).value("68"),
        LegendChip::new("Fisica 1").series(1).value("54"),
        LegendChip::new("Geometria").series(2).value("61"),
        LegendChip::new("Chimica").series(3).value("47"),
        LegendChip::new("Informatica").series(4).value("72"),
    ])
}

fn pill_e_selettore(id: &'static str) -> impl IntoElement {
    div().flex().flex_wrap().items_center().justify_end().gap_2().child(Pill::new("In corso").tone(Tone::Info)).child(Segmented::new(id, ["Sessione 1", "Sessione 2", "Sessione 3"], 0))
}

fn card_larga(w: f32, azione: AnyElement) -> impl IntoElement {
    let h = SectionHeader::new("Padronanza per materia").action(azione);
    div().w(px(w)).child(Card::new().child(h).child(div().pt_3().child(Text::caption(format!("card da {w:.0} px")))))
}

fn esami() -> impl IntoElement {
    let riga = |i: usize, mese: &'static str, giorno: &'static str, nome: &'static str, pct: u32, giorni: &'static str| {
        ListRow::new(("esame", i), nome)
            .leading(DateTile::new(mese, giorno).series(i))
            .below(ProgressBar::new(Some(pct as f32 / 100.)))
            .trailing(Pill::new(giorni))
    };
    div().w(px(400.)).child(Card::new().child(riga(0, "dic", "9", "Analisi 1", 68, "27 g")).child(riga(1, "dic", "18", "Fisica 1", 54, "36 g")).child(riga(2, "gen", "14", "Geometria", 41, "63 g")))
}

impl Render for NovitaK23cPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sezione = |t: &'static str, c: AnyElement| div().flex().flex_col().gap_2().child(Text::overline(t)).child(c);
        let riga = |c: Vec<AnyElement>| div().flex().flex_wrap().items_start().gap_4().children(c).into_any_element();
        let corta = || Text::caption("Vedi tutto").into_any_element();
        let rette = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(NumberLine::new([Interval::closed(-2., 6.)]))
            .child(NumberLine::new([Interval::below(5., false)]))
            .child(NumberLine::new([Interval::above(-4., true)]))
            .into_any_element();
        let gruppo = SettingGroup::new("Generale")
            .subtitle("come ti chiama e quando ti avvisa")
            .subtitle_end()
            .line(SettingLine::new("Promemoria dei ripassi").description("Una notifica quando ci sono carte da ripassare.").control(Switch::new("k23c-sw", true, "Promemoria dei ripassi")));
        Page::new("Lotto K-23 (c)").headless().child(
            div()
                .flex()
                .flex_col()
                .gap_6()
                .child(sezione("DateTile: tessera data tinta (series 0-2) nello slot iniziale di ListRow", esami().into_any_element()))
                .child(sezione("GraphMap: 5 livelli in una card da 760 px, etichette lunghe su due righe", div().w(px(760.)).child(Card::new().child(self.livelli.clone())).into_any_element()))
                .child(sezione("SectionHeader: azione breve (260, 375, 640 px)", riga(vec![card_larga(260., corta()).into_any_element(), card_larga(375., corta()).into_any_element(), card_larga(640., corta()).into_any_element()])))
                .child(sezione("SectionHeader: 5 chip di legenda (375, 640 px)", riga(vec![card_larga(375., chips().into_any_element()).into_any_element(), card_larga(640., chips().into_any_element()).into_any_element()])))
                .child(sezione("SectionHeader: pillola + selettore (375, 640 px)", riga(vec![card_larga(375., pill_e_selettore("k23c-sel").into_any_element()).into_any_element(), card_larga(640., pill_e_selettore("k23c-sel2").into_any_element()).into_any_element()])))
                .child(sezione("Calendar: chip su più righe, legenda sotto", div().h(px(220.)).child(self.calendario.clone()).into_any_element()))
                .child(sezione("GraphMap: nodo largo quanto l'etichetta più lunga", div().h(px(210.)).w_full().child(self.grafo.clone()).into_any_element()))
                .child(sezione("Panel::badge_icon (pagina «Banco v2»); NumberLine con lo 0: [−2, 6], (−∞, 5), [−4, +∞)", rette))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_start()
                        .gap_6()
                        .child(sezione("SettingGroup::subtitle_end", div().w(px(560.)).child(gruppo).into_any_element()))
                        .child(sezione("RadialBar::legend_beside in card da 375 px (disegno proporzionale)", div().w(px(375.)).child(Card::new().child(div().h(px(200.)).child(self.anelli.clone()))).into_any_element())),
                ),
        )
    }
}
