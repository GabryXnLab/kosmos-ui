//! Pagina «Lotto K-23 (b)»: testata con KPI dentro la card, pannelli per breakpoint, legenda sulla riga delle chip,
//! etichette personalizzate delle barre, evento di cambio vista del calendario.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::Text;
use kosmos::*;

pub struct NovitaK23bPage {
    bars: Entity<BarChart>,
    anelli: Entity<RadialBar>,
}

impl NovitaK23bPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let bars = cx.new(|_| {
            BarChart::new()
                .categories(["Analisi 1", "Fisica 1", "Geometria", "Chimica"])
                .stacked()
                .series(vec![Bars::new("Giusti", vec![40., 28., 22., 9.]), Bars::new("Sbagliati", vec![6., 9., 4., 6.])])
                .value_labels_with(|c, fine| {
                    let giusti = [40., 28., 22., 9.][c];
                    format!("{:.0}%", giusti / fine * 100.)
                })
        });
        let anelli = cx.new(|_| RadialBar::new().rings(vec![Ring::new("Analisi 1", 52., 94.), Ring::new("Fisica 1", 28., 78.), Ring::new("Geometria", 33., 66.)]).centre("27", "giorni").legend_beside(px(156.)));
        Self { bars, anelli }
    }
}

fn testata() -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_4()
        .child(IconTile::new(IconName::Sigma).series(0))
        .child(div().flex_1().child(Text::overline("Materia · 9 CFU")).child(Text::h2("Analisi 1")))
}

fn stats() -> Vec<MetricTile> {
    vec![
        MetricTile::new("Concetti", Some(16.), "").icon(IconTile::new(IconName::Network).series(0)).caption("1 non ancora iniziato"),
        MetricTile::new("Ripassi dovuti", Some(7.), "").icon(IconTile::new(IconName::Layers).series(1)).caption("prossimo fra 2 h"),
        MetricTile::new("Fonti", Some(9.), "").icon(IconTile::new(IconName::Files).series(2)).caption("3 dubbi di OCR"),
        MetricTile::new("Esercizi", Some(227.), "").icon(IconTile::new(IconName::CheckCheck).series(3)).caption("85% giusti"),
    ]
}

fn giorni() -> Vec<TimelineDay> {
    let ev = |id: &'static str, t: &'static str, ora: &'static str, label: &'static str, ic: IconName, tinta: usize| TimelineItem::new(id, t).time(ora).label(label).tint(tinta).icon(ic);
    vec![
        TimelineDay::new("12", "gio").today(true).items([ev("a", "Analisi 1", "09:00", "Lezione", IconName::BookOpen, 0), ev("b", "Ripasso derivate", "14:30", "Ripasso", IconName::Brain, 1)]),
        TimelineDay::new("13", "ven").items([ev("c", "Fisica 1", "10:30", "Lezione", IconName::Presentation, 2), ev("d", "Simulazione", "17:00", "Prova", IconName::Flag, 3)]),
        TimelineDay::new("14", "sab").items([ev("e", "Geometria", "09:00", "Lezione", IconName::BookOpen, 4)]),
    ]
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

fn banco_demo() -> impl IntoElement {
    let pannello = |t: &'static str, h: f32| Card::new().fill().child(SectionHeader::new(t)).child(div().h(px(h)).pt_3().child(Text::caption("corpo")));
    Grid::new("k23b-banco")
        .cell(Col::new(pannello("Risultato", 90.)).spans(Span::new(12).md(6).xl(5)))
        .cell(Col::new(pannello("Grafico", 250.)).spans(Span::new(12).xl(7)).rows(2).order_at(Breakpoint::Base, 3).order_at(Breakpoint::Xl, 0))
        .cell(Col::new(pannello("Considerazioni", 90.)).spans(Span::new(12).md(6).xl(5)))
}

impl Render for NovitaK23bPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sezione = |t: &'static str, c: AnyElement| div().flex().flex_col().gap_2().child(Text::overline(t)).child(c);
        // Scheda accanto a una più alta: la cella è `h_full` in colonna, la card `fill`, il grafico `flex_1`.
        let barre = div().h_full().flex().flex_col().child(Card::new().fill().child(div().size_full().flex().flex_col().child(SectionHeader::new("Esercizi per materia").action(chips())).child(div().flex_1().min_h(px(200.)).pt_3().child(self.bars.clone()))));
        let alta = Card::new().fill().child(SectionHeader::new("Copertura")).child(div().h(px(320.)).pt_3().child(self.anelli.clone()));
        Page::new("Lotto K-23 (b)").headless().child(
            div()
                .flex()
                .flex_col()
                .gap_6()
                .child(sezione("Dashboard::kpis_in_hero", Dashboard::new("k23b-dash").hero(testata()).kpis_in_hero().kpis(stats()).into_any_element()))
                .child(sezione("Col::order_at (grafico sotto stretto, accanto da xl)", banco_demo().into_any_element()))
                .child(sezione(
                    "SectionHeader con 5 chip · BarChart::value_labels_with (percentuale) · BarChart che riempie · marcatori quadrati",
                    Grid::new("k23b-bars").col(Span::new(12).xl(6), barre).col(Span::new(12).xl(6), alta).into_any_element(),
                ))
                .child(sezione("week_grid con icone", Timeline::new(giorni()).id("k23b-week").week_grid().into_any_element())),
        )
    }
}
