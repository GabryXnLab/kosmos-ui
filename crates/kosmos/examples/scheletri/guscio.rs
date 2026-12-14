use kosmos::prelude::*;

// --- schermata
pub struct Scheletro {
    section: SharedString,
    panoramica: Entity<Panoramica>,
    elementi: Entity<MasterDetail>,
}

impl Scheletro {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // DATI: gli elementi dell'app; le viste con stato si creano qui, una volta, e si tengono nei campi
        let items = ["Alfa", "Beta", "Gamma"].map(|n| ListItem::new(n, n).subtitle("Gruppo principale"));
        let detail = |it: &ListItem, _: &mut Window, _: &mut App| SectionHeader::new(it.title.clone()).eyebrow("Elemento").into_any_element();
        let elementi = cx.new(|cx| MasterDetail::new("elementi", items.to_vec(), Some("Cerca un elemento"), detail, window, cx));
        Self { section: "panoramica".into(), panoramica: cx.new(|_| Panoramica), elementi }
    }
}

impl Render for Scheletro {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let body: AnyView = match self.section.as_ref() {
            "elementi" => self.elementi.clone().into(),
            _ => self.panoramica.clone().into(),
        };
        // DATI: le sezioni della rail (id, titolo, icona)
        AppShell::new("Applicazione", self.section.clone())
            .sections([Section::new("panoramica", "Panoramica", IconName::LayoutDashboard).badge("3"), Section::new("elementi", "Elementi", IconName::Layers)])
            .on_select(move |id, _, cx| this.update(cx, |t, cx| { t.section = id.clone(); cx.notify(); }))
            .action(IconButton::new("prefs", IconName::Settings, "Impostazioni"))
            .rail_footer(StatusDot::new("Sincronizzato", Tone::Ok))
            .content(body)
    }
}

struct Panoramica;

impl Render for Panoramica {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // DATI: nome e avanzamento di ogni scheda; `None` = non misurato
        let schede = [("Gruppo Alfa", Some(0.75)), ("Gruppo Beta", Some(0.4)), ("Gruppo Gamma", None)];
        Page::new("Panoramica").subtitle("Riepilogo degli elementi").action(Button::new("nuovo", "Nuovo elemento").primary().icon(IconName::Plus))
            .child(MetricRow::new().tiles([
                MetricTile::new("Elementi", Some(18.), "").into_any_element(),
                MetricTile::new("Da rivedere", Some(2.), "").into_any_element(),
                MetricTile::new("Latenza", None, "ms").into_any_element(),
            ]))
            .child(CardGrid::new().items(schede.map(|(nome, v)| Stack::new().child(SectionHeader::new(nome).eyebrow("Gruppo")).child(ProgressBar::new(v)))))
    }
}
// --- fine schermata
