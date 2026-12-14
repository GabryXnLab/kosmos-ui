use kosmos::prelude::*;

// --- schermata
pub struct Scheletro {
    andamento: Entity<LineChart>,
    conto: Entity<RadialBar>,
}

impl Scheletro {
    pub fn new(cx: &mut Context<Self>) -> Self {
        // DATI: la serie nel tempo; xs crescenti, NaN interrompe la linea
        let ys = [12., 15., 14., 19., 22., 21., 26.];
        let xs: Vec<f64> = (0..ys.len()).map(|i| i as f64).collect();
        let andamento = cx.new(|_| LineChart::new().height(Extent::Units(60)).series(vec![Series::new("Elementi attivi", xs, ys.to_vec())]));
        // DATI: conto alla rovescia, due anelli (tempo trascorso, avanzamento); `Ring::new(nome, valore, massimo)`
        let k = *Kosmos::get(cx);
        let conto = cx.new(|_| {
            RadialBar::new()
                .rings(vec![
                    Ring::new("Tempo trascorso", 67., 100.).color(k.palette().fg3).value_text("67%"),
                    Ring::new("Avanzamento", 72., 100.).color(k.palette().series(0)).value_text("72%"),
                ])
                .centre("27", "giorni")
                .centre_large()
                .legend_beside_size(Extent::Units(36)) // lato del disegno, da token: senza `px`
        });
        Self { andamento, conto }
    }
}

impl Render for Scheletro {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let hero = Row::new().items(Items::Center).justify(Justify::Between)
            .child(Stack::new().hug().child(Text::hero("Tutto sotto controllo")).child(Text::lead("18 elementi attivi su 3 gruppi")))
            .child(self.conto.clone());
        // DATI: gli indicatori (titolo, valore, unità); `None` = non misurato, si disegna «—»
        let kpis = [
            MetricTile::new("Elementi attivi", Some(18.), "unità").icon(IconTile::new(IconName::Layers).series(0)).delta(Some(3.)),
            MetricTile::new("Completamento", Some(72.), "%").icon(IconTile::new(IconName::Check).series(1)),
            MetricTile::new("Latenza media", None, "ms"),
        ];
        // DATI: il piano di oggi, voci a pallini sulla linea verticale (`minute` = minuti dalla mezzanotte, ordina le voci)
        let piano = Timeline::new(vec![TimelineDay::new("Oggi", "gio 12").today(true).items([
            TimelineItem::new("p1", "Verifica blocco A").time("09:00").minute(540).tint(0).done(true),
            TimelineItem::new("p2", "Allineamento indice").time("11:30").minute(690).tint(1),
        ])])
        .plain()
        .no_day_headers();
        // DATI: le voci della coda con il loro tono e la tessera icona
        let coda = [("Verifica blocco A", "ok", Tone::Ok), ("Allineamento indice", "da rivedere", Tone::Warn), ("Controllo finale", "—", Tone::Unknown)];
        // `headless()`: il guscio mostra già il titolo, la pagina parte dal contenuto (senza, il titolo si ripete)
        Page::new("Panoramica").headless().child(
            Dashboard::new("panoramica")
                .hero(hero)
                .kpis(kpis)
                .main([
                    DashSection::new("Andamento").full().child(self.andamento.clone()),
                    DashSection::new("Per gruppo").child(ProgressBar::new(Some(0.6))),
                    DashSection::new("Recenti").child(Text::new(TextVariant::Body, "Nessuna attività recente")),
                ])
                .aside([
                    DashSection::new("Piano di oggi").child(piano),
                    DashSection::new("In coda").action(Pill::new("1 di 3 fatta")).children(coda.map(|(titolo, esito, tono)| {
                        ListRow::new(titolo, titolo).leading(IconTile::new(IconName::Check).series(1)).trailing(Pill::new(esito).tone(tono))
                    })),
                ]),
        )
    }
}
// --- fine schermata
