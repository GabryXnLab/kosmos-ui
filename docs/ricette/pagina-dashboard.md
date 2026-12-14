# Ricetta: pagina dashboard (Page + Dashboard + DashSection + MetricTile)

**Parti da**: `scripts/nuova-schermata.sh pagina-dashboard <app> <nome>` (lo scheletro compilato è più sotto, incluso dal file: non lo riscrivere).

**Quando**: schermata di sintesi (Oggi, Panoramica): hero, indicatori, grafici e liste in più regioni. Esempio compilato:
`examples/vetrina/dashboard.rs` (pagina «Dashboard» della vetrina, dati finti); riferimento visivo Athena: `docs/mockup/athena-v2/oggi.html`.

```rust
Page::new("Oggi").eyebrow("Giovedì 12 novembre").child(
    Dashboard::new("oggi")
        .hero(Row::new().child(Text::hero("Buon pomeriggio, Marco.")).child(ProgressRing::new(0.68)))
        .kpis([
            MetricTile::new("Ripassi dovuti", Some(14.), "stasera").icon(IconTile::new(IconName::Layers).series(0)).delta(Some(3.)).trend(serie),
            MetricTile::new("Serie", Some(12.), "giorni").icon(IconTile::new(IconName::Calendar).series(4)).caption("ultimi 14 giorni"),
            MetricTile::new("Studio in settimana", None, ""),            // ignoto → «—», mai 0
        ])
        .main([
            DashSection::new("Padronanza nel tempo").action(legenda).full().child(grafico),
            DashSection::new("Esercizi per materia").child(a),            // le non-full vanno a coppie
            DashSection::new("Fonti recenti").child(b),
        ])
        .aside([DashSection::new("Piano di oggi").action(Pill::new("2 di 4 fatte")).children(righe)]),
)
```

- **Colonne**: le sceglie il modulo dalla larghezza del **contenitore** (non della finestra): da `bp_xl` (960) tre colonne (sezioni a coppie + laterale
  accanto, 8+4), da `bp_md` (560) due (laterale sotto), sotto una. Nessun `flex`, `grid` o breakpoint a mano. La logica è `dashboard_plan` (pura).
- **Hero**: solo il contenuto; la card con aura e alone è del modulo. Un `Button` primario per vista, quindi uno solo nell'hero.
  Conto alla rovescia = `RadialBar` a due anelli (`Ring::new(nome, v, max).color(..).value_text("67%")`) + `.centre(..).centre_large()` +
  `.legend_beside_size(Extent::Units(36))`: il lato è un `Extent` (token, 144 px), perché `px` non è nel prelude (`legend_beside(Pixels)` resta per chi ha i px; `legend_below_size` per le card strette). Un anello solo è `ProgressRing::new(f).tile_size(TileSize::Lg)`.
- **Piano di oggi**: `Timeline::new(vec![TimelineDay::new(..).today(true).items([TimelineItem::new(id, titolo).time("09:00").minute(540).tint(0).done(true)])]).plain().no_day_headers()`
  in una `DashSection` laterale: voci a pallini su linea, la corrente in evidenza.
- **Grafico in una sezione**: `LineChart::new().series(..)` (o `AreaChart`; `Plot` per i dati grezzi) in una `DashSection::full()` con `.height(Extent::Units(60))` (240 px) sul grafico: senza altezza riempie il contenitore e si allunga oltre la pagina.
- **Riga con tessera icona**: `ListRow::new(id, titolo).leading(IconTile::new(IconName::X).series(i))` (`.icon(IconName)` è l'icona nuda, senza tessera).
- **Titolo già nel guscio**: `Page::new(titolo).headless()` non ripete l'intestazione (altrimenti titolo doppio); `.eyebrow(..)` solo se la pagina la disegna.
- **KPI**: `MetricTile` (`.icon`, `.delta`, `.trend`, `.bar`, `.caption`, `.slot(el)` per un elemento libero in fondo). Le colonne per riga seguono lo spazio e
  non lasciano una tile sola (4 KPI su 3 posti → 2 + 2); con 5 KPI l'ultima riga può restare corta.
- **Sezioni**: `DashSection` = card con intestazione (`.eyebrow`, `.action`) e corpo; `.full()` per un grafico largo. Niente `Card` dentro a una sezione.
- Il valore non disponibile è `None` (`—` in `fg3`), non `0`. Colori per serie con `IconTile::series(i)`, `Pill::series(i)`, mai `rgb(`.

**Scheletro** (`examples/scheletri/pagina_dashboard.rs`, compilato a ogni `verify.sh`; `scripts/nuova-schermata.sh pagina-dashboard <app> <nome>` lo copia in un'app: i dati finti sono le righe `// DATI:`).

<!-- scheletro: pagina_dashboard -->
```rust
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
```
<!-- /scheletro -->

**Errori tipici**
- `Page` dentro una sezione, o `Card::new()` attorno a una `DashSection` (ha già la sua card).
- Più `Dashboard` nella stessa vista con lo stesso `id`: la larghezza misurata è per id.
- `Grid`/`CardGrid` a mano al posto di `.main(..)`: perde l'adattamento 3/2/1 coerente fra le pagine.
- `CardGrid` o `MetricTile` dentro una `Card` senza `.level(Level::Raised)`: in chiaro bianco su bianco.
- `ProgressRing::new(0.72)` e `ProgressBar::new(Some(0.72))` vogliono una **frazione 0-1**.
- Contenuto dell'app dentro il modulo: `Dashboard` non conosce materie, piani o fonti; li passa l'app.
