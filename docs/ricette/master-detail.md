# Ricetta: master-detail (MasterDetail)

**Parti da**: `scripts/nuova-schermata.sh master-detail <app> <nome>` (lo scheletro compilato è più sotto, incluso dal file: non lo riscrivere).

**Quando**: elenco di cose (materie, fonti, sessioni) con il dettaglio della voce scelta; ricerca e frecce incluse; sotto `Shape::compact_below`
mostra una colonna alla volta. Scheletro compilato: `examples/catalogo.rs` (`Materie`, `master_detail()`); vetrina: `examples/vetrina/viste.rs`.

```rust
struct Materie { list: Entity<MasterDetail>, _sub: Subscription }

impl Materie {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let items = vec![
            ListItem::new("an1", "Analisi 1").subtitle("Limiti e derivate").trailing("82%", Tone::Ok).icon(IconName::BookOpen),
            ListItem::new("geo", "Geometria").trailing("—", Tone::Unknown),
        ];
        let detail = |it: &ListItem, _: &mut Window, _: &mut App| {
            SectionHeader::new(it.title.clone()).eyebrow("Materia").into_any_element()
        };
        let list = cx.new(|cx| MasterDetail::new("materie", items, Some("Cerca una materia"), detail, window, cx));
        let sub = cx.subscribe(&list, |_, _, ev: &MasterDetailEvent, _| {
            let MasterDetailEvent::Selected(id) = ev else { return };   // id della ListItem
        });
        Self { list, _sub: sub }
    }
}

impl Render for Materie {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Page::new("Materie").child(Frame::new().h(Extent::Units(120)).child(self.list.clone()))
    }
}
```

- Il dettaglio è una closure `Fn(&ListItem, &mut Window, &mut App) -> AnyElement`: costruiscilo con componenti (`SectionHeader`, `Card`, `DataView`...);
  se serve stato proprio, tieni un'entità nell'app e restituisci `entity.clone().into_any_element()`.
- **Elenco a colonne** (RQ-18): `MasterDetail::new(..).columns(vec![Column::text("Nome").grow(), Column::status("Stato").priority(2), ..])` e, su ogni `ListItem`, `.cells(vec![ListCell::text(..), ListCell::status("In linea", Tone::Ok), ListCell::number_unit(carico, "%")])` (una cella per colonna; pallino del tono con l'etichetta). Il valore non misurato è `None` (`ListCell::number(None)`: «—» in `fg3`, mai 0); `priority` bassa = la colonna si nasconde per prima.
- **Anelli senza misura**: `ProgressRing::maybe(None).tile_size(TileSize::Lg)` disegna «—» in `fg3` (CPU, memoria, disco non letti), non un anello a zero.
- Elenco che cambia: `list.update(cx, |l, cx| l.set_items(nuovi, cx))`; selezione da codice: `l.select("an1", cx)`.

**Scheletro** (`examples/scheletri/master_detail.rs`, compilato a ogni `verify.sh`; `scripts/nuova-schermata.sh master-detail <app> <nome>` lo copia in un'app: i dati finti sono le righe `// DATI:`).

<!-- scheletro: master_detail -->
```rust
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
```
<!-- /scheletro -->

**Errori tipici**
- Il contenitore senza altezza: il modulo riempie il genitore, dà `.h(px(..))` o `.flex_1()` al div che lo contiene.
- Id duplicati nelle `ListItem` (la selezione usa l'id).
- Da non fare: disegnare l'elenco con `div().children(..)` invece di `MasterDetail`: si perdono frecce, ricerca, vuoto e vista compatta.
- `ListItem::trailing` con tono inventato: valore non misurato = `Tone::Unknown` e testo «—».
