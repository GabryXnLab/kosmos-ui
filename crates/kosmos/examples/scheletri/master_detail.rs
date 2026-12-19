use kosmos::prelude::*;

// --- schermata
pub struct Scheletro {
    elenco: Entity<MasterDetail>,
    _sub: Subscription,
}

impl Scheletro {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // DATI: gli elementi dell'elenco; id univoci. `cells` = le colonne: `ListCell::number(None)` è il valore non misurato («—» in fg3, mai 0)
        let riga = |id: &str, nome: &str, stato: (&str, Tone), carico: Option<f64>| {
            ListItem::new(id.to_string(), nome.to_string()).icon(IconName::Layers).cells(vec![
                ListCell::text(nome.to_string()),
                ListCell::status(stato.0.to_string(), stato.1),
                ListCell::number_unit(carico, "%"),
            ])
        };
        let items = vec![
            riga("alfa", "Elemento Alfa", ("In linea", Tone::Ok), Some(94.)),
            riga("beta", "Elemento Beta", ("Lento", Tone::Warn), Some(61.)),
            riga("gamma", "Elemento Gamma", ("In attesa di misura", Tone::Unknown), None),
        ];
        // le colonne: la prima `grow`, le altre a larghezza di default; `priority` bassa = si nasconde per prima se l'elenco si stringe
        let colonne = vec![Column::text("Nome").grow(), Column::status("Stato").priority(2), Column::number("Carico", 0).priority(1)];
        // il dettaglio della voce scelta: componenti, non stile
        let detail = |it: &ListItem, _: &mut Window, _: &mut App| {
            // anelli: `ProgressRing::maybe(None)` = non misurato («—» in fg3, mai uno zero finto)
            Stack::new().child(SectionHeader::new(it.title.clone()).eyebrow("Elemento")).child(MetricRow::new().tiles([
                MetricTile::new("Rendimento", None, "%").into_any_element(),
                MetricTile::new("Revisioni", Some(4.), "").into_any_element(),
            ])).child(Row::new().child(ProgressRing::new(0.72).tile_size(TileSize::Lg)).child(ProgressRing::maybe(None).tile_size(TileSize::Lg))).into_any_element()
        };
        // `.ratio` = quota iniziale dell'elenco (0,34 di default; più colonne servono, più va alzata: a 1440 px con 0,34 le colonne di priorità bassa spariscono); `.min(elenco, dettaglio)` i minimi in px
        let elenco = cx.new(|cx| MasterDetail::new("elementi", items, Some("Cerca un elemento"), detail, window, cx).columns(colonne).ratio(0.45));
        elenco.update(cx, |l, cx| l.select("alfa", cx));
        let _sub = cx.subscribe(&elenco, |_, _, ev: &MasterDetailEvent, _| {
            let MasterDetailEvent::Selected(_id) = ev else { return }; // la scelta, se l'app la deve ricordare
        });
        Self { elenco, _sub }
    }
}

impl Render for Scheletro {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // le azioni della pagina stanno in alto a destra: `.action(..)`, una per pulsante
        Page::new("Elementi").subtitle("Catalogo e dettaglio").action(Button::new("nuovo", "Nuovo").primary().icon(IconName::Plus)).child(Frame::new().h(Extent::Units(120)).child(self.elenco.clone()))
    }
}
// --- fine schermata
