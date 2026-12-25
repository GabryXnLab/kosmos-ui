# Kosmos · plot

Generato da `scripts/catalogo.py`: non modificarlo a mano. 246 simboli; indice in [INDICE.md](INDICE.md).

### `angle`

`kosmos::plot::chart::radar_geom::angle` · `crates/kosmos/src/plot/chart/radar_geom.rs`

Angolo dell'asse `i` di `n` (radianti, 0 = destra, y verso il basso): il primo punta in alto, poi in senso orario.

```rust
pub fn angle(i: usize, n: usize) -> f32 {
```

### `angle_of`

`kosmos::plot::chart::arcs::angle_of` · `crates/kosmos/src/plot/chart/arcs.rs`

Angolo orario dalle ore 12 di un punto a `(dx, dy)` dal centro (y verso il basso), in `[0, TAU)`.

```rust
pub fn angle_of(dx: f32, dy: f32) -> f32 {
```

### `ANIM_FRAMES`

`kosmos::plot::chart::net::state::ANIM_FRAMES` · `crates/kosmos/src/plot/chart/net/state.rs`

Fotogrammi dell'animazione fra due modi.

```rust
pub const ANIM_FRAMES: u32 = 24;
```

### `Arc`

`kosmos::plot::chart::round::Arc` · `crates/kosmos/src/plot/chart/round.rs`

Un arco da disegnare, in px dal centro.

```rust
pub struct Arc {
    pub slot: Option<usize>,
    pub color: Hsla,
    pub alpha: f32,
    pub r_in: f32,
    pub r_out: f32,
    pub span: (f32, f32),
    pub round: bool,
    pub fixed: bool,
}  // campi non pub omessi
```

### `Area`

`kosmos::plot::chart::Area` · `crates/kosmos/src/plot/chart/mod.rs`

```rust
pub struct Area;
```

### `AreaChart`

`kosmos::AreaChart` · `crates/kosmos/src/plot/chart/mod.rs`

Grafico ad aree con gradiente; asse y da zero.

```rust
pub type AreaChart = Chart<Area>;
```

### `arrow`

`kosmos::plot::paint::arrow` · `crates/kosmos/src/plot/paint.rs`

Freccia da `from` a `to` con la punta in `to`; sotto i 2 px non si disegna.

```rust
pub fn arrow(window: &mut Window, from: Point<Pixels>, to: Point<Pixels>, color: Hsla, width: f32) {
```

### `Band`

`kosmos::Band` · `crates/kosmos/src/plot/chart/band.rs`

Una serie con incertezza: `mid` è la linea, `lo` e `hi` i bordi (stessa lunghezza di `xs`, crescenti). Un NaN in uno dei quattro interrompe il tratto.

```rust
pub struct Band {
    pub name: SharedString,
    pub xs: Arcs,
    pub mid: Arcs,
    pub lo: Arcs,
    pub hi: Arcs,
    pub color: Option<Hsla>,
}  // campi non pub omessi
    pub fn new(name: impl Into<SharedString>, xs: impl Into<Arcs>, mid: impl Into<Arcs>, lo: impl Into<Arcs>, hi: impl Into<Arcs>) -> Self {
    // Banda simmetrica `mid ± half` (un'incertezza per punto).
    pub fn symmetric(name: impl Into<SharedString>, xs: impl Into<Arcs>, mid: impl Into<Arcs>, half: &[f64]) -> Self {
    pub fn color(mut self, c: Hsla) -> Self {
```

### `band_path`

`kosmos::plot::chart::paths::band_path` · `crates/kosmos/src/plot/chart/paths.rs`

Banda fra il bordo superiore `hi` e quello inferiore `lo` (stessa x per indice), chiusa: i due bordi seguono la stessa curva liscia o spezzata della linea centrale.

```rust
pub fn band_path(hi: &[(f32, f32)], lo: &[(f32, f32)], origin: Point<Pixels>, width: f32) -> Option<Path> {
```

### `band_runs`

`kosmos::plot::chart::band_geom::band_runs` · `crates/kosmos/src/plot/chart/band_geom.rs`

Tratti della banda. Un punto con x, centro o bordo non finito interrompe il tratto. Oltre due punti per colonna di pixel si riduce: per colonna la media del centro, il minimo di `lo` e il massimo di `hi`, quindi il costo dipende dalla larghezza e la banda non si restringe.

```rust
pub fn band_runs(xs: &[f64], mid: &[f64], lo: &[f64], hi: &[f64], x: &Scale, y: &Scale, columns: usize) -> Vec<BandRun> {
```

### `BandChart`

`kosmos::BandChart` · `crates/kosmos/src/plot/chart/band.rs`

Vista con stato: `cx.new(|_| BandChart::new().series(vec![Band::new(..)]))` in un contenitore di **altezza fissa**.

```rust
pub struct BandChart {
}  // campi non pub omessi
    pub fn new() -> Self {
    pub fn series(mut self, bands: Vec<Band>) -> Self {
    pub fn x_format(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
    // Formato dei valori sull'asse y e nella scheda.
    pub fn y_format(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
    // Intervallo fisso dell'asse y (es. 0..100) invece di quello dei dati.
    pub fn y_domain(mut self, lo: f64, hi: f64) -> Self {
    // Linea orizzontale tratteggiata (es. l'obiettivo dell'esame) col suo nome sopra; entra nel dominio dell'asse y.
    pub fn reference(mut self, value: f64, label: impl Into<SharedString>) -> Self {
    pub fn empty_state(mut self, title: impl Into<SharedString>, detail: impl Into<SharedString>, label: impl Into<SharedString>, on_action: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    // Mirino fisso sulla x più vicina a `x`.
    pub fn crosshair(mut self, x: f64) -> Self {
    pub fn set_series(&mut self, bands: Vec<Band>, cx: &mut Context<Self>) {
    pub fn toggle_series(&mut self, i: usize, cx: &mut Context<Self>) {
    pub fn hidden(&self) -> &[bool] {
```

### `BandRun`

`kosmos::plot::chart::band_geom::BandRun` · `crates/kosmos/src/plot/chart/band_geom.rs`

Un tratto continuo in pixel locali all'area: linea centrale e bordi, con la stessa x per ogni indice.

```rust
pub struct BandRun {
    pub mid: Vec<(f32, f32)>,
    pub hi: Vec<(f32, f32)>,
    pub lo: Vec<(f32, f32)>,
}  // campi non pub omessi
```

### `BarChart`

`kosmos::BarChart` · `crates/kosmos/src/plot/chart/bars.rs`

Barre: vista con stato come `AreaChart`, `cx.new(|_| BarChart::new().categories([..]).series(vec![Bars::new(..)]))` in un contenitore con **altezza fissa**. Affiancate di default; `.stacked()`, `.horizontal()`.

```rust
pub struct BarChart {
}  // campi non pub omessi
    pub fn new() -> Self {
    // Nomi delle categorie (giorni, materie) sull'asse delle categorie.
    pub fn categories(mut self, cats: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
    pub fn series(mut self, series: Vec<Bars>) -> Self {
    // Le serie si sovrappongono in un'unica barra per categoria.
    pub fn stacked(mut self) -> Self {
    // Barre orizzontali: categorie in verticale, valori in orizzontale.
    pub fn horizontal(mut self) -> Self {
    // Il valore (totale se impilate) in cima a ogni barra.
    pub fn value_labels(mut self) -> Self {
    // Come [`Self::value_labels`], ma il testo in cima a ogni barra lo dà il chiamante: `f(categoria, fine)` con `fine` il
    pub fn value_labels_with(mut self, f: impl Fn(usize, f64) -> String + 'static) -> Self {
    // Testo dei valori su asse, etichette e scheda.
    pub fn value_format(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
    // Intervallo fisso dell'asse dei valori invece di quello dei dati.
    pub fn value_domain(mut self, lo: f64, hi: f64) -> Self {
    // Linea tratteggiata a un valore (la media, un obiettivo) con il suo nome.
    pub fn reference(mut self, value: f64, name: impl Into<SharedString>) -> Self {
    // Tono della linea di riferimento e del suo nome (di default `Highlight`).
    pub fn reference_tone(mut self, t: Tone) -> Self {
    // Seconda riga sotto le etichette delle categorie (per esempio la data sotto l'iniziale del giorno); quella della
    pub fn sub_labels(mut self, subs: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
    // Un valore a zero mostra un segnaposto basso e tenue invece di niente.
    pub fn zero_stub(mut self) -> Self {
    // Evidenzia una categoria (oggi) con un fondo `raised`.
    pub fn highlight(mut self, cat: usize) -> Self {
    // Stato vuoto, mostrato quando non ci sono categorie o serie: titolo, spiegazione e un'azione.
    pub fn empty_state(mut self, title: impl Into<SharedString>, detail: impl Into<SharedString>, label: impl Into<SharedString>, on_action: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    pub fn set_series(&mut self, series: Vec<Bars>, cx: &mut Context<Self>) {
    pub fn toggle_series(&mut self, i: usize, cx: &mut Context<Self>) {
    pub fn hidden(&self) -> &[bool] {
```

### `Bars`

`kosmos::Bars` · `crates/kosmos/src/plot/chart/bars.rs`

Una serie di barre: un valore per categoria.

```rust
pub struct Bars {
    pub name: SharedString,
    pub values: Vec<f64>,
    pub color: Option<Hsla>,
}  // campi non pub omessi
    pub fn new(name: impl Into<SharedString>, values: impl Into<Vec<f64>>) -> Self {
    // Sostituisce la tinta presa da `Palette::series(i)`.
    pub fn color(mut self, c: Hsla) -> Self {
```

### `best_split`

`kosmos::plot::chart::radar_geom::best_split` · `crates/kosmos/src/plot/chart/radar_geom.rs`

Spezzatura in due righe con la riga più lunga più corta possibile: `(parole nella prima riga, larghezza della riga più lunga)`; `None` con meno di due parole. `words` = larghezza di ogni parola, `space` = larghezza dello spazio.

```rust
pub fn best_split(words: &[f32], space: f32) -> Option<(usize, f32)> {
```

### `border_width`

`kosmos::plot::chart::graph_geom::border_width` · `crates/kosmos/src/plot/chart/graph_geom.rs`

Spessore del bordo di un nodo: l'anello della selezione è il più marcato, poi il mouse sopra, poi il riposo.

```rust
pub fn border_width(hot: bool, picked: bool) -> f32 {
```

### `Built`

`kosmos::plot::chart::paths::Built` · `crates/kosmos/src/plot/chart/paths.rs`

Una serie pronta da disegnare: i path stanno in coordinate finestra, il fotogramma li clona e basta.

```rust
pub struct Built {
    pub index: usize,
    pub lines: Vec<Path>,
    pub fills: Vec<Path>,
    pub end: Option<Point<Pixels>>,
}  // campi non pub omessi
```

### `CalendarHeatmap`

`kosmos::CalendarHeatmap` · `crates/kosmos/src/plot/chart/heat.rs`

Vista con stato: `cx.new(|_| CalendarHeatmap::new().days(..))` in un contenitore di **altezza fissa**.

```rust
pub struct CalendarHeatmap {
}  // campi non pub omessi
    pub fn new() -> Self {
    // Un valore per data: `(anno, mese, giorno)` o `CalDate`. Una data inesistente si ignora, una ripetuta vale l'ultima; un NaN o un
    pub fn days<D: Into<Ymd>>(mut self, days: impl IntoIterator<Item = (D, f64)>) -> Self {
    // Intervallo mostrato (estremi inclusi); senza, dal primo all'ultimo giorno dei dati.
    pub fn range(mut self, from: impl Into<Ymd>, to: impl Into<Ymd>) -> Self {
    // Soglie dei livelli 2, 3 e 4 (sotto la prima il livello è 1, `0` o meno è il livello 0); senza, i quartili dei dati.
    pub fn levels(mut self, thresholds: [f64; 3]) -> Self {
    // Cerchia il giorno di oggi.
    pub fn highlight_today(mut self, today: Ymd) -> Self {
    // Formato del valore nella scheda (es. «1 h 30»).
    pub fn value_format(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
    // Cosa misura il valore, nella riga della scheda («Studio»).
    pub fn label(mut self, l: impl Into<SharedString>) -> Self {
    // La griglia riempie la larghezza e l'altezza ne segue (celle quadrate, lato non oltre 40 px): il contenitore non
    pub fn fit_width(mut self) -> Self {
    // Tinta dei livelli al posto dell'accento.
    pub fn tint(mut self, c: Hsla) -> Self {
    pub fn empty_state(mut self, title: impl Into<SharedString>, detail: impl Into<SharedString>, label: impl Into<SharedString>, on_action: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    pub fn set_days(&mut self, days: Vec<(Ymd, f64)>, cx: &mut Context<Self>) {
```

### `Camera`

`kosmos::plot::chart::net::camera::Camera` · `crates/kosmos/src/plot/chart/net/camera.rs`

```rust
pub struct Camera {
    pub zoom: f32,
    pub pan: [f32; 2],
}  // campi non pub omessi
    pub fn to_screen(&self, size: [f32; 2], w: [f32; 2]) -> [f32; 2] {
    pub fn to_world(&self, size: [f32; 2], s: [f32; 2]) -> [f32; 2] {
    // Zoom di `factor` tenendo fermo il punto del mondo sotto `at` (px locali).
    pub fn zoom_at(&mut self, size: [f32; 2], at: [f32; 2], factor: f32) {
    // Rettangolo del mondo visibile `(lo, hi)`.
    pub fn world_rect(&self, size: [f32; 2]) -> ([f32; 2], [f32; 2]) {
    // Inquadra tutti i punti con un margine di `margin` px; senza punti, la vista di partenza.
    pub fn fit(pos: &[[f32; 2]], size: [f32; 2], margin: f32) -> Self {
    // Come `fit` con margini diversi per asse: i nodi tengono l'etichetta a lato, che non deve uscire dal riquadro.
    pub fn fit_xy(pos: &[[f32; 2]], size: [f32; 2], margin: [f32; 2]) -> Self {
```

### `CENTRE_HOLE`

`kosmos::plot::chart::arcs::CENTRE_HOLE` · `crates/kosmos/src/plot/chart/arcs.rs`

Raggio del buco centrale che lascia posto al testo del centro.

```rust
pub const CENTRE_HOLE: f32 = 28.;
```

### `centre_hole`

`kosmos::plot::chart::arcs::centre_hole` · `crates/kosmos/src/plot/chart/arcs.rs`

Raggio del buco per un grafico di raggio disponibile `available`: 28 px nei grafici grandi, fino a 20 in quelli piccoli (il 40 % del raggio degli anelli), così il testo del centro resta anche con 4-5 anelli in poco spazio.

```rust
pub fn centre_hole(available: f32) -> f32 {
```

### `centroid`

`kosmos::plot::chart::arcs::centroid` · `crates/kosmos/src/plot/chart/arcs.rs`

Punto a metà dello spessore e a metà dell'arco: dove ancorare la scheda.

```rust
pub fn centroid(c: Pt, r_in: f32, r_out: f32, span: Span) -> Pt {
```

### `Chart`

`kosmos::Chart` · `crates/kosmos/src/plot/chart/mod.rs`

Vista con stato: si crea una volta (`cx.new(|_| AreaChart::new().series(..))`) e si mette come figlio di un contenitore con **altezza fissa**; `set_series` aggiorna i dati.

```rust
pub struct Chart<K: Kind> {
}  // campi non pub omessi
    pub fn new() -> Self {
    // Serie (`xs` crescenti, NaN = interruzione); la tinta è `Palette::series(i)` salvo `Series::color`.
    pub fn series(mut self, series: Vec<Series>) -> Self {
    // Testo di una tacca o di un valore dell'asse x (date, nomi): senza, numeri all'italiana.
    pub fn x_format(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
    // Asse x in secondi, tacche su ore e minuti.
    pub fn x_time(mut self) -> Self {
    // Fascia dove manca la misura (NaN).
    pub fn gaps(mut self) -> Self {
    // Come `x_format`, per l'asse y e per i valori della scheda.
    pub fn y_format(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
    // Intervallo fisso dell'asse y (es. 0..100 per le percentuali) invece di quello dei dati.
    pub fn y_domain(mut self, lo: f64, hi: f64) -> Self {
    // Passo imposto delle tacche dell'asse x (es. `14.` per tacche ogni due settimane con x in giorni).
    pub fn x_step(mut self, step: f64) -> Self {
    // Passo imposto delle tacche dell'asse y (es. `25.` con 0..100 dà 0, 25, 50, 75, 100).
    pub fn y_step(mut self, step: f64) -> Self {
    // A destra dell'ultimo punto di ogni serie visibile, il valore finale (`y_format`) nel colore della serie, in mono;
    pub fn end_labels(mut self) -> Self {
    // Etichetta in `accent` sull'estremo destro dell'asse X (per esempio «oggi»), sulla riga delle tacche.
    pub fn x_end_label(mut self, t: impl Into<SharedString>) -> Self {
    // Altezza da token (`Extent::Units(60)` = 240 px, uguale in ogni densità): senza, il grafico riempie il contenitore,
    pub fn height(mut self, h: impl Into<Extent>) -> Self {
    // Nasconde la legenda interna (cliccabile): il grafico usa tutta l'altezza e la legenda sta altrove, per esempio come
    pub fn show_legend(mut self, show: bool) -> Self {
    // Stato vuoto, mostrato quando nessuna serie ha punti: titolo, spiegazione e un'azione (`label`, `on_action`).
    pub fn empty_state(mut self, title: impl Into<SharedString>, detail: impl Into<SharedString>, label: impl Into<SharedString>, on_action: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    // Mirino fisso sulla x più vicina a `x` (un punto scelto dall'app; il passaggio del mouse lo sposta).
    pub fn crosshair(mut self, x: f64) -> Self {
    pub fn set_series(&mut self, series: Vec<Series>, cx: &mut Context<Self>) {
    // Accende o spegne una serie (la legenda lo fa con un clic).
    pub fn toggle_series(&mut self, i: usize, cx: &mut Context<Self>) {
    pub fn hidden(&self) -> &[bool] {
```

### `civil_from_days`

`kosmos::plot::chart::heat_geom::civil_from_days` · `crates/kosmos/src/plot/chart/heat_geom.rs`

Inverso di `days_from_civil`.

```rust
pub fn civil_from_days(z: i64) -> Ymd {
```

### `clear_of_line`

`kosmos::plot::chart::bars_geom::clear_of_line` · `crates/kosmos/src/plot/chart/bars_geom.rs`

Sposta lungo un asse l'etichetta `[start, start+len]` se la linea di riferimento a `line` la attraversa: verso la fine dell'asse (`after`, oltre la linea) o verso l'inizio (prima della linea), con `pad` di respiro.

```rust
pub fn clear_of_line(start: f32, len: f32, line: f32, after: bool, pad: f32) -> f32 {
```

### `collapse`

`kosmos::plot::chart::net::group::collapse` · `crates/kosmos/src/plot/chart/net/group.rs`

Sostituisce i gruppi `collapsed` (con almeno un membro) con i loro super-nodi. `names` dà il nome del gruppo.

```rust
pub fn collapse(nodes: &[NetNode], edges: &[NetEdge], collapsed: &BTreeSet<u32>, names: &HashMap<u32, SharedString>) -> Derived {
```

### `contains`

`kosmos::plot::chart::net::minimap::contains` · `crates/kosmos/src/plot/chart/net/minimap.rs`

```rust
pub fn contains(r: &[f32; 4], p: [f32; 2]) -> bool {
```

### `crossings`

`kosmos::plot::chart::graph_geom::crossings` · `crates/kosmos/src/plot/chart/graph_geom.rs`

Incroci fra archi di livelli consecutivi (indicatore di qualità dell'ordine; nei test).

```rust
pub fn crossings(l: &Layout) -> usize {
```

### `Curve`

`kosmos::plot::chart::graph_geom::Curve` · `crates/kosmos/src/plot/chart/graph_geom.rs`

Arco già in pixel: spezzata del corpo e triangolo della punta.

```rust
pub struct Curve {
    pub from: usize,
    pub to: usize,
    pub pts: Vec<(f32, f32)>,
    pub head: [(f32, f32); 3],
}  // campi non pub omessi
```

### `dash_polyline`

`kosmos::plot::paint::dash_polyline` · `crates/kosmos/src/plot/paint.rs`

Spezza una spezzata in trattini alternati (`dash` acceso, `gap` spento); il motivo prosegue attraverso i vertici. Ogni trattino è una spezzata di almeno due punti.

```rust
pub fn dash_polyline(pts: &[(f32, f32)], dash: f32, gap: f32) -> Vec<Vec<(f32, f32)>> {
```

### `days_from_civil`

`kosmos::plot::chart::heat_geom::days_from_civil` · `crates/kosmos/src/plot/chart/heat_geom.rs`

Giorni dal 1970-01-01 (algoritmo di Howard Hinnant, calendario gregoriano proletticco).

```rust
pub fn days_from_civil((y, m, d): Ymd) -> i64 {
```

### `decimate_minmax`

`kosmos::decimate_minmax` · `crates/kosmos/src/plot/decimate.rs`

Riduce `xs`/`ys` (xs crescenti) a ≤ 2·`columns` punti dentro `x_range`: per ogni colonna di pixel il minimo e il massimo, in ordine di indice, così i picchi restano. I punti appena fuori dall'intervallo si tengono (la linea esce dal bordo); un NaN in `ys` diventa un'interruzione `(x, NaN)`. Con pochi punti li restituisce tutti.

```rust
pub fn decimate_minmax(xs: &[f64], ys: &[f64], x_range: Range, columns: usize) -> Vec<(f64, f64)> {
```

### `DEFAULT_RADIUS`

`kosmos::plot::chart::net::model::DEFAULT_RADIUS` · `crates/kosmos/src/plot/chart/net/model.rs`

Raggio di un nodo che non lo specifica (px alla scala 1).

```rust
pub const DEFAULT_RADIUS: f32 = 7.;
```

### `DENSE_NODES`

`kosmos::plot::chart::net::lod::DENSE_NODES` · `crates/kosmos/src/plot/chart/net/lod.rs`

Oltre questi nodi in vista gli archi si limitano a quelli dei nodi più pesanti.

```rust
pub const DENSE_NODES: usize = 3_000;
```

### `Derived`

`kosmos::plot::chart::net::group::Derived` · `crates/kosmos/src/plot/chart/net/group.rs`

Il grafo da mostrare: nodi e archi con i gruppi chiusi sostituiti.

```rust
pub struct Derived {
    pub nodes: Vec<NetNode>,
    pub edges: Vec<NetEdge>,
    pub sup: Vec<bool>,
    pub counts: Vec<u32>,
}  // campi non pub omessi
```

### `Donut`

`kosmos::Donut` · `crates/kosmos/src/plot/chart/rounds.rs`

Ciambella: parti di un tutto, con un testo al centro.

```rust
pub type Donut = Round<DonutData>;
```

### `DonutData`

`kosmos::plot::chart::rounds::DonutData` · `crates/kosmos/src/plot/chart/rounds.rs`

```rust
pub struct DonutData {
}  // campi non pub omessi
```

### `dot`

`kosmos::plot::paint::dot` · `crates/kosmos/src/plot/paint.rs`

Punto pieno (quadratino) centrato in `at`.

```rust
pub fn dot(window: &mut Window, at: Point<Pixels>, side: f32, color: Hsla) {
```

### `DOT_PX`

`kosmos::plot::chart::net::lod::DOT_PX` · `crates/kosmos/src/plot/chart/net/lod.rs`

Raggio apparente sotto il quale un nodo è un puntino (niente bordo, anello o forma).

```rust
pub const DOT_PX: f32 = 2.2;
```

### `Drawn`

`kosmos::plot::chart::net::scene::Drawn` · `crates/kosmos/src/plot/chart/net/scene.rs`

```rust
pub struct Drawn {
    pub i: u32,
    pub at: [f32; 2],
    pub r: f32,
    pub role: Role,
}  // campi non pub omessi
```

### `EdgeSpec`

`kosmos::plot::chart::net::EdgeSpec` · `crates/kosmos/src/plot/chart/net/layout.rs`

Un arco per la geometria: indici dei nodi, lunghezza a riposo (per stile e peso, la sceglie la vista) e rigidità.

```rust
pub struct EdgeSpec {
    pub from: u32,
    pub to: u32,
    pub rest: f32,
    pub strength: f32,
}  // campi non pub omessi
```

### `END_GAP`

`kosmos::plot::chart::ends_geom::END_GAP` · `crates/kosmos/src/plot/chart/ends_geom.rs`

Spazio fra l'ultimo punto e l'etichetta.

```rust
pub const END_GAP: f32 = 10.;
```

### `endpoint`

`kosmos::plot::paint::endpoint` · `crates/kosmos/src/plot/paint.rs`

Estremo di un intervallo sulla retta reale: pieno se incluso, vuoto se escluso (colore d'accento).

```rust
pub fn endpoint(side: f32, filled: bool, cx: &App) -> Div {
```

### `extent`

`kosmos::plot::chart::geom::extent` · `crates/kosmos/src/plot/chart/geom.rs`

Estremi dei valori finiti di una serie di coordinate, `None` se non ce n'è nessuno.

```rust
pub fn extent(values: impl Iterator<Item = f64>) -> Option<Range> {
```

### `fill_path`

`kosmos::plot::chart::paths::fill_path` · `crates/kosmos/src/plot/chart/paths.rs`

Area fra la linea e `baseline` (y locale), chiusa con due lati verticali.

```rust
pub fn fill_path(run: &[(f32, f32)], origin: Point<Pixels>, width: f32, baseline: f32) -> Option<Path> {
```

### `fill_polygon`

`kosmos::plot::paint::fill_polygon` · `crates/kosmos/src/plot/paint.rs`

Poligono pieno (convesso o no) di colore dato.

```rust
pub fn fill_polygon(window: &mut Window, pts: &[Point<Pixels>], color: Hsla) {
```

### `fit_radius`

`kosmos::plot::chart::radar_geom::fit_radius` · `crates/kosmos/src/plot/chart/radar_geom.rs`

Raggio del bordo: il più grande con cui ogni etichetta sta in `w × h` accanto al suo vertice, su una riga o su due. `labels[i]` = `(larghezza su una riga, larghezza su due)` dell'asse `i`, uguali se non si spezza. Mai sotto `MIN_RADIUS_SHARE` della metà del lato corto né sotto la riserva di un quinto della larghezza per lato (lì le etichette si accorciano con «…»), a meno che non entri nemmeno una riga sopra e sotto.

```rust
pub fn fit_radius(w: f32, h: f32, gap: f32, line_h: f32, labels: &[(f32, f32)]) -> f32 {
```

### `fit_ranges`

`kosmos::fit_ranges` · `crates/kosmos/src/plot/decimate.rs`

Estremi dei dati finiti delle serie visibili: `(x, y)`, con `pad_y` come frazione dell'altezza. `None` se non c'è alcun punto.

```rust
pub fn fit_ranges(series: &[Series], hidden: &[bool], pad_y: f64) -> Option<(Range, Range)> {
```

### `Flow`

`kosmos::plot::chart::net::rate::Flow` · `crates/kosmos/src/plot/chart/net/rate.rs`

Impulsi in viaggio su un arco di `NetGraph`: quanti e, se la velocità viene da una misura, quanto corrono.

```rust
pub struct Flow {
    pub link: u32,
    pub pulses: usize,
    pub speed: Option<f32>,
}  // campi non pub omessi
    // Il flusso che un arco chiede: nessuno se è «giù», o se la misura è ignota o senza traffico.
    pub fn of(link: u32, e: &super::model::NetEdge) -> Option<Self> {
```

### `ForceLayout`

`kosmos::plot::chart::net::ForceLayout` · `crates/kosmos/src/plot/chart/net/layout.rs`

Stato della disposizione: si crea una volta per insieme di nodi e archi, poi `settle` (o `step` per fotogrammi intermedi fuori dal thread dell'interfaccia).

```rust
pub struct ForceLayout {
}  // campi non pub omessi
    // Partenza deterministica (`seed.rs`). Se almeno un nodo ha `pos` la disposizione è incrementale.
    pub fn new(nodes: &[NodeSpec], edges: &[EdgeSpec]) -> Self {
    pub fn with_params(nodes: &[NodeSpec], edges: &[EdgeSpec], params: Params) -> Self {
    pub fn positions(&self) -> &[[f32; 2]] {
    pub fn is_incremental(&self) -> bool {
    // Passi massimi del modo corrente (a freddo o incrementale).
    pub fn max_steps(&self) -> u32 {
    // Fissa il nodo `i` in `p` (trascinamento): tutti gli altri prendono come ancora la posizione attuale e la
    pub fn pin(&mut self, i: usize, p: [f32; 2]) {
    // Un passo; restituisce lo spostamento quadratico medio (energia), 0 se non c'è nulla da muovere.
    pub fn step(&mut self) -> f32 {
    // Al più `budget` passi (la vista li spende fotogramma per fotogramma, senza bloccare l'interfaccia): alla soglia
    pub fn advance(&mut self, budget: u32) -> bool {
    // Passi fino alla soglia d'energia o al massimo del modo, poi `resolve_overlaps`. Restituisce i passi fatti.
    pub fn settle(&mut self) -> u32 {
    // Separa le coppie sovrapposte (bordi più vicini di `gap`) spostandole lungo la congiungente; un fissato non si
    pub fn resolve_overlaps(&mut self) -> bool {
```

### `Form`

`kosmos::plot::chart::round::Form` · `crates/kosmos/src/plot/chart/round.rs`

Cosa distingue un grafico ad archi dall'altro: la forma dei dati e come diventano archi.

```rust
pub trait Form: 'static {
```

### `format_tick`

`kosmos::format_tick` · `crates/kosmos/src/plot/ticks.rs`

Testo di una tacca: tante cifre decimali quante il passo ne chiede, mai `-0`; esponenziale agli estremi.

```rust
pub fn format_tick(v: f64, step: f64) -> String {
```

### `format_tick_in`

`kosmos::format_tick_in` · `crates/kosmos/src/plot/ticks.rs`

[`format_tick`] col separatore decimale `decimal` (`Labels.decimal`).

```rust
pub fn format_tick_in(v: f64, step: f64, decimal: char) -> String {
```

### `fraction`

`kosmos::plot::chart::radar_geom::fraction` · `crates/kosmos/src/plot/chart/radar_geom.rs`

`v` su `max` fra 0 e 1; un valore ignoto o un massimo non positivo valgono 0.

```rust
pub fn fraction(v: f64, max: f64) -> f32 {
```

### `fraction_span`

`kosmos::plot::chart::arcs::fraction_span` · `crates/kosmos/src/plot/chart/arcs.rs`

Arco che copre la frazione `frac` (0..1, limitata) di un arco di ampiezza `sweep` che parte da `start`.

```rust
pub fn fraction_span(start: f32, sweep: f32, frac: f64) -> Span {
```

### `Frame`

`kosmos::plot::chart::graph_geom::Frame` · `crates/kosmos/src/plot/chart/graph_geom.rs`

Posizioni in pixel per una data larghezza.

```rust
pub struct Frame {
    pub height: f32,
    pub label_lines: usize,
    pub nodes: Vec<Rect>,
    pub curves: Vec<Curve>,
}  // campi non pub omessi
```

### `frame`

`kosmos::plot::chart::graph_geom::frame` · `crates/kosmos/src/plot/chart/graph_geom.rs`

Rettangoli e curve per un disegno largo `width` px. I nodi occupano la larghezza `NODE_W_MIN..=NODE_W_MAX` che i livelli permettono; lo spazio che avanza allarga i vuoti fra un livello e l'altro. Dentro un livello i nodi si distribuiscono su tutta l'altezza.

```rust
pub fn frame(l: &Layout, width: f32) -> Frame {
```

### `frame_with`

`kosmos::plot::chart::graph_geom::frame_with` · `crates/kosmos/src/plot/chart/graph_geom.rs`

Come `frame`, con la larghezza massima del nodo `pref` (`preferred_node_w`) invece di `NODE_W_MAX`; `longest` = caratteri dell'etichetta più lunga, da cui le righe d'etichetta e l'altezza dei nodi.

```rust
pub fn frame_with(l: &Layout, width: f32, pref: f32, longest: usize) -> Frame {
```

### `GAP_MIN`

`kosmos::plot::chart::graph_geom::GAP_MIN` · `crates/kosmos/src/plot/chart/graph_geom.rs`

```rust
pub const GAP_MIN: f32 = 16.;
```

### `Gauge`

`kosmos::Gauge` · `crates/kosmos/src/plot/chart/rounds.rs`

Quadrante a 270° con il valore al centro: `Gauge::new(72.).range(0., 100.).caption("Padronanza")`.

```rust
pub type Gauge = Round<GaugeData>;
```

### `GAUGE_START`

`kosmos::plot::chart::arcs::GAUGE_START` · `crates/kosmos/src/plot/chart/arcs.rs`

Partenza e ampiezza del quadrante a 270° del `Gauge`: da ore 7:30 a ore 4:30, aperto in basso.

```rust
pub const GAUGE_START: f32 = 0.625 * TAU;
```

### `GAUGE_SWEEP`

`kosmos::plot::chart::arcs::GAUGE_SWEEP` · `crates/kosmos/src/plot/chart/arcs.rs`

```rust
pub const GAUGE_SWEEP: f32 = 0.75 * TAU;
```

### `GaugeData`

`kosmos::plot::chart::rounds::GaugeData` · `crates/kosmos/src/plot/chart/rounds.rs`

```rust
pub struct GaugeData {
}  // campi non pub omessi
```

### `Geo`

`kosmos::plot::chart::net::modes::Geo` · `crates/kosmos/src/plot/chart/net/modes.rs`

Ciò che le geometrie sanno del grafo: un indice per nodo.

```rust
pub struct Geo<'a> {
    pub keys: &'a [u64],
    pub radius: &'a [f32],
    pub dates: &'a [Option<f32>],
    pub links: &'a [(u32, u32)],
    pub levels: &'a [Option<u32>],
    pub groups: &'a [u32],
}  // campi non pub omessi
```

### `GOLDEN_ANGLE`

`kosmos::plot::chart::net::GOLDEN_ANGLE` · `crates/kosmos/src/plot/chart/net/layout.rs`

Angolo aureo (rad): direzioni ben distribuite senza numeri casuali.

```rust
pub const GOLDEN_ANGLE: f32 = 2.399_963_2;
```

### `GraphEdge`

`kosmos::GraphEdge` · `crates/kosmos/src/plot/chart/graph.rs`

Arco orientato dal nodo `from` al nodo `to` (per id). Un id che non esiste, un arco su se stesso e i doppioni si ignorano.

```rust
pub struct GraphEdge {
}  // campi non pub omessi
    pub fn new(from: impl Into<SharedString>, to: impl Into<SharedString>) -> Self {
```

### `GraphMap`

`kosmos::GraphMap` · `crates/kosmos/src/plot/chart/graph.rs`

Vista con stato: `cx.new(|_| GraphMap::new().nodes(..).edges(..))`; l'altezza la decide il grafo, la larghezza il contenitore (sotto `min_width` scorre in orizzontale).

```rust
pub struct GraphMap {
}  // campi non pub omessi
    pub fn new() -> Self {
    pub fn nodes(mut self, nodes: Vec<GraphNode>) -> Self {
    pub fn edges(mut self, edges: Vec<GraphEdge>) -> Self {
    // Nodo evidenziato come selezione corrente (la decide il chiamante, di solito in risposta a `GraphMapEvent::Select`).
    pub fn selected(mut self, id: impl Into<SharedString>) -> Self {
    // Formato dell'avanzamento nel nodo (default: percentuale intera, «86%»).
    pub fn value_format(mut self, f: impl Fn(f32) -> String + 'static) -> Self {
    // Larghezza sotto la quale il grafo non si stringe e scorre in orizzontale (default 620 px).
    pub fn min_height(mut self, h: f32) -> Self {
    pub fn min_width(mut self, w: f32) -> Self {
    pub fn empty_state(mut self, title: impl Into<SharedString>, detail: impl Into<SharedString>, label: impl Into<SharedString>, on_action: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    pub fn set_graph(&mut self, nodes: Vec<GraphNode>, edges: Vec<GraphEdge>, cx: &mut Context<Self>) {
    pub fn set_selected(&mut self, id: Option<SharedString>, cx: &mut Context<Self>) {
```

### `GraphMapEvent`

`kosmos::GraphMapEvent` · `crates/kosmos/src/plot/chart/graph.rs`

Un clic su un nodo emette il suo id.

```rust
pub enum GraphMapEvent {
    Select(SharedString),
}
```

### `GraphNode`

`kosmos::GraphNode` · `crates/kosmos/src/plot/chart/graph.rs`

Nodo: `id` univoco, etichetta, avanzamento 0..1 (`None` = ignoto), tono e un sottotitolo facoltativo.

```rust
pub struct GraphNode {
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
    // Avanzamento 0..1 (barra e percentuale); senza, il nodo è ignoto: bordo tratteggiato, nessun riempimento e «—».
    pub fn value(mut self, v: impl Into<Option<f32>>) -> Self {
    pub fn tone(mut self, t: Tone) -> Self {
    // Riga tenue sotto l'etichetta del nodo ignoto e nella scheda al passaggio di tutti.
    pub fn subtitle(mut self, s: impl Into<SharedString>) -> Self {
    // Targhetta breve (es. «DA STUDIARE») sopra il bordo superiore del nodo, a bordo tratteggiato.
    pub fn flag(mut self, text: impl Into<SharedString>) -> Self {
```

### `Grid`

`kosmos::plot::chart::heat_geom::Grid` · `crates/kosmos/src/plot/chart/heat_geom.rs`

Griglia a colonne = settimane (da lunedì), righe = giorni lun-dom, dal primo all'ultimo giorno incluso.

```rust
pub struct Grid {
    pub start: i64,
    pub first: i64,
    pub last: i64,
    pub weeks: usize,
}  // campi non pub omessi
    pub fn new(first: i64, last: i64) -> Option<Grid> {
    // Colonna e riga di un giorno dell'intervallo.
    pub fn cell(&self, day: i64) -> Option<(usize, usize)> {
    // Il giorno di una cella, `None` se cade fuori dall'intervallo (i giorni prima del primo e dopo l'ultimo).
    pub fn day_at(&self, col: usize, row: usize) -> Option<i64> {
    // Etichette dei mesi `(colonna, mese 1-12)`: sulla colonna in cui cade il giorno 1, con almeno `MIN_GAP`
    pub fn month_labels(&self) -> Vec<(usize, u32)> {
```

### `group_center`

`kosmos::plot::chart::net::group_center` · `crates/kosmos/src/plot/chart/net/seed.rs`

Centro del gruppo `g` su una spirale aurea attorno all'origine (il gruppo 0 al centro).

```rust
pub fn group_center(g: u32) -> [f32; 2] {
```

### `grow`

`kosmos::plot::chart::bars_geom::grow` · `crates/kosmos/src/plot/chart/bars_geom.rs`

Il rettangolo con l'estensione sull'asse dei valori scalata di `k` (0..1) attorno allo zero (`zero_px`): l'ingresso fa crescere le barre dalla linea di base senza ricostruire nulla.

```rust
pub fn grow(r: Rect, vertical: bool, zero_px: f32, k: f32) -> Rect {
```

### `H`

`kosmos::plot::chart::net::minimap::H` · `crates/kosmos/src/plot/chart/net/minimap.rs`

```rust
pub const H: f32 = 104.;
```

### `hatch_lines`

`kosmos::hatch_lines` · `crates/kosmos/src/plot/state_timeline.rs`

Tratti del tratteggio a 45° (dal basso a sinistra all'alto a destra) che attraversano il rettangolo `(x, y, larghezza, altezza)`, già tagliati ai bordi: `((x0, y0), (x1, y1))`, un tratto ogni `step` px in orizzontale.

```rust
pub fn hatch_lines(x: f32, y: f32, w: f32, h: f32, step: f32) -> Vec<((f32, f32), (f32, f32))> {
```

### `heat_cells`

`kosmos::heat_cells` · `crates/kosmos/src/plot/heatmap.rs`

Celle di una riga di `cols` colonne larga `width` px: `(x, larghezza, opacità)` dal bordo sinistro, `None` = ignoto (anche un valore non finito e le colonne oltre la fine di `values`, così le righe corte restano allineate).

```rust
pub fn heat_cells(values: &[Option<f32>], cols: usize, width: f32) -> Vec<(f32, f32, Option<f32>)> {
```

### `Heatmap`

`kosmos::Heatmap` · `crates/kosmos/src/plot/heatmap.rs`

Mappa di calore: `Heatmap::new([HeatRow::new("lun", [Some(0.2), None, Some(0.9)])])` `.ticks([(0., "00"), (0.5, "12"), (1., "24")])`. Colonne = la riga più lunga. Altezza = righe × (cella + 2 px) (+ 16 con le tacche): niente altezza fissa attorno.

```rust
pub struct Heatmap {
}  // campi non pub omessi
    pub fn new(rows: impl IntoIterator<Item = HeatRow>) -> Self {
    // Tacche dell'asse x sotto le righe: `(frazione 0-1 della larghezza, testo)`; 0 a sinistra, 1 a destra, le altre
    pub fn ticks<S: Into<SharedString>>(mut self, ticks: impl IntoIterator<Item = (f32, S)>) -> Self {
    // Larghezza della colonna delle etichette (92 px di base); `px(0.)` la toglie.
    pub fn label_width(mut self, w: Pixels) -> Self {
    // Altezza di una cella (18 px di base; 14 per una mappa compatta come 7 giorni × 24 ore).
    pub fn cell_height(mut self, h: Pixels) -> Self {
    // Colore pieno delle celle, da un token (`palette.series(1)`); di base l'accento del preset.
    pub fn color(mut self, c: Hsla) -> Self {
```

### `HeatRow`

`kosmos::HeatRow` · `crates/kosmos/src/plot/heatmap.rs`

Riga della mappa: etichetta e un valore per colonna, 0-1 (fuori intervallo si taglia), `None` = ignoto.

```rust
pub struct HeatRow {
}  // campi non pub omessi
    pub fn new(label: impl Into<SharedString>, values: impl IntoIterator<Item = Option<f32>>) -> Self {
```

### `height_for`

`kosmos::plot::chart::graph_geom::height_for` · `crates/kosmos/src/plot/chart/graph_geom.rs`

Altezza del disegno con `lines` righe d'etichetta: ogni riga oltre la prima alza nodo e passo di `LINE_H`.

```rust
pub fn height_for(l: &Layout, lines: usize) -> f32 {
```

### `HIST_GAP`

`kosmos::plot::chart::bars_geom::HIST_GAP` · `crates/kosmos/src/plot/chart/bars_geom.rs`

Fessura fra due classi contigue di un istogramma.

```rust
pub const HIST_GAP: f32 = 1.;
```

### `histogram_layout`

`kosmos::plot::chart::bars_geom::histogram_layout` · `crates/kosmos/src/plot/chart/bars_geom.rs`

Come [`layout`] ma per un istogramma: le barre riempiono il passo lasciando solo `HIST_GAP` px fra una classe e l'altra, senza tetto di larghezza; le serie affiancate si dividono la classe senza fessura.

```rust
pub fn histogram_layout(extent: f32, cats: usize, slots: usize) -> Layout {
```

### `id_hash`

`kosmos::plot::chart::net::id_hash` · `crates/kosmos/src/plot/chart/net/seed.rs`

Hash FNV-1a a 64 bit dell'id: stabile fra esecuzioni e piattaforme (non usa il `Hasher` della libreria standard, che non garantisce stabilità).

```rust
pub fn id_hash(id: &str) -> u64 {
```

### `Interval`

`kosmos::Interval` · `crates/kosmos/src/plot/number_line.rs`

Un intervallo della retta: `None` come estremo = illimitato (freccia). Un punto isolato è `Interval::point(x)`.

```rust
pub struct Interval {
    pub from: Option<f64>,
    pub to: Option<f64>,
    pub closed_from: bool,
    pub closed_to: bool,
}  // campi non pub omessi
    pub fn new(from: Option<f64>, to: Option<f64>, closed_from: bool, closed_to: bool) -> Self {
    // `[a , b]`.
    pub fn closed(a: f64, b: f64) -> Self {
    // `(a , b)`.
    pub fn open(a: f64, b: f64) -> Self {
    // `(−∞ , b)` o `(−∞ , b]` se `closed`.
    pub fn below(b: f64, closed: bool) -> Self {
    // `(a , +∞)` o `[a , +∞)` se `closed`.
    pub fn above(a: f64, closed: bool) -> Self {
    // Il punto isolato `{x}`.
    pub fn point(x: f64) -> Self {
    // Tutta la retta.
    pub fn all() -> Self {
```

### `is_valid`

`kosmos::plot::chart::heat_geom::is_valid` · `crates/kosmos/src/plot/chart/heat_geom.rs`

La data esiste nel calendario (30 febbraio e 31 aprile no, il 29 febbraio solo negli anni bisestili).

```rust
pub fn is_valid(date: Ymd) -> bool {
```

### `Kind`

`kosmos::plot::chart::Kind` · `crates/kosmos/src/plot/chart/mod.rs`

Varianti del grafico: con o senza area sotto la linea.

```rust
pub trait Kind: 'static {
```

### `label`

`kosmos::plot::paint::label` · `crates/kosmos/src/plot/paint.rs`

Testo di una riga con l'angolo in alto a sinistra in `origin`; `right` lo allinea a destra di `origin`.

```rust
pub fn label(window: &mut Window, cx: &mut App, text: &str, origin: Point<Pixels>, size: Pixels, color: Hsla, right: bool) {
```

### `label_lines`

`kosmos::plot::chart::graph_geom::label_lines` · `crates/kosmos/src/plot/chart/graph_geom.rs`

Righe che servono a un'etichetta di `chars` caratteri in un nodo largo `node_w` (stima per carattere come `preferred_node_w`): una se ci sta, altrimenti due (`MAX_LABEL_LINES`; oltre, ellissi).

```rust
pub fn label_lines(chars: usize, node_w: f32) -> usize {
```

### `LABEL_PX`

`kosmos::plot::chart::net::lod::LABEL_PX` · `crates/kosmos/src/plot/chart/net/lod.rs`

Raggio apparente (px) da cui un nodo ha sempre l'etichetta; sotto, solo i più pesanti e il vicinato del mouse.

```rust
pub const LABEL_PX: f32 = 9.;
```

### `label_room`

`kosmos::plot::chart::radar_geom::label_room` · `crates/kosmos/src/plot/chart/radar_geom.rs`

Larghezza che resta a disposizione dell'etichetta dell'asse `i` dentro `[x0, x1]`, con il vertice a `r + gap` dal centro `c`: a destra dal vertice al bordo, a sinistra dal bordo al vertice, al centro il doppio del lato più stretto.

```rust
pub fn label_room(c: Pt, r: f32, gap: f32, i: usize, n: usize, x0: f32, x1: f32) -> f32 {
```

### `label_side`

`kosmos::plot::chart::radar_geom::label_side` · `crates/kosmos/src/plot/chart/radar_geom.rs`

```rust
pub fn label_side(i: usize, n: usize) -> Side {
```

### `label_step`

`kosmos::plot::chart::bars_geom::label_step` · `crates/kosmos/src/plot/chart/bars_geom.rs`

Una etichetta ogni quante categorie perché, larghe `longest` px e separate da `gap`, non si tocchino: la prima c'è sempre.

```rust
pub fn label_step(longest: f32, gap: f32, pitch: f32) -> usize {
```

### `layered`

`kosmos::plot::chart::net::modes::layered` · `crates/kosmos/src/plot/chart/net/modes.rs`

Livelli: x = livello di `graph_geom::layout` (gli archi vanno da sinistra a destra), y = posto nel livello, centrato.

```rust
pub fn layered(g: &Geo) -> Vec<[f32; 2]> {
```

### `Layout`

`kosmos::plot::chart::graph_geom::Layout` · `crates/kosmos/src/plot/chart/graph_geom.rs`

Rango, posto nel livello e archi normalizzati.

```rust
pub struct Layout {
    pub rank: Vec<usize>,
    pub slot: Vec<usize>,
    pub per_rank: Vec<usize>,
    pub edges: Vec<(usize, usize)>,
    pub via: Vec<Vec<(usize, usize)>>,
}  // campi non pub omessi
    pub fn ranks(&self) -> usize {
    // Altezza del disegno: il livello più popoloso decide.
    pub fn height(&self) -> f32 {
    // Larghezza sotto la quale il grafo scorre: quella data, ma non meno di quanto servono i livelli.
    pub fn min_width(&self, floor: f32) -> f32 {
```

### `layout`

`kosmos::plot::chart::graph_geom::layout` · `crates/kosmos/src/plot/chart/graph_geom.rs`

Disposizione di `n` nodi con gli archi `(da, a)` (un indice per nodo).  Un arco che salta dei livelli passa per un nodo virtuale in ognuno: partecipa all'ordine come un nodo vero (così non attraversa i nodi veri) e `Layout::via` ne ricorda il posto.

```rust
pub fn layout(n: usize, edges: &[(usize, usize)]) -> Layout {
```

### `Layout`

`kosmos::plot::chart::bars_geom::Layout` · `crates/kosmos/src/plot/chart/bars_geom.rs`

Passo fra due categorie e larghezza di una barra, in pixel, lungo l'asse delle categorie.

```rust
pub struct Layout {
    pub pitch: f32,
    pub bar: f32,
    pub gap: f32,
    pub slots: usize,
}  // campi non pub omessi
    // Pixel di una posizione categoriale frazionaria: 0 è l'inizio della prima categoria, 1 la sua fine (e l'inizio
    pub fn at(&self, pos: f64) -> f32 {
    // Inizio e lunghezza della barra `slot` della categoria `cat`, centrata nel suo passo.
    pub fn bar_span(&self, cat: usize, slot: usize) -> (f32, f32) {
    // Categoria sotto la coordinata `pos` (px dall'inizio dell'asse delle categorie).
    pub fn category_at(&self, pos: f32, cats: usize) -> Option<usize> {
```

### `layout`

`kosmos::plot::chart::bars_geom::layout` · `crates/kosmos/src/plot/chart/bars_geom.rs`

`extent` px divisi in `cats` categorie; `slots` barre per gruppo (1 se impilate). Il gruppo occupa il 72 % del passo, ogni barra al più `MAX_BAR` px.

```rust
pub fn layout(extent: f32, cats: usize, slots: usize) -> Layout {
```

### `legend`

`kosmos::plot::chart::net::legend::legend` · `crates/kosmos/src/plot/chart/net/legend.rs`

`None` se l'app non ha dato voci.

```rust
pub fn legend(l: &NetLegend, cx: &App) -> Option<Div> {
```

### `LegendItem`

`kosmos::LegendItem` · `crates/kosmos/src/plot/chart/net/model.rs`

Una voce di legenda: nome e, se l'app lo sa, quanti oggetti ci sono.

```rust
pub struct LegendItem {
    pub label: SharedString,
    pub count: Option<usize>,
}  // campi non pub omessi
    pub fn new(label: impl Into<SharedString>) -> Self {
    pub fn count(mut self, n: usize) -> Self {
```

### `level_of`

`kosmos::plot::chart::heat_geom::level_of` · `crates/kosmos/src/plot/chart/heat_geom.rs`

Livello 0 (nessuna attività) … 4: `v <= 0` → 0; sotto `t[0]` → 1; sotto `t[1]` → 2; sotto `t[2]` → 3; altrimenti 4.

```rust
pub fn level_of(v: f64, t: &[f64; 3]) -> u8 {
```

### `Line`

`kosmos::plot::chart::Line` · `crates/kosmos/src/plot/chart/mod.rs`

```rust
pub struct Line;
```

### `LINE_H`

`kosmos::plot::chart::graph_geom::LINE_H` · `crates/kosmos/src/plot/chart/graph_geom.rs`

Altezza di una riga d'etichetta; una seconda riga alza nodo e passo verticale di tanto.

```rust
pub const LINE_H: f32 = 15.;
```

### `line_path`

`kosmos::plot::chart::paths::line_path` · `crates/kosmos/src/plot/chart/paths.rs`

Tracciato della linea di un tratto (`run` in pixel locali all'area, `origin` = angolo dell'area nella finestra).

```rust
pub fn line_path(run: &[(f32, f32)], origin: Point<Pixels>, width: f32, stroke: f32) -> Option<Path> {
```

### `LineChart`

`kosmos::LineChart` · `crates/kosmos/src/plot/chart/mod.rs`

Grafico a linee; asse y sui dati.

```rust
pub type LineChart = Chart<Line>;
```

### `LineMark`

`kosmos::LineMark` · `crates/kosmos/src/plot/number_line.rs`

Un punto sulla retta: posizione in frazione della larghezza (0 = sinistra, 1 = destra) e se è pieno.

```rust
pub struct LineMark {
    pub at: f32,
    pub filled: bool,
}  // campi non pub omessi
```

### `LineRun`

`kosmos::LineRun` · `crates/kosmos/src/plot/number_line.rs`

Un tratto pieno fra due frazioni della larghezza, con le frecce se arriva al bordo perché illimitato.

```rust
pub struct LineRun {
    pub from: f32,
    pub to: f32,
    pub arrow_left: bool,
    pub arrow_right: bool,
}  // campi non pub omessi
```

### `Link`

`kosmos::plot::chart::net::scene::Link` · `crates/kosmos/src/plot/chart/net/scene.rs`

```rust
pub struct Link {
    pub from: u32,
    pub to: u32,
    pub style: u8,
    pub directed: bool,
}  // campi non pub omessi
```

### `LinkDiagram`

`kosmos::LinkDiagram` · `crates/kosmos/src/plot/chart/net/link_diagram.rs`

```rust
pub struct LinkDiagram {
}  // campi non pub omessi
    // I dati entrano da sinistra e escono a destra; collegamento attivo, nessuna misura.
    pub fn new(id: impl Into<ElementId>, left: LinkEnd, right: LinkEnd) -> Self {
    // `false`: i dati vanno da destra a sinistra.
    pub fn forward(mut self, f: bool) -> Self {
    // Una parola sopra la freccia.
    pub fn caption(mut self, c: impl Into<SharedString>) -> Self {
    pub fn tone(mut self, t: Tone) -> Self {
    // Attivo = linea piena; altrimenti tratteggiata e senza particelle.
    pub fn active(mut self, a: bool) -> Self {
    // `None` = non misurato: nessuna particella, linea di spessore fisso.
    pub fn traffic(mut self, r: impl Into<Option<LinkRate>>) -> Self {
```

### `LinkEnd`

`kosmos::LinkEnd` · `crates/kosmos/src/plot/chart/net/link_diagram.rs`

Un estremo: il nome in evidenza e, sotto, cosa vi succede (porta in ascolto, destinazione).

```rust
pub struct LinkEnd {
    pub title: SharedString,
    pub detail: SharedString,
    pub icon: SharedString,
}  // campi non pub omessi
    // `icon`: nome di un'icona Lucide.
    pub fn new(title: impl Into<SharedString>, detail: impl Into<SharedString>, icon: impl Into<SharedString>) -> Self {
```

### `LinkLook`

`kosmos::LinkLook` · `crates/kosmos/src/plot/chart/net/rate.rs`

Aspetto di un collegamento misurato.

```rust
pub struct LinkLook {
    pub width: f32,
    pub particles: usize,
    pub speed: f32,
}  // campi non pub omessi
    // Dalla misura: `None` o nessun traffico = ferma; altrimenti densità, velocità e spessore crescono con il logaritmo.
    pub fn of(rate: Option<LinkRate>) -> Self {
    // Posizioni (0 = partenza, 1 = arrivo) delle particelle al tempo `t` secondi: equidistanti. Con `t` = 0 (movimento
    pub fn offsets(&self, t: f32) -> impl Iterator<Item = f32> + '_ {
```

### `LinkRate`

`kosmos::LinkRate` · `crates/kosmos/src/plot/chart/net/rate.rs`

Byte al secondo misurati nei due versi (`rx` verso chi riceve, `tx` verso chi trasmette).

```rust
pub struct LinkRate {
    pub rx_bps: f64,
    pub tx_bps: f64,
}  // campi non pub omessi
    pub fn new(rx_bps: f64, tx_bps: f64) -> Self {
    // Somma dei due versi; un valore non finito o negativo vale 0.
    pub fn total(&self) -> f64 {
```

### `localize`

`kosmos::localize` · `crates/kosmos/src/plot/ticks.rs`

Un testo numerico col punto decimale (`format!("{v:.1}")`) nel separatore `decimal`.

```rust
pub fn localize(s: String, decimal: char) -> String {
```

### `Lod`

`kosmos::plot::chart::net::lod::Lod` · `crates/kosmos/src/plot/chart/net/lod.rs`

```rust
pub struct Lod {
    pub label_budget: usize,
    pub hubs_only: bool,
    pub edge_alpha: f32,
}  // campi non pub omessi
    pub fn for_view(zoom: f32, visible: usize) -> Self {
```

### `Map`

`kosmos::plot::chart::net::minimap::Map` · `crates/kosmos/src/plot/chart/net/minimap.rs`

Corrispondenza mondo ↔ riquadro: stessa scala sui due assi, centrata.

```rust
pub struct Map {
}  // campi non pub omessi
    pub fn new(pos: &[[f32; 2]], r: &[f32; 4]) -> Option<Self> {
    pub fn to_map(&self, w: [f32; 2]) -> [f32; 2] {
    pub fn to_world(&self, m: [f32; 2]) -> [f32; 2] {
```

### `MARGIN`

`kosmos::plot::chart::net::minimap::MARGIN` · `crates/kosmos/src/plot/chart/net/minimap.rs`

```rust
pub const MARGIN: f32 = 12.;
```

### `margin_for`

`kosmos::plot::chart::ends_geom::margin_for` · `crates/kosmos/src/plot/chart/ends_geom.rs`

Margine destro che fa posto a un'etichetta larga `label_w`: scarto dal grafico, etichetta, respiro a destra.

```rust
pub fn margin_for(label_w: f32, min: f32) -> f32 {
```

### `MAX_BAR`

`kosmos::plot::chart::bars_geom::MAX_BAR` · `crates/kosmos/src/plot/chart/bars_geom.rs`

```rust
pub const MAX_BAR: f32 = 34.;
```

### `MAX_CELL`

`kosmos::plot::chart::heat_geom::MAX_CELL` · `crates/kosmos/src/plot/chart/heat_geom.rs`

Lato massimo di una cella quando l'altezza segue la larghezza (`CalendarHeatmap::fit_width`).

```rust
pub const MAX_CELL: f32 = 40.;
```

### `MAX_DOTS`

`kosmos::plot::chart::net::minimap::MAX_DOTS` · `crates/kosmos/src/plot/chart/net/minimap.rs`

Punti al più disegnati in un fotogramma.

```rust
pub const MAX_DOTS: usize = 800;
```

### `MAX_LABEL_LINES`

`kosmos::plot::chart::graph_geom::MAX_LABEL_LINES` · `crates/kosmos/src/plot/chart/graph_geom.rs`

Righe al più per l'etichetta: oltre la seconda c'è l'ellissi.

```rust
pub const MAX_LABEL_LINES: usize = 2;
```

### `MAX_LABELS`

`kosmos::plot::chart::net::lod::MAX_LABELS` · `crates/kosmos/src/plot/chart/net/lod.rs`

Tetto alle etichette di un fotogramma (la composizione del testo è la parte cara).

```rust
pub const MAX_LABELS: usize = 160;
```

### `MAX_PARTICLES`

`kosmos::plot::chart::net::rate::MAX_PARTICLES` · `crates/kosmos/src/plot/chart/net/rate.rs`

Particelle al più su un collegamento: oltre, sembra una linea piena e costa senza dire di più.

```rust
pub const MAX_PARTICLES: usize = 6;
```

### `metric_text`

`kosmos::metric_text` · `crates/kosmos/src/plot/metric.rs`

Testo del valore: separatore decimale `decimal` (`Labels.decimal`), fra le migliaia l'altro dei due (`.` o `,`), decimali minimi necessari (11,5 non 11,50; 18 non 18,00), circa 3 cifre significative; ignoto = «—».

```rust
pub fn metric_text(v: Option<f64>, decimal: char) -> String {
```

### `Metrics`

`kosmos::plot::chart::heat_geom::Metrics` · `crates/kosmos/src/plot/chart/heat_geom.rs`

Misure della griglia in pixel locali al riquadro.

```rust
pub struct Metrics {
    pub cell: f32,
    pub gap: f32,
    pub left: f32,
    pub top: f32,
}  // campi non pub omessi
    // Celle quadrate che stanno in `w × h` con `weeks` colonne e 7 righe; più colonne = interstizio più stretto.
    pub fn fit(w: f32, h: f32, weeks: usize) -> Metrics {
    // Altezza che fa riempire la larghezza `w` a `weeks` colonne di celle quadrate (lato non oltre `MAX_CELL`).
    pub fn natural_height(w: f32, weeks: usize) -> f32 {
    // Angolo in alto a sinistra della cella.
    pub fn origin(&self, col: usize, row: usize) -> (f32, f32) {
    // La cella sotto il punto `(x, y)` locale (negli interstizi non c'è nessuna cella).
    pub fn cell_at(&self, x: f32, y: f32, weeks: usize) -> Option<(usize, usize)> {
```

### `MetricTile`

`kosmos::MetricTile` · `crates/kosmos/src/plot/metric.rs`

```rust
pub struct MetricTile {
}  // campi non pub omessi
    // `unit` vuota (`""`) = nessuna unità: non si disegna nulla accanto al valore.
    pub fn new(label: impl Into<SharedString>, value: Option<f64>, unit: impl Into<SharedString>) -> Self {
    // Valore testuale o simbolico («min (−1, −1/e)», «verificato») al posto del numero; l'unità, se c'è, resta accanto.
    pub fn text(label: impl Into<SharedString>, text: impl Into<SharedString>, unit: impl Into<SharedString>) -> Self {
    // Variazione rispetto al riferimento: positiva `ok`, negativa `err`, ignota o nulla non si mostra.
    pub fn delta(mut self, d: Option<f64>) -> Self {
    pub fn trend(mut self, t: Arc<[f64]>) -> Self {
    // Andamento a barre (`SparkBars`, es. 7 giorni; NaN = giorno da venire) al posto della linea, in fondo alla tile.
    pub fn trend_bars(mut self, t: Arc<[f64]>) -> Self {
    // Andamento a strisce di celle (`SparkStrip`, es. 14 giorni sì/no o a intensità) al posto della linea.
    pub fn trend_strip(mut self, t: Arc<[f64]>) -> Self {
    // Tono del grafico dell'andamento (`ok` per una striscia di giorni di fila); `series` ha la precedenza.
    pub fn trend_tone(mut self, t: Tone) -> Self {
    // Livello della superficie: `Level::Raised` quando la tile sta dentro una card (altrimenti, in chiaro, bianco su bianco).
    pub fn level(mut self, l: Level) -> Self {
    // Tinta `series(i)` della sparkline (la stessa dell'icona della tile); senza, resta neutra.
    pub fn series(mut self, i: usize) -> Self {
    // Il numero conta dal valore vecchio al nuovo in `Motion::slow` (`CountUp`); `id` unico per tile. Il primo valore
    pub fn animate(mut self, id: impl Into<ElementId>) -> Self {
    // Riquadro d'icona (taglia `Sm`) davanti all'etichetta: `IconTile::new(IconName::Flame).series(1)`.
    pub fn icon(mut self, i: IconTile) -> Self {
    // Riga di spiegazione sotto il valore (`fg3`, a capo se serve).
    pub fn caption(mut self, c: impl Into<SharedString>) -> Self {
    // Elemento libero in fondo alla tile (traccia a barre, striscia dei giorni, legenda): sotto la sparkline.
    pub fn slot(mut self, e: impl IntoElement) -> Self {
    // Barra sottile di percentuale (0-100) sotto il valore: `fg`, `warn` oltre 80. `None` = non misurato: la barra resta vuota.
    pub fn bar(mut self, percent: Option<u32>) -> Self {
```

### `MIN_CENTRE_HOLE`

`kosmos::plot::chart::arcs::MIN_CENTRE_HOLE` · `crates/kosmos/src/plot/chart/arcs.rs`

Buco minimo che regge ancora un numero e una riga di etichetta.

```rust
pub const MIN_CENTRE_HOLE: f32 = 20.;
```

### `MIN_RADIUS_SHARE`

`kosmos::plot::chart::radar_geom::MIN_RADIUS_SHARE` · `crates/kosmos/src/plot/chart/radar_geom.rs`

Quota minima (della metà del lato corto) che il raggio del bordo non cede alle etichette: il poligono ha la precedenza, sono le etichette ad andare a capo e poi ad accorciarsi.

```rust
pub const MIN_RADIUS_SHARE: f32 = 0.55;
```

### `MIN_RING`

`kosmos::plot::chart::arcs::MIN_RING` · `crates/kosmos/src/plot/chart/arcs.rs`

Spessore minimo di un anello con il buco centrale.

```rust
pub const MIN_RING: f32 = 4.;
```

### `MIN_WIDTH`

`kosmos::plot::chart::graph_geom::MIN_WIDTH` · `crates/kosmos/src/plot/chart/graph_geom.rs`

Larghezza sotto la quale il grafo non si stringe oltre e scorre in orizzontale.

```rust
pub const MIN_WIDTH: f32 = 620.;
```

### `Mode`

`kosmos::plot::chart::bars_geom::Mode` · `crates/kosmos/src/plot/chart/bars_geom.rs`

Come si affiancano le serie in una categoria.

```rust
pub enum Mode {
    Grouped,
    Stacked,
}
```

### `monotone_controls`

`kosmos::plot::chart::geom::monotone_controls` · `crates/kosmos/src/plot/chart/geom.rs`

Punti di controllo delle curve cubiche monotone (Fritsch-Carlson) che passano per `pts`: la curva non supera mai i valori dei punti, quindi non inventa picchi fra due misure. Un elemento per segmento: `[c1, c2]`.

```rust
pub fn monotone_controls(pts: &[(f32, f32)]) -> Vec<[(f32, f32); 2]> {
```

### `Nearest`

`kosmos::Nearest` · `crates/kosmos/src/plot/decimate.rs`

Il punto più vicino al bersaglio.

```rust
pub struct Nearest {
    pub series: usize,
    pub index: usize,
    pub x: f64,
    pub y: f64,
}  // campi non pub omessi
```

### `nearest`

`kosmos::plot::chart::radar_geom::nearest` · `crates/kosmos/src/plot/chart/radar_geom.rs`

L'asse del vertice più vicino a `pos` entro `tol` px; `points` = `(asse, vertice)`.

```rust
pub fn nearest(points: impl Iterator<Item = (usize, Pt)>, pos: Pt, tol: f32) -> Option<usize> {
```

### `nearest_point`

`kosmos::nearest_point` · `crates/kosmos/src/plot/decimate.rs`

Punto (di una serie non nascosta) più vicino a `target`, con distanza in pixel: `per_px` = unità dati per pixel su (x, y). Oltre `max_px` nessun punto. Cerca a partire dalla posizione di x, fermandosi quando il solo scarto in x supera già il migliore.

```rust
pub fn nearest_point(series: &[Series], hidden: &[bool], target: (f64, f64), per_px: (f64, f64), max_px: f64) -> Option<Nearest> {
```

### `NetBadge`

`kosmos::NetBadge` · `crates/kosmos/src/plot/chart/net/model.rs`

Distintivo di un nodo: un testo corto (conteggio, sigla di stato) nel colore del tono; testo vuoto = solo un punto.

```rust
pub struct NetBadge {
    pub text: SharedString,
    pub tone: Tone,
}  // campi non pub omessi
    pub fn new(text: impl Into<SharedString>) -> Self {
    // Solo un punto colorato (stato senza testo).
    pub fn dot(tone: Tone) -> Self {
    pub fn tone(mut self, t: Tone) -> Self {
```

### `NetEdge`

`kosmos::NetEdge` · `crates/kosmos/src/plot/chart/net/model.rs`

Arco fra due nodi per id; un id che non esiste, un arco su se stesso e i doppioni si ignorano.

```rust
pub struct NetEdge {
    pub from: SharedString,
    pub to: SharedString,
    pub style: u8,
    pub weight: f32,
    pub directed: bool,
    pub flow: Option<f32>,
    pub rate: Option<LinkRate>,
    pub down: bool,
}  // campi non pub omessi
    pub fn new(from: impl Into<SharedString>, to: impl Into<SharedString>) -> Self {
    pub fn flow(mut self, intensity: impl Into<Option<f32>>) -> Self {
    pub fn rate(mut self, r: impl Into<Option<LinkRate>>) -> Self {
    pub fn down(mut self, d: bool) -> Self {
    pub fn style(mut self, s: u8) -> Self {
    pub fn weight(mut self, w: f32) -> Self {
    pub fn directed(mut self, d: bool) -> Self {
```

### `NetEvent`

`kosmos::NetEvent` · `crates/kosmos/src/plot/chart/net/model.rs`

Cosa il componente dice all'app; nessuna logica d'app dentro.

```rust
pub enum NetEvent {
    /// Il mouse è sopra un nodo (`Some`) o è uscito (`None`).
    Hover(Option<SharedString>),
    /// Clic su un nodo: la selezione la tiene l'app (`NetGraph::set_selected`).
    Select(Vec<SharedString>),
    /// Doppio clic su un nodo.
    Open(SharedString),
    /// Posizioni da salvare `(id, posizione, fissato)`: il nodo trascinato (fissato) e, a fine disposizione, i nodi
    /// che non avevano una posizione salvata. Le persiste l'app.
    Moved(Vec<(SharedString, [f32; 2], bool)>),
    /// Un gruppo si è chiuso (in un super-nodo) o aperto: shift+clic su un nodo del gruppo, doppio clic sul super-nodo.
    /// Il componente lo applica da sé; l'evento serve all'app per ricordarlo. Porta il numero del gruppo.
    ToggleGroup(SharedString),
}
```

### `NetGraph`

`kosmos::NetGraph` · `crates/kosmos/src/plot/chart/net/view.rs`

Vista con stato: `cx.new(|_| NetGraph::new().graph(nodes, edges).legend(l))`, poi `cx.subscribe` su `NetEvent`.

```rust
pub struct NetGraph {
}  // campi non pub omessi
    pub fn new() -> Self {
    pub fn graph(mut self, nodes: Vec<NetNode>, edges: Vec<NetEdge>) -> Self {
    pub fn legend(mut self, l: NetLegend) -> Self {
    pub fn empty_state(mut self, title: impl Into<SharedString>, detail: impl Into<SharedString>, label: impl Into<SharedString>, on_action: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    // Minimappa in basso a destra (nodi, vista corrente); un clic o un trascinamento dentro sposta la vista.
    pub fn minimap(mut self, on: bool) -> Self {
    // Rotella: `NetWheel::Zoom` (default), `CtrlZoom` (in pagine che scorrono) o `Off`.
    pub fn wheel(mut self, w: NetWheel) -> Self {
    pub fn set_wheel(&mut self, w: NetWheel, cx: &mut Context<Self>) {
    // Menu del clic destro: `build` riceve il nodo sotto il mouse (`None` = sullo sfondo) e il menu da riempire.
    pub fn node_menu(mut self, build: impl Fn(Option<SharedString>, PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static) -> Self {
    // Nomi dei livelli del modo `Tiers` (indice = `NetNode::level`), scritti sulla riga del livello.
    pub fn set_tier_names(&mut self, names: Vec<SharedString>, cx: &mut Context<Self>) {
    // Cammino verso un obiettivo: passi numerati nell'ordine, archi fra passi consecutivi evidenziati; con `isolate`
    pub fn set_path(&mut self, ids: &[SharedString], isolate: bool, cx: &mut Context<Self>) {
    // Ricerca per etichetta: i trovati restano in evidenza, gli altri si attenuano; vuoto = nessuna ricerca. Quanti ne trova.
    pub fn set_query(&mut self, q: &str, cx: &mut Context<Self>) -> usize {
    // Id dei nodi trovati dall'ultima ricerca.
    pub fn matches(&self) -> Vec<SharedString> {
    // Centra la vista sul nodo (almeno a scala 0,8); `false` se non esiste.
    pub fn focus_node(&mut self, id: &SharedString, cx: &mut Context<Self>) -> bool {
    // Nuovi dati: i nodi già presenti restano dove sono e la disposizione si aggiusta in pochi passi.
    pub fn set_graph(&mut self, nodes: Vec<NetNode>, edges: Vec<NetEdge>, cx: &mut Context<Self>) {
    // Nodi evidenziati come selezione (la decide l'app, di solito in risposta a `NetEvent::Select`).
    pub fn set_selected(&mut self, ids: &[SharedString], cx: &mut Context<Self>) {
    // Cambia la disposizione: le posizioni si animano e la vista si riadatta.
    pub fn set_mode(&mut self, mode: NetMode, cx: &mut Context<Self>) {
    pub fn mode(&self) -> &NetMode {
    // Nome del gruppo `group` sul suo super-nodo (senza, il numero).
    pub fn set_group_name(&mut self, group: u32, name: impl Into<SharedString>, cx: &mut Context<Self>) {
    // Chiude (super-nodo con archi aggregati) o apre un gruppo; non emette `NetEvent::ToggleGroup`, che è il gesto.
    pub fn set_collapsed(&mut self, group: u32, collapsed: bool, cx: &mut Context<Self>) {
    pub fn is_collapsed(&self, group: u32) -> bool {
    // Inquadra tutto il grafo.
    pub fn fit(&mut self, cx: &mut Context<Self>) {
```

### `NetLegend`

`kosmos::NetLegend` · `crates/kosmos/src/plot/chart/net/model.rs`

Legenda: l'indice di una voce è il `shape` (o lo `style`) che descrive.

```rust
pub struct NetLegend {
    pub shapes: Vec<LegendItem>,
    pub styles: Vec<LegendItem>,
}  // campi non pub omessi
```

### `NetMode`

`kosmos::NetMode` · `crates/kosmos/src/plot/chart/net/model.rs`

Disposizione del grafo. `Stable` = a forze con posizioni salvate; gli altri sono geometrie calcolate (non si trascinano né si salvano) e il passaggio fra modi anima le posizioni.

```rust
pub enum NetMode {
    #[default]
    Stable,
    /// Anelli per distanza dall'oggetto `focus` (grafo locale); senza un fuoco valido, il nodo di peso maggiore.
    Radial { focus: SharedString },
    /// Livelli da sinistra a destra lungo gli archi (`graph_geom::layout`).
    Layered,
    /// x = `NetNode::date`.
    Timeline,
    /// Livelli dall'alto verso il basso (`NetNode::level`) e una corsia per gruppo, da sinistra a destra: l'albero delle
    /// conoscenze. I nomi dei livelli: `NetGraph::set_tier_names`.
    Tiers,
    /// Coordinate date dall'app (`NetNode::pos`, px del mondo): il componente non fa disposizione e un nodo nuovo non
    /// sposta gli altri. Un nodo senza `pos` va vicino ai suoi vicini (come in `Stable`). I nodi non si trascinano.
    Fixed,
}
```

### `NetNode`

`kosmos::NetNode` · `crates/kosmos/src/plot/chart/net/model.rs`

```rust
pub struct NetNode {
    pub id: SharedString,
    pub label: SharedString,
    pub shape: u8,
    pub tone: Tone,
    pub size: f32,
    pub ring: Option<f32>,
    pub ghost: bool,
    pub group: u32,
    pub pos: Option<[f32; 2]>,
    pub pinned: bool,
    pub date: Option<f32>,
    pub ring_tone: Option<Tone>,
    pub frontier: bool,
    pub level: Option<u32>,
    pub badge: Option<NetBadge>,
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
    pub fn shape(mut self, s: u8) -> Self {
    pub fn tone(mut self, t: Tone) -> Self {
    pub fn size(mut self, r: f32) -> Self {
    pub fn ring(mut self, v: impl Into<Option<f32>>) -> Self {
    pub fn ghost(mut self, g: bool) -> Self {
    pub fn group(mut self, g: u32) -> Self {
    pub fn pos(mut self, p: impl Into<Option<[f32; 2]>>) -> Self {
    pub fn date(mut self, d: impl Into<Option<f32>>) -> Self {
    pub fn ring_tone(mut self, t: impl Into<Option<Tone>>) -> Self {
    pub fn frontier(mut self, f: bool) -> Self {
    pub fn level(mut self, l: impl Into<Option<u32>>) -> Self {
    pub fn pinned(mut self, p: bool) -> Self {
    pub fn badge(mut self, b: impl Into<Option<NetBadge>>) -> Self {
```

### `NetState`

`kosmos::plot::chart::net::state::NetState` · `crates/kosmos/src/plot/chart/net/state.rs`

```rust
pub struct NetState {
    pub nodes: Vec<NetNode>,
    pub rings: Vec<f32>,
    pub tiers: Vec<(u32, f32)>,
    pub tier_names: Vec<SharedString>,
    pub step: Vec<u16>,
    pub hit: Vec<bool>,
    pub minimap: bool,
    pub sup: Vec<bool>,
    pub agg: Vec<(u32, SharedString)>,
    pub flows: Vec<super::rate::Flow>,
    pub scene: Scene,
    pub cam: Camera,
    pub size: [f32; 2],
    pub selected: Vec<bool>,
    pub short: Vec<SharedString>,
    pub events: Vec<NetEvent>,
}  // campi non pub omessi
    pub fn new(nodes: Vec<NetNode>, edges: &[NetEdge]) -> Self {
    // Nuovi dati: i nodi già presenti senza posizione salvata prendono quella attuale (la mappa mentale non si
    pub fn replace(&mut self, nodes: Vec<NetNode>, edges: &[NetEdge]) {
    pub fn mode(&self) -> &NetMode {
    // Cambia modo: le posizioni si animano verso la nuova geometria (o verso la disposizione stabile) e la vista si
    pub fn set_mode(&mut self, mode: NetMode) {
    // Nome mostrato sul super-nodo del gruppo.
    pub fn set_group_name(&mut self, group: u32, name: SharedString) {
    pub fn is_collapsed(&self, group: u32) -> bool {
    // Chiude o apre un gruppo (nessun evento: lo decide l'app).
    pub fn set_collapsed(&mut self, group: u32, on: bool) {
    pub fn positions(&self) -> &[[f32; 2]] {
    // Nessuna animazione in corso e disposizione assestata.
    pub fn is_rested(&mut self) -> bool {
    pub fn set_selected(&mut self, ids: &[SharedString]) {
    pub fn set_size(&mut self, size: [f32; 2]) {
    // Inquadra tutto il grafo e riprende l'inquadratura automatica.
    pub fn fit(&mut self) {
    // Un fotogramma: in `Stable` la disposizione avanza di qualche passo (finché c'è tempo); se c'è un'animazione fra
    pub fn tick(&mut self) -> bool {
    // Piano del fotogramma sulle posizioni e la vista correnti (`scene.plan`).
    pub fn prepare(&mut self) {
    pub fn wheel(&mut self, local: [f32; 2], lines: f32) {
    pub fn press(&mut self, local: [f32; 2], clicks: usize) {
    // Come `press`; `shift` = maiuscole premute: un clic su un nodo chiude (o apre) il suo gruppo. Il doppio clic su
    pub fn press_with(&mut self, local: [f32; 2], clicks: usize, shift: bool) {
    // Movimento del mouse; `pressed` = tasto sinistro premuto. Fuori da `Stable` i nodi non si trascinano.
    pub fn moved(&mut self, local: [f32; 2], pressed: bool) {
    pub fn release(&mut self) {
    pub fn leave(&mut self) {
    // Id del nodo sotto il mouse (il bersaglio di un menu contestuale).
    pub fn hovered_id(&self) -> Option<SharedString> {
    // Centra la vista sul nodo `id` (almeno a scala 0,8) e smette di inquadrare da sola; `false` se non c'è.
    pub fn focus_node(&mut self, id: &SharedString) -> bool {
    // Cammino: i nodi in ordine (passo 1, 2, …) e gli archi fra passi consecutivi si evidenziano; con `isolate` gli
    pub fn set_path(&mut self, ids: &[SharedString], isolate: bool) {
    // Ricerca: i nodi la cui etichetta contiene `q` (maiuscole indifferenti) restano in evidenza con l'etichetta, gli
    pub fn set_query(&mut self, q: &str) -> usize {
    // Id dei nodi trovati dalla ricerca, nell'ordine dei dati.
    pub fn matches(&self) -> Vec<SharedString> {
```

### `NetWheel`

`kosmos::NetWheel` · `crates/kosmos/src/plot/chart/net/model.rs`

Cosa fa la rotella sul grafo. Il default è `Zoom` (grafo a pagina intera); in una pagina che scorre conviene `CtrlZoom`.

```rust
pub enum NetWheel {
    /// Ogni scorrimento cambia la scala (e non arriva al contenitore).
    #[default]
    Zoom,
    /// Zoom solo con Ctrl (o Cmd); senza modificatori la rotella non cambia la scala e passa al `Scroll` genitore.
    CtrlZoom,
    /// La rotella non zooma mai e passa sempre al genitore.
    Off,
}
    // `true` se uno scorrimento con questi modificatori è uno zoom del grafo (e quindi non va al contenitore).
    pub fn zooms(self, ctrl_or_cmd: bool) -> bool {
```

### `nice_domain`

`kosmos::plot::chart::geom::nice_domain` · `crates/kosmos/src/plot/chart/geom.rs`

Estremi esterni «belli» di `[lo, hi]`: multipli del passo 1-2-5 delle tacche, così il primo e l'ultimo valore dell'asse sono tacche. Intervallo degenere o non finito: un margine attorno al valore.

```rust
pub fn nice_domain(lo: f64, hi: f64, max_ticks: usize) -> (Range, f64) {
```

### `nice_max`

`kosmos::plot::chart::radar_geom::nice_max` · `crates/kosmos/src/plot/chart/radar_geom.rs`

Massimo «bello» per i dati quando l'app non lo dà: 1, 2, 2,5, 5 o 10 per la potenza di dieci (≥ del massimo).

```rust
pub fn nice_max(values: impl Iterator<Item = f64>) -> f64 {
```

### `nice_ticks`

`kosmos::nice_ticks` · `crates/kosmos/src/plot/ticks.rs`

Tacche incluse in `[min, max]` (anche invertito), al più `max_count`. Intervallo degenere: la sola tacca `min`; valori non finiti o `max_count == 0`: nessuna tacca.

```rust
pub fn nice_ticks(min: f64, max: f64, max_count: usize) -> Vec<f64> {
```

### `NODE_H`

`kosmos::plot::chart::graph_geom::NODE_H` · `crates/kosmos/src/plot/chart/graph_geom.rs`

Altezza di un nodo.

```rust
pub const NODE_H: f32 = 44.;
```

### `NODE_W_CAP`

`kosmos::plot::chart::graph_geom::NODE_W_CAP` · `crates/kosmos/src/plot/chart/graph_geom.rs`

Tetto della larghezza di un nodo quando l'etichetta più lunga ne chiede di più; stima del testo: `CHAR_W` px per carattere più il respiro orizzontale del nodo (padding e bordo).

```rust
pub const NODE_W_CAP: f32 = 200.;
```

### `NODE_W_MAX`

`kosmos::plot::chart::graph_geom::NODE_W_MAX` · `crates/kosmos/src/plot/chart/graph_geom.rs`

Larghezza massima e minima di un nodo; fra un livello e il successivo restano almeno `GAP_MIN` px.

```rust
pub const NODE_W_MAX: f32 = 132.;
```

### `NODE_W_MIN`

`kosmos::plot::chart::graph_geom::NODE_W_MIN` · `crates/kosmos/src/plot/chart/graph_geom.rs`

```rust
pub const NODE_W_MIN: f32 = 108.;
```

### `NodeSpec`

`kosmos::plot::chart::net::NodeSpec` · `crates/kosmos/src/plot/chart/net/layout.rs`

Un nodo per la geometria. `key` = `id_hash(id)`; `pos` = posizione salvata (diventa l'ancora del nodo); `pinned` = fermo (trascinato o fissato dall'utente: non si muove mai).

```rust
pub struct NodeSpec {
    pub key: u64,
    pub radius: f32,
    pub group: u32,
    pub pos: Option<[f32; 2]>,
    pub pinned: bool,
}  // campi non pub omessi
```

### `number_line_layout`

`kosmos::number_line_layout` · `crates/kosmos/src/plot/number_line.rs`

Disposizione pura: gli estremi finiti si distribuiscono linearmente fra i margini e `1 - margine`; gli illimitati vanno al bordo. Lo 0 ha la sua tacca ed etichetta se sta fra gli estremi o nel tratto illimitato che li continua. Con un solo valore finito (un punto isolato, estremi coincidenti) quel valore sta al centro.

```rust
pub fn number_line_layout(intervals: &[Interval]) -> NumberLineLayout {
```

### `NumberLine`

`kosmos::NumberLine` · `crates/kosmos/src/plot/number_line.rs`

Retta reale con le soluzioni di una disequazione: `NumberLine::new([Interval::below(-2., false), Interval::above(2., false)])`. Altezza propria (~56 px), larghezza del contenitore. Etichette numeriche automatiche; `.labels` le sostituisce per valore.

```rust
pub struct NumberLine {
}  // campi non pub omessi
    pub fn new(intervals: impl IntoIterator<Item = Interval>) -> Self {
    // Testo al posto del numero per un valore («−1/e», «π»); gli altri restano numeri.
    pub fn labels(mut self, labels: impl IntoIterator<Item = (f64, impl Into<SharedString>)>) -> Self {
```

### `NumberLineLayout`

`kosmos::NumberLineLayout` · `crates/kosmos/src/plot/number_line.rs`

Disposizione calcolata: tratti, punti e valori da etichettare (in ordine crescente, senza doppioni), tutti in frazioni.

```rust
pub struct NumberLineLayout {
    pub runs: Vec<LineRun>,
    pub marks: Vec<LineMark>,
    pub ticks: Vec<(f32, f64)>,
}  // campi non pub omessi
```

### `PAD`

`kosmos::plot::chart::graph_geom::PAD` · `crates/kosmos/src/plot/chart/graph_geom.rs`

Respiro attorno al disegno, per non tagliare i bordi dei nodi e le punte.

```rust
pub const PAD: f32 = 2.;
```

### `pan_range`

`kosmos::pan_range` · `crates/kosmos/src/plot/decimate.rs`

```rust
pub fn pan_range(range: Range, delta: f64) -> Range {
```

### `Params`

`kosmos::plot::chart::net::Params` · `crates/kosmos/src/plot/chart/net/layout.rs`

Costanti delle forze e del raffreddamento; i default sono quelli misurati in `docs/MISURE.md` §NetGraph.

```rust
pub struct Params {
    pub theta: f32,
    pub repulsion: f32,
    pub gravity: f32,
    pub anchor: f32,
    pub collide: f32,
    pub gap: f32,
    pub damping: f32,
    pub cold_steps: u32,
    pub cold_temp: f32,
    pub incremental_steps: u32,
    pub incremental_temp: f32,
    pub min_temp: f32,
    pub rest_energy: f32,
}  // campi non pub omessi
```

### `pick`

`kosmos::plot::chart::arcs::pick` · `crates/kosmos/src/plot/chart/arcs.rs`

L'indice del primo bersaglio sotto il punto `(dx, dy)` dal centro.

```rust
pub fn pick(targets: &[Target], dx: f32, dy: f32) -> Option<usize> {
```

### `PipelineEnd`

`kosmos::PipelineEnd` · `crates/kosmos/src/plot/chart/net/pipeline.rs`

Come finisce il percorso.

```rust
pub enum PipelineEnd {
    /// Arriva in fondo.
    #[default]
    Completed,
    /// Si ferma sull'ultima fase, con la staffa nel tono (es. `Tone::Danger` per uno scarto).
    Stopped(Tone),
    /// Non valutabile: staffa `fg3` sull'ultima fase.
    Unknown,
}
```

### `PipelineFlow`

`kosmos::PipelineFlow` · `crates/kosmos/src/plot/chart/net/pipeline.rs`

Diagramma di una catena di fasi con il percorso di un pacchetto.

```rust
pub struct PipelineFlow {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, stages: Vec<PipelineStage>) -> Self {
    // Arco dello scheletro: ciò che la catena può fare, accanto a ciò che il pacchetto ha fatto.
    pub fn link(mut self, from: usize, to: usize) -> Self {
    // Indici delle fasi attraversate, in ordine. Vuoto: solo lo scheletro, fermo.
    pub fn path(mut self, stages: impl IntoIterator<Item = usize>) -> Self {
    pub fn end(mut self, e: PipelineEnd) -> Self {
    // Cambia a ogni nuova prova: il punto riparte.
    pub fn run(mut self, n: u64) -> Self {
```

### `PipelineStage`

`kosmos::PipelineStage` · `crates/kosmos/src/plot/chart/net/pipeline.rs`

Una fase: nome e cella di griglia (`col` verso destra, `row` verso il basso).

```rust
pub struct PipelineStage {
    pub label: SharedString,
    pub col: u8,
    pub row: u8,
}  // campi non pub omessi
    pub fn new(label: impl Into<SharedString>, col: u8, row: u8) -> Self {
```

### `Plan`

`kosmos::plot::chart::net::scene::Plan` · `crates/kosmos/src/plot/chart/net/scene.rs`

Piano di un fotogramma. Lotti degli archi: indice `style * 2 + acceso` (acceso = tocca il nodo sotto il mouse).

```rust
pub struct Plan {
    pub nodes: Vec<Drawn>,
    pub labels: Vec<u32>,
    pub segs: [Vec<Seg>; STYLES as usize * 2],
    pub path: Vec<Seg>,
    pub lod: Option<Lod>,
    pub hovering: bool,
    pub isolated: bool,
}  // campi non pub omessi
```

### `Plot`

`kosmos::Plot` · `crates/kosmos/src/plot/render.rs`

Grafico 2D interattivo sopra un [`PlotState`].

```rust
pub struct Plot {
}  // campi non pub omessi
    pub fn new(state: &Entity<PlotState>) -> Self {
```

### `PlotState`

`kosmos::PlotState` · `crates/kosmos/src/plot/state.rs`

```rust
pub struct PlotState {
}  // campi non pub omessi
    pub fn new() -> Self {
    // Sostituisce le serie; l'intervallo si adatta ai dati solo se era ancora automatico.
    pub fn set_series(&mut self, series: Vec<Series>) {
    pub fn labels(&mut self, x: impl Into<SharedString>, y: impl Into<SharedString>) {
    // Unità degli assi, mostrate fra parentesi dopo l'etichetta e nel riquadro del cursore.
    pub fn units(&mut self, x: Option<SharedString>, y: Option<SharedString>) {
    pub fn series(&self) -> &[Series] {
    pub fn hidden(&self) -> &[bool] {
    pub fn ranges(&self) -> (Range, Range) {
    pub fn set_ranges(&mut self, x: Range, y: Range) {
    // Adatta l'intervallo ai dati delle serie visibili.
    pub fn fit(&mut self) {
    pub fn toggle_series(&mut self, i: usize) {
    // SVG del grafico con gli intervalli correnti.
    pub fn to_svg(&self, size: (f64, f64), palette: &Palette) -> String {
```

### `polygon`

`kosmos::plot::chart::radar_geom::polygon` · `crates/kosmos/src/plot/chart/radar_geom.rs`

Poligono di una serie: un vertice per asse, a distanza `r · frazione`.

```rust
pub fn polygon(c: Pt, r: f32, fractions: impl ExactSizeIterator<Item = f32>) -> Vec<Pt> {
```

### `preferred_node_w`

`kosmos::plot::chart::graph_geom::preferred_node_w` · `crates/kosmos/src/plot/chart/graph_geom.rs`

Larghezza che chiede il nodo con l'etichetta più lunga di `longest_chars` caratteri: `NODE_W_MAX..=NODE_W_CAP`.

```rust
pub fn preferred_node_w(longest_chars: usize) -> f32 {
```

### `Pt`

`kosmos::plot::chart::radar_geom::Pt` · `crates/kosmos/src/plot/chart/radar_geom.rs`

```rust
pub type Pt = (f32, f32);
```

### `Pt`

`kosmos::plot::chart::arcs::Pt` · `crates/kosmos/src/plot/chart/arcs.rs`

```rust
pub type Pt = (f32, f32);
```

### `quantile_levels`

`kosmos::plot::chart::heat_geom::quantile_levels` · `crates/kosmos/src/plot/chart/heat_geom.rs`

Soglie dei livelli 2, 3 e 4 sono i quartili dei valori positivi; sotto la prima il livello è 1. Senza valori positivi le soglie sono tutte 0 (ogni positivo sarebbe livello 4).

```rust
pub fn quantile_levels(values: impl Iterator<Item = f64>) -> [f64; 3] {
```

### `QUARTER`

`kosmos::plot::chart::arcs::QUARTER` · `crates/kosmos/src/plot/chart/arcs.rs`

Un quarto di giro (ore 3).

```rust
pub const QUARTER: f32 = FRAC_PI_2;
```

### `Radar`

`kosmos::Radar` · `crates/kosmos/src/plot/chart/radar.rs`

Una serie del radar: un valore per asse, da 0 a `max`. Un NaN vale 0 nel poligono e «—» nella scheda.

```rust
pub struct Radar {
    pub name: SharedString,
    pub values: Vec<f64>,
    pub dashed: bool,
    pub color: Option<Hsla>,
}  // campi non pub omessi
    pub fn new(name: impl Into<SharedString>, values: Vec<f64>) -> Self {
    // Contorno tratteggiato (un obiettivo, un confronto).
    pub fn dashed(mut self) -> Self {
    pub fn color(mut self, c: Hsla) -> Self {
```

### `RadarChart`

`kosmos::RadarChart` · `crates/kosmos/src/plot/chart/radar.rs`

Vista con stato: `cx.new(|_| RadarChart::new().axes([..]).series(vec![Radar::new(..)]))` in un contenitore di **altezza fissa**.

```rust
pub struct RadarChart {
}  // campi non pub omessi
    pub fn new() -> Self {
    // Nomi degli assi, dal primo in alto in senso orario (almeno 3).
    pub fn axes<S: Into<SharedString>>(mut self, axes: impl IntoIterator<Item = S>) -> Self {
    pub fn series(mut self, series: Vec<Radar>) -> Self {
    // Valore del bordo (default: il massimo dei dati arrotondato a 1-2-2,5-5-10).
    pub fn max(mut self, max: f64) -> Self {
    // Numero di anelli concentrici (4 di default, da 2 a 8).
    pub fn rings(mut self, n: usize) -> Self {
    // Formato dei valori nella scheda.
    pub fn value_format(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
    pub fn empty_state(mut self, title: impl Into<SharedString>, detail: impl Into<SharedString>, label: impl Into<SharedString>, on_action: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    pub fn set_series(&mut self, series: Vec<Radar>, cx: &mut Context<Self>) {
    pub fn toggle_series(&mut self, i: usize, cx: &mut Context<Self>) {
    pub fn hidden(&self) -> &[bool] {
```

### `Radial`

`kosmos::plot::chart::net::modes::Radial` · `crates/kosmos/src/plot/chart/net/modes.rs`

Esito del modo radiale: posizioni, raggi degli anelli (l'anello `k` è a distanza `k + 1`) e centro.

```rust
pub struct Radial {
    pub pos: Vec<[f32; 2]>,
    pub rings: Vec<f32>,
}  // campi non pub omessi
```

### `radial`

`kosmos::plot::chart::net::modes::radial` · `crates/kosmos/src/plot/chart/net/modes.rs`

Anelli per distanza dal fuoco. Ogni nodo ha un settore d'angolo: quello del fuoco è l'intero cerchio, a partire da un angolo di base dall'hash del suo id; i figli (nell'ordine dell'hash) si dividono in parti uguali il settore del genitore e stanno al centro del proprio. Un settore non dipende dai livelli più profondi: aggiungere un anello non ruota quelli che ci sono, e su un albero nessun arco ne incrocia un altro. I nodi non raggiungibili vanno su un anello in più, a passo uguale.

```rust
pub fn radial(g: &Geo, focus: usize) -> Radial {
```

### `RadialBar`

`kosmos::RadialBar` · `crates/kosmos/src/plot/chart/rounds.rs`

Barre radiali: un anello per voce, dal più esterno, ciascuno pieno in proporzione a `value / max`.

```rust
pub type RadialBar = Round<RadialData>;
```

### `RadialData`

`kosmos::plot::chart::rounds::RadialData` · `crates/kosmos/src/plot/chart/rounds.rs`

```rust
pub struct RadialData {
}  // campi non pub omessi
```

### `Range`

`kosmos::Range` · `crates/kosmos/src/plot/series.rs`

Intervallo `(min, max)` in unità dei dati.

```rust
pub type Range = (f64, f64);
```

### `rect`

`kosmos::plot::chart::net::minimap::rect` · `crates/kosmos/src/plot/chart/net/minimap.rs`

Riquadro `[x0, y0, x1, y1]` in px locali: angolo in basso a destra.

```rust
pub fn rect(size: [f32; 2]) -> [f32; 4] {
```

### `Rect`

`kosmos::plot::chart::graph_geom::Rect` · `crates/kosmos/src/plot/chart/graph_geom.rs`

Rettangolo di un nodo, relativo all'angolo in alto a sinistra del disegno.

```rust
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}  // campi non pub omessi
```

### `Rect`

`kosmos::plot::chart::bars_geom::Rect` · `crates/kosmos/src/plot/chart/bars_geom.rs`

Rettangolo in pixel locali all'area.

```rust
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}  // campi non pub omessi
```

### `rect`

`kosmos::plot::chart::bars_geom::rect` · `crates/kosmos/src/plot/chart/bars_geom.rs`

Rettangolo di un tratto. `along` = (inizio, lunghezza) sull'asse delle categorie; `a`,`b` = pixel dei due estremi del tratto sull'asse dei valori. Verticale: categorie su x, valori su y; orizzontale: scambiati. Lunghezza minima 2 px per un tratto non nullo (un valore piccolo resta visibile).

```rust
pub fn rect(vertical: bool, along: (f32, f32), a: f32, b: f32) -> Rect {
```

### `reduce`

`kosmos::plot::chart::spark_geom::reduce` · `crates/kosmos/src/plot/chart/spark_geom.rs`

Riduce `values` a ≤ 2·`columns` punti `(indice, valore)`: per ogni colonna di pixel il minimo e il massimo, in ordine d'indice, così i picchi restano. Un non finito diventa l'interruzione `(indice, NaN)`. Con pochi punti li restituisce tutti.

```rust
pub fn reduce(values: &[f64], columns: usize) -> Vec<(usize, f64)> {
```

### `Ring`

`kosmos::Ring` · `crates/kosmos/src/plot/chart/rounds.rs`

Un anello del `RadialBar`: `value` su `max`, più un livello chiaro `soft` (es. «visti» sotto «consolidati»).

```rust
pub struct Ring {
    pub name: SharedString,
    pub value: f64,
    pub max: f64,
    pub soft: Option<f64>,
    pub color: Option<Hsla>,
    pub detail: Option<SharedString>,
    pub value_text: Option<SharedString>,
}  // campi non pub omessi
    pub fn new(name: impl Into<SharedString>, value: f64, max: f64) -> Self {
    // Valore in mono semibold, allineato a destra della voce di legenda a lato («67%»): `Tempo trascorso ........ 67%`.
    pub fn value_text(mut self, text: impl Into<SharedString>) -> Self {
    // Seconda riga della voce di legenda a lato (`RadialBar::legend_beside`), per esempio «52/94 consolidati · 86 % visti».
    pub fn detail(mut self, text: impl Into<SharedString>) -> Self {
    // Livello chiaro sotto il valore, sulla stessa scala.
    pub fn soft(mut self, v: f64) -> Self {
    pub fn color(mut self, c: Hsla) -> Self {
```

### `ring`

`kosmos::plot::chart::radar_geom::ring` · `crates/kosmos/src/plot/chart/radar_geom.rs`

Poligono regolare dell'anello `k` di `rings` (1 = il più interno, `rings` = il bordo).

```rust
pub fn ring(c: Pt, r: f32, n: usize, k: usize, rings: usize) -> Vec<Pt> {
```

### `RING_GAP`

`kosmos::plot::chart::net::modes::RING_GAP` · `crates/kosmos/src/plot/chart/net/modes.rs`

Distanza minima fra due anelli del modo radiale (px del mondo).

```rust
pub const RING_GAP: f32 = 120.;
```

### `RING_MARGIN`

`kosmos::plot::chart::arcs::RING_MARGIN` · `crates/kosmos/src/plot/chart/arcs.rs`

Margine fra l'anello più esterno e il bordo del box: i bordi tondi e l'antialiasing non vengono tagliati.

```rust
pub const RING_MARGIN: f32 = 6.;
```

### `RING_PX`

`kosmos::plot::chart::net::lod::RING_PX` · `crates/kosmos/src/plot/chart/net/lod.rs`

Raggio apparente da cui si disegna l'anello di avanzamento.

```rust
pub const RING_PX: f32 = 6.;
```

### `ring_radii`

`kosmos::plot::chart::arcs::ring_radii` · `crates/kosmos/src/plot/chart/arcs.rs`

Spessore e raggi `(interno, esterno)` di `n` anelli concentrici dal più esterno (`outer` px). Lo spessore non supera `max_thickness` e si riduce perché l'anello più interno resti con raggio positivo.

```rust
pub fn ring_radii(n: usize, outer: f32, max_thickness: f32) -> (f32, Vec<(f32, f32)>) {
```

### `ring_radii_hole`

`kosmos::plot::chart::arcs::ring_radii_hole` · `crates/kosmos/src/plot/chart/arcs.rs`

Come `ring_radii_inset`, ma con un buco centrale libero di raggio `hole` (per il testo): lo spessore scende da `max_thickness` fino a `MIN_RING` perché gli anelli stiano fra il buco e il bordo. Il terzo valore dice se il buco resta libero: se nemmeno al minimo ci stanno, gli anelli riempiono tutto e il testo del centro non va disegnato.

```rust
pub fn ring_radii_hole(n: usize, available: f32, max_thickness: f32, hole: f32) -> (f32, Vec<(f32, f32)>, bool) {
```

### `ring_radii_inset`

`kosmos::plot::chart::arcs::ring_radii_inset` · `crates/kosmos/src/plot/chart/arcs.rs`

Come `ring_radii`, ma con l'anello esterno rientrato di `RING_MARGIN` dal raggio disponibile.

```rust
pub fn ring_radii_inset(n: usize, available: f32, max_thickness: f32) -> (f32, Vec<(f32, f32)>) {
```

### `Role`

`kosmos::plot::chart::net::scene::Role` · `crates/kosmos/src/plot/chart/net/scene.rs`

Ruolo di un nodo nel fotogramma rispetto al nodo sotto il mouse.

```rust
pub enum Role {
    Normal,
    /// Un altro nodo è sotto il mouse e questo non è del suo vicinato.
    Dim,
    Hover,
    Neighbor,
}
```

### `Round`

`kosmos::plot::chart::round::Round` · `crates/kosmos/src/plot/chart/round.rs`

Vista con stato: `cx.new(|_| Donut::new().slices(..))` in un contenitore di **altezza fissa**.

```rust
pub struct Round<F: Form> {
}  // campi non pub omessi
    // Stato vuoto, mostrato quando non ci sono dati: titolo, spiegazione e un'azione.
    pub fn empty_state(mut self, title: impl Into<SharedString>, detail: impl Into<SharedString>, label: impl Into<SharedString>, on_action: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    // Nasconde la legenda interna (cliccabile): l'anello usa tutta l'altezza e la legenda sta altrove, per esempio in `Pill`.
    pub fn show_legend(mut self, show: bool) -> Self {
    // Legenda a lato: il disegno è un quadrato di lato fisso `side` e la legenda (nome in grassetto, `Ring::detail` sotto)
    pub fn legend_beside(mut self, side: Pixels) -> Self {
    // Come `legend_beside`, ma la legenda sta sempre sotto l'anello, a tutta larghezza: per card strette, dove a destra
    pub fn legend_below(mut self, side: Pixels) -> Self {
    // Come `legend_beside`, con il lato da token (`Extent::Units(36)` = 144 px): raggiungibile dal solo prelude, senza `px`.
    pub fn legend_beside_size(mut self, side: Extent) -> Self {
    // Come `legend_below`, con il lato da token ([`Extent`]).
    pub fn legend_below_size(mut self, side: Extent) -> Self {
    // Accende o spegne una voce (la legenda lo fa con un clic).
    pub fn toggle(&mut self, i: usize, cx: &mut Context<Self>) {
    pub fn hidden(&self) -> &[bool] {
```

### `ROW`

`kosmos::plot::chart::graph_geom::ROW` · `crates/kosmos/src/plot/chart/graph_geom.rs`

Passo verticale fra due nodi dello stesso livello (altezza del nodo più il respiro).

```rust
pub const ROW: f32 = 62.;
```

### `runs`

`kosmos::plot::chart::geom::runs` · `crates/kosmos/src/plot/chart/geom.rs`

Tratti continui di una serie in pixel locali all'area: ogni NaN interrompe il tratto. Oltre due punti per colonna di pixel la serie si decima (minimo e massimo per colonna), quindi il costo dipende dalla larghezza, non dai dati.

```rust
pub fn runs(s: &Series, x: &Scale, y: &Scale, columns: usize) -> Vec<Vec<(f32, f32)>> {
```

### `Scale`

`kosmos::plot::chart::geom::Scale` · `crates/kosmos/src/plot/chart/geom.rs`

Mappa lineare fra un intervallo di dati e un intervallo di pixel (anche invertito: l'asse y cresce verso l'alto).

```rust
pub struct Scale {
    pub data: Range,
    pub px: (f32, f32),
}  // campi non pub omessi
    pub fn to_px(&self, v: f64) -> f32 {
    pub fn to_data(&self, p: f32) -> f64 {
```

### `Scene`

`kosmos::plot::chart::net::scene::Scene` · `crates/kosmos/src/plot/chart/net/scene.rs`

```rust
pub struct Scene {
    pub topo: Topo,
    pub faded: Vec<bool>,
    pub path_link: Vec<bool>,
    pub isolate: bool,
    pub plan: Plan,
}  // campi non pub omessi
    pub fn new(topo: Topo) -> Self {
    // Da chiamare quando le posizioni cambiano (un passo di disposizione, un trascinamento).
    pub fn sync(&mut self, pos: &[[f32; 2]]) {
    pub fn hovered(&self) -> Option<usize> {
    // Cambia il nodo sotto il mouse; `true` se è cambiato.
    pub fn set_hover(&mut self, h: Option<usize>) -> bool {
    // Nodo sotto il punto `w` del mondo (`zoom` fissa la tolleranza di 3 px): il più vicino al bordo, a parità l'ultimo.
    pub fn hit(&mut self, pos: &[[f32; 2]], w: [f32; 2], zoom: f32) -> Option<usize> {
```

### `sector_points`

`kosmos::plot::chart::arcs::sector_points` · `crates/kosmos/src/plot/chart/arcs.rs`

Poligono chiuso di un settore d'anello (`r_in`..`r_out`) con centro `c`. Con `round` gli estremi sono semicerchi di diametro pari allo spessore (come un tratto con estremi tondi); un giro intero resta un anello senza estremi.

```rust
pub fn sector_points(c: Pt, r_in: f32, r_out: f32, span: Span, round: bool) -> Vec<Pt> {
```

### `seed_pos`

`kosmos::plot::chart::net::group::seed_pos` · `crates/kosmos/src/plot/chart/net/group.rs`

Posizione di partenza di un nodo del grafo derivato che non ne ha una salvata: il super-nodo parte dal baricentro dei membri, un membro di un gruppo appena aperto dal super-nodo (più uno scarto dall'hash dell'id). `known` = posizioni attuali per id; `all` = i nodi originali.

```rust
pub fn seed_pos(n: &NetNode, is_super: bool, all: &[NetNode], known: &HashMap<SharedString, [f32; 2]>) -> Option<[f32; 2]> {
```

### `Seg`

`kosmos::plot::chart::net::scene::Seg` · `crates/kosmos/src/plot/chart/net/scene.rs`

```rust
pub struct Seg {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub rb: f32,
    pub directed: bool,
}  // campi non pub omessi
```

### `Series`

`kosmos::Series` · `crates/kosmos/src/plot/series.rs`

Una serie: `xs` ordinati in modo crescente; un NaN in `ys` interrompe la linea.

```rust
pub struct Series {
    pub name: SharedString,
    pub xs: Arc<[f64]>,
    pub ys: Arc<[f64]>,
    pub style: SeriesStyle,
    pub color: Option<Hsla>,
    pub width: Option<f32>,
    pub dashed: bool,
    pub point_label: Option<SharedString>,
    pub in_legend: bool,
}  // campi non pub omessi
    pub fn new(name: impl Into<SharedString>, xs: impl Into<Arc<[f64]>>, ys: impl Into<Arc<[f64]>>) -> Self {
    pub fn style(mut self, s: SeriesStyle) -> Self {
    pub fn color(mut self, c: Hsla) -> Self {
    pub fn width(mut self, w: f32) -> Self {
    pub fn dashed(mut self) -> Self {
    pub fn point_label(mut self, l: impl Into<SharedString>) -> Self {
    pub fn unlisted(mut self) -> Self {
    // Numero di punti usabili (le due colonne possono avere lunghezze diverse).
    pub fn len(&self) -> usize {
    pub fn is_empty(&self) -> bool {
```

### `SeriesStyle`

`kosmos::SeriesStyle` · `crates/kosmos/src/plot/series.rs`

```rust
pub enum SeriesStyle {
    Line,
    Scatter,
    Step,
}
```

### `SHAPES`

`kosmos::plot::chart::net::model::SHAPES` · `crates/kosmos/src/plot/chart/net/model.rs`

Forme dei nodi disegnabili (l'indice `shape` si riduce modulo questo numero) e stili d'arco (idem).

```rust
pub const SHAPES: u8 = 4;
```

### `Side`

`kosmos::plot::chart::radar_geom::Side` · `crates/kosmos/src/plot/chart/radar_geom.rs`

Su che lato del vertice si scrive l'etichetta.

```rust
pub enum Side {
    /// Il testo inizia al vertice e va a destra.
    Right,
    Centre,
    /// Il testo finisce al vertice.
    Left,
}
```

### `Slice`

`kosmos::Slice` · `crates/kosmos/src/plot/chart/rounds.rs`

Una fetta del `Donut`.

```rust
pub struct Slice {
    pub name: SharedString,
    pub value: f64,
    pub color: Option<Hsla>,
}  // campi non pub omessi
    pub fn new(name: impl Into<SharedString>, value: f64) -> Self {
    pub fn color(mut self, c: Hsla) -> Self {
```

### `slice_spans`

`kosmos::plot::chart::arcs::slice_spans` · `crates/kosmos/src/plot/chart/arcs.rs`

Archi proporzionali ai valori, in senso orario dalle ore 12. I valori non positivi o ignoti hanno arco vuoto. Con almeno due fette non nulle ognuna cede `gap` radianti (metà per lato) per staccarle; una sola copre il giro.

```rust
pub fn slice_spans(values: &[f64], gap: f32) -> Vec<Span> {
```

### `smooth`

`kosmos::plot::chart::spark_geom::smooth` · `crates/kosmos/src/plot/chart/spark_geom.rs`

Curva liscia che passa per `pts` (x crescenti): interpolazione cubica monotona di Fritsch-Butland, senza scavalcamenti oltre i punti vicini (una serie di conteggi non scende sotto lo zero fra due punti). Ogni tratto è diviso in `per_seg` pezzi; con `per_seg <= 1` o meno di tre punti restituisce i punti stessi.

```rust
pub fn smooth(pts: &[(f32, f32)], per_seg: usize) -> Vec<(f32, f32)> {
```

### `snap_x`

`kosmos::plot::chart::geom::snap_x` · `crates/kosmos/src/plot/chart/geom.rs`

La x di un punto dei dati più vicina a `x`, fra tutte le serie date (ognuna con `xs` crescenti).

```rust
pub fn snap_x(all_xs: &[&[f64]], x: f64) -> Option<f64> {
```

### `Span`

`kosmos::plot::chart::bars_geom::Span` · `crates/kosmos/src/plot/chart/bars_geom.rs`

Tratto di una barra sull'asse dei valori, in unità dei dati: `(da, a)`.

```rust
pub type Span = (f64, f64);
```

### `Span`

`kosmos::plot::chart::arcs::Span` · `crates/kosmos/src/plot/chart/arcs.rs`

```rust
pub type Span = (f32, f32);
```

### `span_bar`

`kosmos::plot::paint::span_bar` · `crates/kosmos/src/plot/paint.rs`

Tratto di soluzione sulla retta reale (colore d'accento).

```rust
pub fn span_bar(thickness: f32, cx: &App) -> Div {
```

### `span_contains`

`kosmos::plot::chart::arcs::span_contains` · `crates/kosmos/src/plot/chart/arcs.rs`

`span` contiene l'angolo `a` (anche per archi oltre `TAU`).

```rust
pub fn span_contains(span: Span, a: f32) -> bool {
```

### `SparkBars`

`kosmos::SparkBars` · `crates/kosmos/src/plot/spark_cells.rs`

Barre affiancate, una per valore: `SparkBars::new(Arc::from([2., 5., 3.]))`. `f64::NAN` = giorno che deve ancora venire (barra minima neutra).

```rust
pub struct SparkBars {
}  // campi non pub omessi
    pub fn new(values: Arc<[f64]>) -> Self {
    pub fn tone(mut self, t: Tone) -> Self {
    // Tinta `series(i)` della palette al posto del tono.
    pub fn series(mut self, i: usize) -> Self {
    pub fn height(mut self, h: Pixels) -> Self {
    // Barra a piena opacità (le altre al 62 %); senza, l'ultima con un valore noto («oggi»).
    pub fn highlight(mut self, i: usize) -> Self {
```

### `Sparkline`

`kosmos::Sparkline` · `crates/kosmos/src/plot/sparkline.rs`

```rust
pub struct Sparkline {
}  // campi non pub omessi
    pub fn new(values: Arc<[f64]>) -> Self {
    // `None` = misura mancante, non zero.
    pub fn from_options(values: impl IntoIterator<Item = Option<f64>>) -> Self {
    // Fascia dove manca la misura.
    pub fn gaps(mut self) -> Self {
    pub fn tone(mut self, t: Tone) -> Self {
    // Tinta `series(i)` della palette (categoria, serie) al posto del tono.
    pub fn series(mut self, i: usize) -> Self {
    pub fn height(mut self, h: Pixels) -> Self {
    // Area a gradiente (.30 → 0) al posto di quella piatta tenue.
    pub fn area(mut self) -> Self {
    // Pallino sull'ultimo punto.
    pub fn end_dot(mut self) -> Self {
```

### `SparkStrip`

`kosmos::SparkStrip` · `crates/kosmos/src/plot/spark_cells.rs`

Striscia di celle, una per valore (0 = spenta, tratteggiata; fino a 1 = intensità): `SparkStrip::new(giorni)`.

```rust
pub struct SparkStrip {
}  // campi non pub omessi
    pub fn new(values: Arc<[f64]>) -> Self {
    pub fn tone(mut self, t: Tone) -> Self {
    pub fn series(mut self, i: usize) -> Self {
    // Altezza del riquadro; le celle ne occupano la parte centrale (altezza meno 20 px).
    pub fn height(mut self, h: Pixels) -> Self {
    // L'ultima cella, se accesa, a piena opacità («oggi»); di base sì.
    pub fn highlight_last(mut self, on: bool) -> Self {
```

### `spread`

`kosmos::plot::chart::ends_geom::spread` · `crates/kosmos/src/plot/chart/ends_geom.rs`

Centri verticali delle etichette, alti `height`, distanziati di almeno `height` e dentro `[lo, hi]`, il più vicino possibile ai centri voluti `want` (l'ordine dell'uscita è quello dell'ingresso). Le etichette si ordinano per posizione, si spingono verso il basso quando si toccano e, se l'ultima esce da `hi`, si risale dal fondo.

```rust
pub fn spread(want: &[f32], height: f32, lo: f32, hi: f32) -> Vec<f32> {
```

### `Spread`

`kosmos::plot::chart::band_geom::Spread` · `crates/kosmos/src/plot/chart/band_geom.rs`

Come si scrive la banda in una scheda.

```rust
pub enum Spread {
    /// `centro ± metà ampiezza`.
    Symmetric(f64),
    /// Banda asimmetrica: `(basso, alto)`.
    Range(f64, f64),
}
```

### `spread`

`kosmos::plot::chart::band_geom::spread` · `crates/kosmos/src/plot/chart/band_geom.rs`

Banda simmetrica (entro una tolleranza relativa) → `±`, altrimenti i due bordi.

```rust
pub fn spread(mid: f64, lo: f64, hi: f64) -> Spread {
```

### `stack`

`kosmos::plot::chart::bars_geom::stack` · `crates/kosmos/src/plot/chart/bars_geom.rs`

Tratti `[serie][categoria]`. Affiancate: ognuna parte da zero. Impilate: i valori positivi salgono, i negativi scendono dallo zero, ciascun segno sul proprio mucchio. Un valore ignoto (NaN) vale zero; le serie spente (`hidden`) restano a zero e non occupano posto.

```rust
pub fn stack(values: &[&[f64]], hidden: &[bool], mode: Mode) -> Vec<Vec<Span>> {
```

### `state_spans`

`kosmos::state_spans` · `crates/kosmos/src/plot/state_timeline.rs`

Segmenti di una riga larga `width` px: `(stato, x, larghezza)` dal bordo sinistro. Durate non finite o non positive si scartano; una riga senza durate è tutta ignota (non vuota). Fra due segmenti resta `SEG_GAP`, ognuno è largo almeno `SEG_MIN`.

```rust
pub fn state_spans(segments: &[(StateKind, f32)], width: f32) -> Vec<(StateKind, f32, f32)> {
```

### `StateKind`

`kosmos::StateKind` · `crates/kosmos/src/plot/state_timeline.rs`

Stato di un segmento. `Unknown` = non letto (tratteggio), `Off` = spento di proposito (`fg3` tenue), `Run` = in esecuzione (accento; se il preset ha `info` uguale all'accento, come Athena, `series(5)` per non confonderlo con `Info`).

```rust
pub enum StateKind {
    Ok,
    Warn,
    Err,
    Off,
    Unknown,
    Info,
    Run,
}
    // Riempimento del segmento; `None` per `Unknown`, che si disegna tratteggiato (anche nelle legende dell'app).
    pub fn color(self, p: &Palette) -> Option<Hsla> {
```

### `StateRow`

`kosmos::StateRow` · `crates/kosmos/src/plot/state_timeline.rs`

Riga della timeline: etichetta e segmenti `(stato, durata)` in ordine di tempo; la durata è in qualunque unità, conta solo la proporzione sul totale della riga.

```rust
pub struct StateRow {
}  // campi non pub omessi
    pub fn new(label: impl Into<SharedString>, segments: impl IntoIterator<Item = (StateKind, f32)>) -> Self {
```

### `StateTimeline`

`kosmos::StateTimeline` · `crates/kosmos/src/plot/state_timeline.rs`

Timeline di stati: `StateTimeline::new(vec![StateRow::new("api", [(StateKind::Ok, 90.), (StateKind::Err, 10.)])])` `.ticks([(0., "24 h fa"), (1., "ora")])`. Altezza = righe × 22 px (+ 18 con le tacche): niente altezza fissa attorno.

```rust
pub struct StateTimeline {
}  // campi non pub omessi
    pub fn new(rows: impl IntoIterator<Item = StateRow>) -> Self {
    // Tacche dell'asse x sotto le righe: `(frazione 0-1 della larghezza, testo)`; 0 si allinea a sinistra, 1 a destra,
    pub fn ticks<S: Into<SharedString>>(mut self, ticks: impl IntoIterator<Item = (f32, S)>) -> Self {
    // Larghezza della colonna delle etichette (104 px di base); `px(0.)` la toglie (una riga sola in una card).
    pub fn label_width(mut self, w: Pixels) -> Self {
```

### `stride`

`kosmos::plot::chart::net::minimap::stride` · `crates/kosmos/src/plot/chart/net/minimap.rs`

Passo con cui scorrere `n` nodi per disegnarne al più `MAX_DOTS`.

```rust
pub fn stride(n: usize) -> usize {
```

### `stroke`

`kosmos::plot::paint::stroke` · `crates/kosmos/src/plot/paint.rs`

Spezzata di colore e spessore dati (grafici e miniature di scena).

```rust
pub fn stroke(window: &mut Window, pts: &[Point<Pixels>], color: Hsla, width: f32) {
```

### `stroke_styled`

`kosmos::plot::paint::stroke_styled` · `crates/kosmos/src/plot/paint.rs`

Come [`stroke`], ma tratteggiata se `dashed`.

```rust
pub fn stroke_styled(window: &mut Window, pts: &[Point<Pixels>], color: Hsla, width: f32, dashed: bool) {
```

### `STYLES`

`kosmos::plot::chart::net::model::STYLES` · `crates/kosmos/src/plot/chart/net/model.rs`

```rust
pub const STYLES: u8 = 4;
```

### `super_id`

`kosmos::plot::chart::net::group::super_id` · `crates/kosmos/src/plot/chart/net/group.rs`

```rust
pub fn super_id(group: u32) -> SharedString {
```

### `SUPER_PREFIX`

`kosmos::plot::chart::net::group::SUPER_PREFIX` · `crates/kosmos/src/plot/chart/net/group.rs`

Prefisso dell'id di un super-nodo.

```rust
pub const SUPER_PREFIX: &str = "group:";
```

### `Target`

`kosmos::plot::chart::arcs::Target` · `crates/kosmos/src/plot/chart/arcs.rs`

Un arco da testare: raggi e angoli, con l'indice che restituisce.

```rust
pub struct Target {
    pub slot: usize,
    pub r_in: f32,
    pub r_out: f32,
    pub span: Span,
}  // campi non pub omessi
```

### `tick_side`

`kosmos::plot::chart::geom::tick_side` · `crates/kosmos/src/plot/chart/geom.rs`

```rust
pub fn tick_side(v: f64, (lo, hi): Range) -> TickSide {
```

### `ticks_every`

`kosmos::plot::chart::geom::ticks_every` · `crates/kosmos/src/plot/chart/geom.rs`

Tacche a multipli di `step` dentro `[lo, hi]` (il passo del dominio «bello», che è un multiplo del passo 1-2-5).

```rust
pub fn ticks_every((lo, hi): Range, step: f64) -> Vec<f64> {
```

### `TickSide`

`kosmos::plot::chart::geom::TickSide` · `crates/kosmos/src/plot/chart/geom.rs`

Allineamento dell'etichetta di una tacca x: la prima a sinistra e l'ultima a destra del bordo, le altre al centro (restano dentro il riquadro del grafico).

```rust
pub enum TickSide {
    Start,
    Middle,
    End,
}
```

### `TIER_GAP`

`kosmos::plot::chart::net::tiers::TIER_GAP` · `crates/kosmos/src/plot/chart/net/tiers.rs`

Distanza fra due livelli, fra due nodi della stessa riga e fra due corsie (px del mondo).

```rust
pub const TIER_GAP: f32 = 120.;
```

### `Tiers`

`kosmos::plot::chart::net::tiers::Tiers` · `crates/kosmos/src/plot/chart/net/tiers.rs`

```rust
pub struct Tiers {
    pub pos: Vec<[f32; 2]>,
    pub bands: Vec<(u32, f32)>,
}  // campi non pub omessi
```

### `tiers`

`kosmos::plot::chart::net::tiers::tiers` · `crates/kosmos/src/plot/chart/net/tiers.rs`

```rust
pub fn tiers(g: &Geo) -> Tiers {
```

### `timeline`

`kosmos::plot::chart::net::modes::timeline` · `crates/kosmos/src/plot/chart/net/modes.rs`

Tempo: x proporzionale alla data (chi non ne ha prende la media dei vicini datati, altrimenti la più antica), y a corsie: ogni nodo va nella prima corsia libera (0, +1, −1, +2, …) in cui il nodo precedente è già finito.

```rust
pub fn timeline(g: &Geo) -> Vec<[f32; 2]> {
```

### `Tip`

`kosmos::plot::chart::round::Tip` · `crates/kosmos/src/plot/chart/round.rs`

Intestazione e righe `(tinta, nome, valore)` di una scheda.

```rust
pub type Tip = (String, Vec<(Hsla, SharedString, String)>);
```

### `to_svg`

`kosmos::to_svg` · `crates/kosmos/src/plot/svg.rs`

SVG del grafico: sfondo, griglia, assi con tacche ed etichette, serie visibili (decimate alla larghezza), legenda. `labels` = etichette di (x, y), anche vuote. Le serie nascoste (`hidden`) non compaiono.

```rust
pub fn to_svg(series: &[Series], hidden: &[bool], ranges: (Range, Range), labels: (&str, &str), size: (f64, f64), p: &Palette) -> String {
```

### `Topo`

`kosmos::plot::chart::net::scene::Topo` · `crates/kosmos/src/plot/chart/net/scene.rs`

Dati fissi del grafo (cambiano solo con `set_graph`).

```rust
pub struct Topo {
    pub radius: Vec<f32>,
    pub links: Vec<Link>,
    pub rank: Vec<u32>,
}  // campi non pub omessi
    // `weights[k]` = peso dell'arco `k` (somma sui nodi = peso del nodo).
    pub fn new(radius: Vec<f32>, links: Vec<Link>, weights: &[f32]) -> Self {
    pub fn neighbors(&self, i: usize) -> &[u32] {
```

### `value_at`

`kosmos::plot::chart::geom::value_at` · `crates/kosmos/src/plot/chart/geom.rs`

Valore della serie in `x`: il punto se c'è, altrimenti interpolazione fra i vicini; `None` fuori dai dati o su un punto ignoto (NaN: interruzione della linea).

```rust
pub fn value_at(xs: &[f64], ys: &[f64], x: f64) -> Option<f64> {
```

### `value_extent`

`kosmos::plot::chart::bars_geom::value_extent` · `crates/kosmos/src/plot/chart/bars_geom.rs`

Estremi dell'asse dei valori: sempre include lo zero.

```rust
pub fn value_extent(spans: &[Vec<Span>]) -> (f64, f64) {
```

### `vertex`

`kosmos::plot::chart::radar_geom::vertex` · `crates/kosmos/src/plot/chart/radar_geom.rs`

Punto dell'asse `i` a distanza `r` dal centro `c`.

```rust
pub fn vertex(c: Pt, r: f32, i: usize, n: usize) -> Pt {
```

### `W`

`kosmos::plot::chart::net::minimap::W` · `crates/kosmos/src/plot/chart/net/minimap.rs`

```rust
pub const W: f32 = 148.;
```

### `weekday`

`kosmos::plot::chart::heat_geom::weekday` · `crates/kosmos/src/plot/chart/heat_geom.rs`

Giorno della settimana, 0 = lunedì … 6 = domenica.

```rust
pub fn weekday(days: i64) -> usize {
```

### `Ymd`

`kosmos::plot::chart::heat_geom::Ymd` · `crates/kosmos/src/plot/chart/heat_geom.rs`

Una data civile `(anno, mese 1-12, giorno 1-31)`.

```rust
pub type Ymd = (i32, u32, u32);
```

### `ZOOM_MAX`

`kosmos::plot::chart::net::camera::ZOOM_MAX` · `crates/kosmos/src/plot/chart/net/camera.rs`

```rust
pub const ZOOM_MAX: f32 = 8.;
```

### `ZOOM_MIN`

`kosmos::plot::chart::net::camera::ZOOM_MIN` · `crates/kosmos/src/plot/chart/net/camera.rs`

```rust
pub const ZOOM_MIN: f32 = 0.02;
```

### `zoom_range`

`kosmos::zoom_range` · `crates/kosmos/src/plot/decimate.rs`

Intervallo scalato di `factor` attorno a `center` (factor < 1 ingrandisce); un fattore o un risultato non utilizzabili lasciano l'intervallo com'è.

```rust
pub fn zoom_range(range: Range, center: f64, factor: f64) -> Range {
```
