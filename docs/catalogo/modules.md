# Kosmos · modules

Generato da `scripts/catalogo.py`: non modificarlo a mano. 168 simboli; indice in [INDICE.md](INDICE.md).

### `apply_filters`

`kosmos::apply_filters` · `crates/kosmos/src/modules/data_view.rs`

Indici delle righe `0..rows` per cui `pred(riga, ricerca, chip attivi)` è vero; senza ricerca né chip tutte. Gli indici sono quelli della sorgente originale: la tabella filtrata li rimappa su di essi.

```rust
pub fn apply_filters(rows: usize, query: &str, chips: &[usize], pred: impl Fn(usize, &str, &[usize]) -> bool) -> Vec<usize> {
```

### `AppShell`

`kosmos::AppShell` · `crates/kosmos/src/modules/shell.rs`

Guscio dell'app: title bar (titolo, ricerca che apre la palette, azioni), rail a sinistra e contenuto; sotto `Shape::dock_below` la rail diventa dock galleggiante in basso. Il contenuto entra con `Motion::appear` a ogni cambio di sezione. La ricerca richiede `overlays::root` e `on_open_palette`.

```rust
pub struct AppShell {
}  // campi non pub omessi
    pub fn new(title: impl Into<SharedString>, selected: impl Into<SharedString>) -> Self {
    // Logo dell'app davanti al nome nella title bar (un `IconTile`, un'`icon`, un'immagine: l'app lo disegna).
    pub fn logo(mut self, l: impl IntoElement) -> Self {
    pub fn sections(mut self, s: impl IntoIterator<Item = Section>) -> Self {
    pub fn on_select(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
    // Azione a destra nella title bar (un `IconButton`, un `ThemeToggle`, un `Avatar`); si può chiamare più volte, in ordine.
    pub fn action(mut self, a: impl IntoElement) -> Self {
    // Testo del campo di ricerca della title bar (default «Cerca»).
    pub fn search_hint(mut self, h: impl Into<SharedString>) -> Self {
    // Bottoni indietro/avanti nella title bar (spenti quando non si può) e tasti 4/5 del mouse. Premuti, e con
    pub fn navigation(mut self, can_back: bool, can_forward: bool) -> Self {
    // Percorso nella title bar dopo i bottoni di navigazione; la larghezza disponibile gliela dà il guscio.
    pub fn breadcrumb(mut self, b: Breadcrumb) -> Self {
    // Blocco in testa alla rail, sopra le sezioni, con un filo sotto (es. host o account corrente); col dock non si vede.
    pub fn rail_header(mut self, h: impl IntoElement) -> Self {
    // Contenuto sotto le sezioni della rail, dopo un separatore (es. scorciatoie ai progetti); col dock non si
    pub fn rail_footer(mut self, f: impl IntoElement) -> Self {
    // Rail a sole icone (larghezza `Shape::rail_w_compact`, etichette come tooltip, badge come puntino, separatori senza
    pub fn rail_compact(mut self, c: bool) -> Self {
    // Dock destro (es. l'assistente): colonna a destra del contenuto con larghezza trascinabile; sotto `dock_below` si
    pub fn side_dock(mut self, d: SideDock) -> Self {
    // Chiave d'ancora della voce di rail o dock della sezione `id` (con [`AppShell::tour_anchors`]).
    pub fn section_anchor(id: &str) -> SharedString {
    // Il guscio registra come bersagli di un [`crate::Tour`] la ricerca, i bottoni di cronologia e ogni voce di
    pub fn tour_anchors(mut self) -> Self {
    // Contenuto della sezione selezionata (di solito una `Page`).
    pub fn content(mut self, c: impl IntoElement) -> Self {
```

### `Back`

`kosmos::Back` · `crates/kosmos/src/modules/navigation.rs`

Alt+← o tasto «indietro» del mouse.

```rust
actions!(…, [Back])  // azione gpui
```

### `bind_navigation_keys` (`bind_keys`)

`kosmos::bind_navigation_keys` · `crates/kosmos/src/modules/navigation.rs`

Registra `alt-left`, `alt-right`. Da chiamare una volta, dopo `install` (come `overlays::bind_keys`).

```rust
pub fn bind_keys(cx: &mut App) {
```

### `bind_navigation_keys_in` (`bind_keys_in`)

`kosmos::bind_navigation_keys_in` · `crates/kosmos/src/modules/navigation.rs`

Come [`bind_keys`] ma legati a un contesto dei tasti (`Some("Workspace")`): se l'app ha già `alt-left`/`alt-right` altrove, i tasti valgono solo dentro quell'elemento.

```rust
pub fn bind_keys_in(context: Option<&str>, cx: &mut App) {
```

### `bind_side_dock_key`

`kosmos::bind_side_dock_key` · `crates/kosmos/src/modules/side_dock.rs`

Lega `keystroke` (es. `"ctrl-j"`) a [`ToggleSideDock`], opzionalmente dentro un contesto dei tasti. La scorciatoia la sceglie l'app.

```rust
pub fn bind_side_dock_key(keystroke: &'static str, context: Option<&str>, cx: &mut App) {
```

### `Breakpoint`

`kosmos::Breakpoint` · `crates/kosmos/src/modules/grid12.rs`

Classe di larghezza **del contenitore** (mobile-first): `Base` sotto `Shape::bp_sm`, poi `Sm`, `Md`, `Lg`, `Xl`.

```rust
pub enum Breakpoint {
    Base,
    Sm,
    Md,
    Lg,
    Xl,
}
```

### `breakpoint`

`kosmos::breakpoint` · `crates/kosmos/src/modules/grid12.rs`

Breakpoint di una larghezza: il più alto le cui soglie (`bp_sm < bp_md < bp_lg < bp_xl`) sono raggiunte. Larghezze nulle, negative o non finite danno `Base`.

```rust
pub fn breakpoint(width: Pixels, s: &Shape) -> Breakpoint {
```

### `CalCategory`

`kosmos::CalCategory` · `crates/kosmos/src/modules/calendar/types.rs`

Una categoria filtrabile (materia, corso): chip con il pallino della tinta `Palette::series(tint)`. Spegnerla nasconde gli eventi con quella tinta in tutte le viste.

```rust
pub struct CalCategory {
    pub label: SharedString,
    pub tint: usize,
    pub active: bool,
    pub count: Option<u32>,
}  // campi non pub omessi
    pub fn new(label: impl Into<SharedString>, tint: usize) -> Self {
    // Mostra un contatore sul chip (es. gli eventi del periodo); lo aggiorna l'app con `set_categories`.
    pub fn count(mut self, n: u32) -> Self {
```

### `CalDate`

`kosmos::CalDate` · `crates/kosmos/src/modules/calendar/date.rs`

Data del calendario gregoriano. L'ordine dei campi dà l'ordine cronologico.

```rust
pub struct CalDate {
    pub y: i32,
    pub m: u8,
    pub d: u8,
}  // campi non pub omessi
    // Giorni dal 1970-01-01 (algoritmo `days_from_civil`).
    pub fn to_days(self) -> i64 {
    pub fn from_days(z: i64) -> Self {
    // Oggi secondo l'orologio di sistema, in UTC (per il giorno locale l'app passa la sua data).
    pub fn today() -> Self {
    pub fn add_days(self, n: i64) -> Self {
    // 0 = lunedì … 6 = domenica.
    pub fn weekday(self) -> u8 {
    pub fn is_weekend(self) -> bool {
    // Il lunedì della settimana che contiene la data.
    pub fn week_start(self) -> Self {
    pub fn month_start(self) -> Self {
    // Somma `n` mesi tenendo il giorno, ridotto all'ultimo del mese se non esiste (31 gen + 1 → 28/29 feb).
    pub fn add_months(self, n: i32) -> Self {
    // Numero di settimana ISO 8601.
    pub fn iso_week(self) -> u8 {
```

### `Calendar`

`kosmos::Calendar` · `crates/kosmos/src/modules/calendar/mod.rs`

Entità calendario. Si crea con `cx.new(|cx| Calendar::new(window, cx))`, si riempie con i `set_*` e si ascolta con `cx.subscribe` ([`CalendarEvent`]). Non legge mai l'ora: `set_today` la dà l'app.

```rust
pub struct Calendar {
}  // campi non pub omessi
    pub fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
    pub fn set_events(&mut self, mut events: Vec<CalEvent>, cx: &mut Context<Self>) {
    pub fn set_view(&mut self, view: CalView, cx: &mut Context<Self>) {
    // Come `set_view`, ma se la vista cambia emette `CalendarEvent::ViewChanged`: è ciò che fa il selettore della
    pub fn select_view(&mut self, view: CalView, cx: &mut Context<Self>) {
    // Data mostrata: il mese, la settimana o il primo giorno dell'agenda la contengono.
    pub fn set_anchor(&mut self, anchor: CalDate, cx: &mut Context<Self>) {
    // Oggi e l'ora in minuti: evidenzia il giorno e disegna la linea dell'ora corrente.
    pub fn set_today(&mut self, today: CalDate, minute: i32, cx: &mut Context<Self>) {
    // Ore visibili nella settimana, `from < to`, entro 0..=24.
    pub fn set_hours(&mut self, from: i32, to: i32, cx: &mut Context<Self>) {
    // Passo di aggancio in minuti (predefinito 15).
    pub fn snap(mut self, minutes: i32) -> Self {
    pub fn set_snap(&mut self, minutes: i32, cx: &mut Context<Self>) {
    pub fn set_labels(&mut self, labels: CalLabels, cx: &mut Context<Self>) {
    // Chip di filtro sotto la toolbar; le categorie spente nascondono gli eventi della loro tinta.
    pub fn set_categories(&mut self, categories: Vec<CalCategory>, cx: &mut Context<Self>) {
    pub fn categories(&self) -> &[CalCategory] {
    // Legenda dei tipi di evento, a destra della riga dei filtri.
    pub fn set_legend(&mut self, legend: Vec<CalLegendItem>, cx: &mut Context<Self>) {
    pub fn select(&mut self, id: Option<SharedString>, cx: &mut Context<Self>) {
    // Azioni della barra di selezione (cambio categoria, elimina…): l'app costruisce i suoi pulsanti per l'evento scelto.
    pub fn set_selection_actions(&mut self, f: impl Fn(&CalEvent, &mut Window, &mut App) -> AnyElement + 'static, cx: &mut Context<Self>) {
    pub fn view(&self) -> CalView {
    pub fn anchor(&self) -> CalDate {
    pub fn selected(&self) -> Option<&SharedString> {
    // Rettangolo (finestra) delle colonne dei giorni della settimana all'ultimo fotogramma.
    pub fn grid_bounds(&self) -> Bounds<Pixels> {
    // Altezza di un'ora in pixel all'ultimo fotogramma.
    pub fn hour_height(&self) -> f32 {
```

### `CalendarEvent`

`kosmos::CalendarEvent` · `crates/kosmos/src/modules/calendar/types.rs`

Notifiche all'app (`cx.subscribe`). Il calendario non modifica i suoi eventi: l'app applica e rimanda `set_events`.

```rust
pub enum CalendarEvent {
    /// Trascinamento sul vuoto della griglia, o doppio clic sul vuoto (intervallo di durata di serie). Un clic semplice non crea.
    Create(CalRange),
    /// Doppio clic su un evento modificabile: l'app apre la sua scheda di modifica.
    Open(SharedString),
    /// Evento trascinato (anche su un altro giorno), già agganciato allo snap.
    Move { id: SharedString, range: CalRange },
    /// Maniglia in basso.
    Resize { id: SharedString, range: CalRange },
    Select(SharedString),
    /// Canc o Backspace con un evento selezionato: l'app lo elimina e rimanda `set_events`.
    Delete(SharedString),
    /// Esc con un evento selezionato: la selezione è già tolta.
    Deselect,
    /// ◀ ▶ Oggi o un clic su un giorno del mese: la nuova data di riferimento.
    Navigate(CalDate),
    /// La vista è cambiata (Mese/Settimana/Agenda), dalla barra o da `set_view`; non per una chiamata che la lascia uguale.
    ViewChanged(CalView),
}
```

### `CalEvent`

`kosmos::CalEvent` · `crates/kosmos/src/modules/calendar/types.rs`

Un evento dell'app. `tint` è l'indice di `Palette::series` (la categoria); `movable(false)` lo blocca a trascinamento e ridimensionamento, ma resta selezionabile.

```rust
pub struct CalEvent {
    pub id: SharedString,
    pub title: SharedString,
    pub subtitle: Option<SharedString>,
    pub range: CalRange,
    pub tint: usize,
    pub all_day: bool,
    pub kind: EventKind,
    pub movable: bool,
    pub icon: Option<IconSource>,
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>, range: CalRange) -> Self {
    pub fn subtitle(mut self, s: impl Into<SharedString>) -> Self {
    pub fn tint(mut self, series: usize) -> Self {
    pub fn all_day(mut self, a: bool) -> Self {
    pub fn kind(mut self, k: EventKind) -> Self {
    pub fn movable(mut self, m: bool) -> Self {
    pub fn icon(mut self, i: impl Into<IconSource>) -> Self {
```

### `CalLabels`

`kosmos::CalLabels` · `crates/kosmos/src/modules/calendar/types.rs`

Testi visibili. `Calendar` e `MiniMonth` partono da `Labels::calendar` (italiano se l'app non imposta altro) e `set_labels` li sostituisce per istanza.

```rust
pub struct CalLabels {
    pub months: [SharedString; 12],
    pub weekdays: [SharedString; 7],
    pub weekday_initials: [SharedString; 7],
    pub today: SharedString,
    pub previous: SharedString,
    pub next: SharedString,
    pub views: [SharedString; 3],
    pub all_day: SharedString,
    pub more: SharedString,
    pub week_number: SharedString,
    pub empty_agenda: SharedString,
    pub agenda_from: SharedString,
    pub key_escape: SharedString,
    pub key_delete: SharedString,
}  // campi non pub omessi
    pub fn italian() -> Self {
    pub fn english() -> Self {
    pub fn month_title(&self, d: CalDate) -> String {
    // «9 – 15 novembre 2026», «26 ott – 1 nov 2026» se la settimana attraversa un mese.
    pub fn week_title(&self, monday: CalDate) -> String {
    // «ven 13 nov, 10:00 – 11:00»; con due date se l'intervallo attraversa la mezzanotte.
    pub fn range_text(&self, r: CalRange) -> String {
    pub fn agenda_title(&self, monday: CalDate) -> String {
```

### `CalLegendItem`

`kosmos::CalLegendItem` · `crates/kosmos/src/modules/calendar/types.rs`

Una voce della legenda dei tipi di evento: campione con l'aspetto di `kind` e la sua etichetta.

```rust
pub struct CalLegendItem {
    pub label: SharedString,
    pub kind: EventKind,
}  // campi non pub omessi
    pub fn new(label: impl Into<SharedString>, kind: EventKind) -> Self {
```

### `CalMoment`

`kosmos::CalMoment` · `crates/kosmos/src/modules/calendar/date.rs`

Istante: data e minuti dalla mezzanotte (0..=1440, 1440 = fine giorno).

```rust
pub struct CalMoment {
    pub date: CalDate,
    pub minute: i32,
}  // campi non pub omessi
    // Minuti dal 1970-01-01: l'ordine e le differenze fra istanti passano da qui.
    pub fn total(self) -> i64 {
    pub fn from_total(t: i64) -> Self {
    pub fn shifted(self, minutes: i64) -> Self {
```

### `CalRange`

`kosmos::CalRange` · `crates/kosmos/src/modules/calendar/date.rs`

Intervallo `[start, end)`. Per un evento «tutto il giorno» contano solo le date (estremi inclusi).

```rust
pub struct CalRange {
    pub start: CalMoment,
    pub end: CalMoment,
}  // campi non pub omessi
    pub fn on_day(date: CalDate, from: i32, to: i32) -> Self {
    pub fn minutes(&self) -> i64 {
    // Il giorno `d` è toccato dall'intervallo (per `all_day`, estremi inclusi; per gli altri la fine esclusa a mezzanotte).
    pub fn touches_day(&self, d: CalDate, all_day: bool) -> bool {
```

### `CalView`

`kosmos::CalView` · `crates/kosmos/src/modules/calendar/types.rs`

```rust
pub enum CalView {
    Month,
    #[default]
    Week,
    Agenda,
}
```

### `CANVAS_MIN`

`kosmos::CANVAS_MIN` · `crates/kosmos/src/modules/canvas_workspace/logic.rs`

Il canvas non scende sotto questa larghezza: prima si stringe il pannello.

```rust
pub const CANVAS_MIN: f32 = 320.;
```

### `CanvasWorkspace`

`kosmos::CanvasWorkspace` · `crates/kosmos/src/modules/canvas_workspace/mod.rs`

```rust
pub struct CanvasWorkspace {
}  // campi non pub omessi
    // `id` stabile: la maniglia del pannello vi tiene la misura durante il trascinamento.
    pub fn new(id: impl Into<SharedString>) -> Self {
    // Barra in alto, a tutta larghezza (di norma titolo, azioni e una `ToolBar`).
    pub fn bar(mut self, el: impl IntoElement) -> Self {
    // Corpo del pannello sinistro (di norma un `ObjectList`).
    pub fn panel(mut self, el: impl IntoElement) -> Self {
    // Titolo nell'intestazione del pannello (di norma un testo e un contatore).
    pub fn panel_title(mut self, el: impl IntoElement) -> Self {
    // Azioni a destra nell'intestazione del pannello.
    pub fn panel_actions(mut self, el: impl IntoElement) -> Self {
    // Pannello aperto o chiuso (lo stato è dell'app; il pulsante che lo inverte sta nella sua barra).
    pub fn panel_open(mut self, open: bool) -> Self {
    // Larghezza del pannello affiancato in px (la misura salvata dall'app); vale `PANEL_DEFAULT` se non si dà.
    pub fn panel_width(mut self, px: f32) -> Self {
    // Soglia di larghezza della finestra sotto la quale il pannello diventa cassetto (default `DRAWER_BELOW`).
    pub fn drawer_below(mut self, px: f32) -> Self {
    // Richiesta di chiudere il cassetto (← o clic sul velo): l'app mette `panel_open(false)`.
    pub fn on_panel_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    // Testo della pillola d'apertura (es. «Oggetti 3»): in alto a sinistra sul canvas, solo quando il pannello è un
    pub fn panel_pill(mut self, label: impl Into<SharedString>) -> Self {
    // Richiesta di aprire il cassetto (clic sulla pillola): l'app mette `panel_open(true)`.
    pub fn on_panel_open(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    // Rilascio della maniglia: la nuova larghezza in px, da salvare e ridare con `panel_width`.
    pub fn on_panel_resize(mut self, f: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
    // Il canvas: prende lo spazio rimasto e ritaglia i figli.
    pub fn canvas(mut self, el: impl IntoElement) -> Self {
    // Dock flottante in basso sul canvas (di norma una `SymbolKeyboard`); si vede solo con `dock_open(true)`.
    pub fn dock(mut self, el: impl IntoElement) -> Self {
    pub fn dock_open(mut self, open: bool) -> Self {
    // Barra di stato, a sinistra (messaggio dello strumento).
    pub fn status(mut self, el: impl IntoElement) -> Self {
    // Barra di stato, a destra (coordinate, scala).
    pub fn status_end(mut self, el: impl IntoElement) -> Self {
```

### `CardGrid`

`kosmos::CardGrid` · `crates/kosmos/src/modules/grid.rs`

Griglia di card uniformi: le colonne vengono dalla larghezza (`Shape::card_min_w`), le righe hanno altezza comune. Senza elementi mostra lo stato vuoto.

```rust
pub struct CardGrid {
}  // campi non pub omessi
    pub fn new() -> Self {
    // Identità della griglia per l'ingresso a cascata e la misura: unica quando una pagina ne ha più d'una.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
    // Contenuto di una card; la card (superficie, raggio, ombra, margini) la mette la griglia.
    pub fn item(mut self, content: impl IntoElement) -> Self {
    // Cella grezza: l'elemento occupa la cella così com'è, senza la card della griglia (ha già la sua superficie).
    pub fn raw(mut self, content: impl IntoElement) -> Self {
    pub fn items<E: IntoElement>(mut self, contents: impl IntoIterator<Item = E>) -> Self {
    // Livello delle card: `Level::Raised` quando la griglia sta dentro un'altra card (altrimenti, in chiaro, bianco su bianco).
    pub fn level(mut self, l: Level) -> Self {
    // Stato vuoto personalizzato; senza, «Niente da mostrare».
    pub fn empty(mut self, e: EmptyState) -> Self {
```

### `Center`

`kosmos::Center` · `crates/kosmos/src/modules/flow.rs`

Contenuto centrato con larghezza massima `max_w` (default `Shape::content_max_w`).

```rust
pub struct Center {
}  // campi non pub omessi
    pub fn new(content: impl IntoElement) -> Self {
    pub fn max_w(mut self, w: Pixels) -> Self {
```

### `center_coach`

`kosmos::center_coach` · `crates/kosmos/src/modules/tour/place.rs`

Dove si mette la scheda quando il bersaglio non c'è: al centro della finestra.

```rust
pub fn center_coach(card: Size<Pixels>, window: Size<Pixels>) -> Point<Pixels> {
```

### `chip_counts`

`kosmos::chip_counts` · `crates/kosmos/src/modules/tool_grid/plan.rs`

Conteggi dei chip: totale e uno per categoria (nell'ordine di `cats`), calcolati sulla sola ricerca.

```rust
pub fn chip_counts(tools: &[ToolEntry], cats: &[ToolCategory], query: &str) -> (usize, Vec<usize>) {
```

### `clamp_dock_width`

`kosmos::clamp_dock_width` · `crates/kosmos/src/modules/side_dock.rs`

Larghezza entro i limiti; se `min > max` vince `min`.

```rust
pub fn clamp_dock_width(w: f32, min: f32, max: f32) -> f32 {
```

### `Cluster`

`kosmos::Cluster` · `crates/kosmos/src/modules/flex.rs`

Riga di elementi che vanno a capo quando finisce lo spazio (chip, azioni, tag), allineati al centro, con metà `Shape::gutter` fra l'uno e l'altro.

```rust
pub struct Cluster(Lay);
    pub fn new() -> Self {
```

### `Coach`

`kosmos::Coach` · `crates/kosmos/src/modules/tour/place.rs`

Dove va la scheda: angolo alto-sinistro, lato effettivo (dopo l'eventuale ribaltamento) e posizione della punta della freccia lungo il bordo della scheda, dal suo angolo alto/sinistro.

```rust
pub struct Coach {
    pub origin: Point<Pixels>,
    pub side: Placement,
    pub arrow: Pixels,
}  // campi non pub omessi
```

### `Col`

`kosmos::Col` · `crates/kosmos/src/modules/grid12.rs`

Una cella di [`Grid`]: contenuto e span per breakpoint.

```rust
pub struct Col {
}  // campi non pub omessi
    // Occupa tutta la riga finché non si dice altro.
    pub fn new(content: impl IntoElement) -> Self {
    // Colonne di base (sotto `bp_sm`, e oltre finché un breakpoint non le cambia).
    pub fn span(mut self, n: u16) -> Self {
    // Imposta tutti i breakpoint in una volta.
    pub fn spans(mut self, s: impl Into<Span>) -> Self {
    // Righe occupate (di serie 1): una cella alta sta accanto a due celle basse. Vale solo dove la cella non è a tutta
    pub fn rows(mut self, n: u16) -> Self {
    // Posizione della cella da `bp` in su, come `order` di CSS: le celle si dispongono per chiave crescente (di serie
    pub fn order_at(mut self, bp: Breakpoint, key: i32) -> Self {
    pub fn sm(mut self, n: u16) -> Self {
    pub fn md(mut self, n: u16) -> Self {
    pub fn lg(mut self, n: u16) -> Self {
    pub fn xl(mut self, n: u16) -> Self {
```

### `COLLAPSED_W`

`kosmos::COLLAPSED_W` · `crates/kosmos/src/modules/three_pane.rs`

```rust
pub const COLLAPSED_W: f32 = 56.;
```

### `content_width`

`kosmos::content_width` · `crates/kosmos/src/modules/layout.rs`

Larghezza utile del contenuto di una pagina: finestra meno ingombro del guscio e margini, entro `max`.

```rust
pub fn content_width(viewport: Pixels, inset: Pixels, pad: Pixels, max: Pixels) -> Pixels {
```

### `Cover`

`kosmos::Cover` · `crates/kosmos/src/modules/boxes.rs`

Copertina: contenuto al centro dello spazio. Sui due assi (`flex items_center justify_center size_full`); per limitare la larghezza di lettura c'è `Center`.

```rust
pub struct Cover(Lay);
    pub fn new() -> Self {
```

### `Dashboard`

`kosmos::Dashboard` · `crates/kosmos/src/modules/dashboard.rs`

Pagina di sintesi: `Dashboard::new("oggi").hero(..).kpis([..]).main([..]).aside([..])`. Il contenuto è dell'app; colonne, spazi, card e aura sono del modulo.

```rust
pub struct Dashboard {
}  // campi non pub omessi
    // `id` distingue più dashboard nella stessa vista (la larghezza misurata è per id).
    pub fn new(id: impl Into<ElementId>) -> Self {
    // Banner d'apertura: in una card con aura d'accento, in cima alla regione principale.
    pub fn hero(mut self, h: impl IntoElement) -> Self {
    pub fn kpis(mut self, tiles: impl IntoIterator<Item = MetricTile>) -> Self {
    // I KPI stanno dentro la card dell'hero, sotto il suo contenuto (testata di dettaglio con statistiche), invece
    pub fn kpis_in_hero(mut self) -> Self {
    // Sezioni della regione principale, sotto hero e KPI.
    pub fn main(mut self, items: impl IntoIterator<Item = DashSection>) -> Self {
    // Colonne (su 12) della regione principale quando la laterale le sta accanto; il resto va alla laterale. Di
    pub fn split(mut self, main_span: u16) -> Self {
    // Tile KPI per riga al massimo (di partenza 4).
    pub fn kpi_max(mut self, n: u16) -> Self {
    // Sezioni della regione laterale: accanto alla principale da `bp_xl`, altrimenti sotto.
    pub fn aside(mut self, items: impl IntoIterator<Item = DashSection>) -> Self {
```

### `dashboard_plan`

`kosmos::dashboard_plan` · `crates/kosmos/src/modules/dashboard.rs`

Piano per un contenitore largo `width` con `kpis` tile.

```rust
pub fn dashboard_plan(width: Pixels, kpis: usize, s: &Shape) -> DashPlan {
```

### `dashboard_plan_with`

`kosmos::dashboard_plan_with` · `crates/kosmos/src/modules/dashboard.rs`

Come [`dashboard_plan`] con la regione principale su `main_span` colonne di 12 (1..=11, di partenza 8) e al più `kpi_max` tile KPI per riga (di partenza 4).

```rust
pub fn dashboard_plan_with(width: Pixels, kpis: usize, s: &Shape, main_span: u16, kpi_max: u16) -> DashPlan {
```

### `DashPlan`

`kosmos::DashPlan` · `crates/kosmos/src/modules/dashboard.rs`

Come la dashboard si dispone a una larghezza: calcolo puro, senza finestra.

```rust
pub struct DashPlan {
    pub aside_beside: bool,
    pub main_cols: u16,
    pub aside_cols: u16,
    pub kpi_cols: u16,
}  // campi non pub omessi
    // Colonne visibili: sezioni principali più la laterale accanto (3 larga, 2 media, 1 stretta).
    pub fn columns(&self) -> u16 {
```

### `DashSection`

`kosmos::DashSection` · `crates/kosmos/src/modules/dashboard.rs`

Sezione di una dashboard: card con titolo, azione a destra e contenuto. Una sezione `full()` occupa tutta la riga della sua regione (grafico largo); le altre si affiancano a coppie quando c'è spazio.

```rust
pub struct DashSection {
}  // campi non pub omessi
    pub fn new(title: impl Into<SharedString>) -> Self {
    pub fn eyebrow(mut self, e: impl Into<SharedString>) -> Self {
    // Elemento a destra dell'intestazione: un `Pill`, un `Button` ghost.
    pub fn action(mut self, a: impl IntoElement) -> Self {
    // Occupa tutta la riga della regione.
    pub fn full(mut self) -> Self {
```

### `DataView`

`kosmos::DataView` · `crates/kosmos/src/modules/data_view.rs`

Barra filtri (ricerca, chip, «N di M») sopra una [`DataTable`], con dettaglio opzionale della riga scelta in un pannello a destra e stati vuoto/caricamento/errore. Senza `.filter(..)` la ricerca cerca nelle celle di testo.

```rust
pub struct DataView {
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, columns: Vec<Column>, source: impl TableSource, window: &mut Window, cx: &mut Context<Self>) -> Self {
    pub fn chips(mut self, chips: Vec<FilterChip>) -> Self {
    // `f(riga originale, ricerca, indici dei chip attivi)`.
    pub fn filter(mut self, f: impl Fn(usize, &str, &[usize]) -> bool + 'static) -> Self {
    // Dettaglio della riga selezionata (indice originale) nel pannello a destra.
    pub fn detail(mut self, f: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static) -> Self {
    // Azione dello stato vuoto (di `PageState::Empty` e della tabella senza righe), di solito un `Button`. È una
    pub fn empty_action(mut self, f: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
    // Vuoto ed errore usano titolo e dettaglio di [`PageState`]; l'azione di `PageState` non si disegna (un `AnyElement` non si
    pub fn set_state(&mut self, state: PageState, cx: &mut Context<Self>) {
    // Nuovi dati (stesse colonne); ricerca e chip restano applicati.
    pub fn set_source(&mut self, source: impl TableSource, cx: &mut Context<Self>) {
    // Seleziona la riga originale `row` (apre il dettaglio); ignorata se il filtro la nasconde.
    pub fn select(&mut self, row: usize, cx: &mut Context<Self>) {
    // Riga originale selezionata.
    pub fn selected(&self) -> Option<usize> {
```

### `DayLane`

`kosmos::DayLane` · `crates/kosmos/src/modules/timeline/lanes.rs`

Corsia.

```rust
pub struct DayLane {
    pub label: SharedString,
    pub today: bool,
    pub windows: Vec<(f32, f32)>,
    pub marks: Vec<(f32, bool)>,
}  // campi non pub omessi
    pub fn new(label: impl Into<SharedString>) -> Self {
    pub fn today(mut self, t: bool) -> Self {
    pub fn window(mut self, from: f32, to: f32) -> Self {
    pub fn mark(mut self, at: f32, start: bool) -> Self {
```

### `DEFAULT_DEPTH`

`kosmos::DEFAULT_DEPTH` · `crates/kosmos/src/modules/history.rs`

Profondità massima predefinita: oltre, le rotte più vecchie si scartano.

```rust
pub const DEFAULT_DEPTH: usize = 50;
```

### `docked_width`

`kosmos::docked_width` · `crates/kosmos/src/modules/canvas_workspace/logic.rs`

Larghezza del pannello affiancato: quella richiesta dentro `[PANEL_MIN, PANEL_MAX]`, e il canvas tiene `CANVAS_MIN`.

```rust
pub fn docked_width(requested: f32, total: f32) -> f32 {
```

### `DRAWER_BELOW`

`kosmos::DRAWER_BELOW` · `crates/kosmos/src/modules/canvas_workspace/logic.rs`

Sotto questa larghezza di finestra il pannello non affianca più il canvas: sta sopra come cassetto.

```rust
pub const DRAWER_BELOW: f32 = 900.;
```

### `drawer_width`

`kosmos::drawer_width` · `crates/kosmos/src/modules/canvas_workspace/logic.rs`

Larghezza del cassetto: come il pannello, ma lascia sempre una striscia di canvas visibile.

```rust
pub fn drawer_width(requested: f32, total: f32) -> f32 {
```

### `EventKind`

`kosmos::EventKind` · `crates/kosmos/src/modules/calendar/types.rs`

Come si disegna un evento: blocco pieno a tinta, bordo tratteggiato (da fare, bozza) o pieno con anello (scadenza).

```rust
pub enum EventKind {
    #[default]
    Block,
    Outline,
    Emphasis,
}
```

### `Extent`

`kosmos::Extent` · `crates/kosmos/src/modules/extent.rs`

Misura fissa. Per [`Frame`](crate::Frame) e per `w`/`h`/`min_*`/`max_*` di ogni primitiva.

```rust
pub enum Extent {
    /// Un passo della scala di spaziatura, nella densità del tema (`Spacing::S12` = 48 px comodo, 40 compatto).
    Step(Spacing),
    /// `n` passi della griglia di 4 px, uguale in ogni densità: `Units(55)` = 220 px.
    Units(u16),
}
```

### `field_span`

`kosmos::field_span` · `crates/kosmos/src/modules/workbench/plan.rs`

Colonne (su 12) di ogni campo nella card in alto: una colonna sotto `bp_md`, due da lì (anche con la guida aperta a lato, che stringe la card), tre da `bp_xl` con sei o più campi.

```rust
pub fn field_span(count: usize) -> Span {
```

### `filter_items`

`kosmos::filter_items` · `crates/kosmos/src/modules/master_detail.rs`

Indici delle voci il cui titolo o sottotitolo contiene `query` (senza distinguere le maiuscole); query vuota = tutte, nell'ordine dato.

```rust
pub fn filter_items(items: &[ListItem], query: &str) -> Vec<usize> {
```

### `filter_tools`

`kosmos::filter_tools` · `crates/kosmos/src/modules/tool_grid/plan.rs`

Indici degli strumenti che passano ricerca e categoria. Con una ricerca: dal punteggio più alto, a pari punteggio nell'ordine dato; senza: nell'ordine dato.

```rust
pub fn filter_tools(tools: &[ToolEntry], cats: &[ToolCategory], query: &str, category: Option<&str>) -> Vec<usize> {
```

### `FilterChip`

`kosmos::FilterChip` · `crates/kosmos/src/modules/data_view.rs`

Chip di filtro a scelta multipla: `id` stabile, `label` visibile.

```rust
pub struct FilterChip {
    pub id: SharedString,
    pub label: SharedString,
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
```

### `fit_sides`

`kosmos::fit_sides` · `crates/kosmos/src/modules/three_pane_resize.rs`

Larghezze effettive dei due laterali dentro `total` px (maniglie incluse in `handles`): ciascuno resta in `[min, max]` e il centro tiene almeno `center_min`. Un laterale compresso o assente passa la larghezza fissa (`Err`) al posto di una `SideSize`. Prima si assesta il sinistro (lasciando all'altro almeno il suo minimo), poi il destro.

```rust
pub fn fit_sides(total: f32, handles: f32, center_min: f32, left: Result<SideSize, f32>, right: Result<SideSize, f32>) -> (f32, f32) {
```

### `format_clock` (`format_time`)

`kosmos::format_clock` · `crates/kosmos/src/modules/calendar/types.rs`

«09:30».

```rust
pub fn format_time(minute: i32) -> String {
```

### `Forward`

`kosmos::Forward` · `crates/kosmos/src/modules/navigation.rs`

Alt+→ o tasto «avanti» del mouse.

```rust
actions!(…, [Forward])  // azione gpui
```

### `Frame`

`kosmos::Frame` · `crates/kosmos/src/modules/boxes.rs`

Cornice: misura fissa, proporzione e ritaglio. Al posto di `div().w(px(220.)).flex_none()`: `.w(Extent::Units(55)).fixed()`, `.h(Spacing::S12)`, `.ratio(16. / 9.)`, `.clip()`. Senza metodi è `div()`.

```rust
pub struct Frame(Lay);
    pub fn new() -> Self {
```

### `Gesture`

`kosmos::Gesture` · `crates/kosmos/src/modules/settings_schema/mod.rs`

Gesto forte. L'app lo chiede prima di alzare il rischio; Kosmos ne mostra lo stato, non lo esegue.

```rust
pub enum Gesture {
    Confirm,
    Fingerprint,
    Passkey,
}
```

### `Grid`

`kosmos::Grid` · `crates/kosmos/src/modules/grid12.rs`

Griglia a 12 colonne di larghezza uguale, con gutter `Shape::gutter`. Gli span cambiano con la larghezza del **contenitore** (non della finestra): `Grid::new("g").col(7, a).col(5, b)` è 7+5; `Col::new(a).span(12).md(8)` è a tutta riga stretto e 8/12 da `bp_md`. Le celle non vanno a capo da sole: le righe si riempiono finché la somma degli span arriva a 12. Le celle hanno `min_w(0)`, quindi un testo lungo non allarga la colonna.

```rust
pub struct Grid {
}  // campi non pub omessi
    // `id` distingue le griglie della stessa vista (la larghezza misurata è per id).
    pub fn new(id: impl Into<ElementId>) -> Self {
    // Cella con `span` colonne a ogni larghezza (o uno [`Span`] per breakpoint).
    pub fn col(self, span: impl Into<Span>, content: impl IntoElement) -> Self {
    pub fn cell(mut self, col: Col) -> Self {
```

### `grid_columns`

`kosmos::grid_columns` · `crates/kosmos/src/modules/layout.rs`

Colonne di una griglia di card larghe almeno `min_card_w` con `gap` fra l'una e l'altra; mai meno di una, anche con larghezze nulle, negative o non finite.

```rust
pub fn grid_columns(width: Pixels, min_card_w: Pixels, gap: Pixels) -> usize {
```

### `Guide`

`kosmos::Guide` · `crates/kosmos/src/modules/workbench/guide.rs`

Contenuto della guida: tutte le parti sono facoltative; una parte vuota non si disegna. I titoli delle quattro parti comode (`what`, `when_to_use`, `example`, `limits`) sono di `WorkbenchLabels`; `section` ne aggiunge di libere.

```rust
pub struct Guide {
    pub title: SharedString,
    pub what: Option<SharedString>,
    pub when: Vec<SharedString>,
    pub example: Option<GuideExample>,
    pub limits: Vec<SharedString>,
    pub sections: Vec<GuideSection>,
}  // campi non pub omessi
    pub fn new(title: impl Into<SharedString>) -> Self {
    // «Cosa fa»: una o due frasi.
    pub fn what(mut self, t: impl Into<SharedString>) -> Self {
    // «Quando usarlo»: elenco puntato.
    pub fn when_to_use<T: Into<SharedString>>(mut self, items: impl IntoIterator<Item = T>) -> Self {
    // Esempio guidato: `prompt` lo descrive, `code` è ciò che «Prova con questo» propone (evento `UseExample(code)`).
    pub fn example(mut self, prompt: impl Into<SharedString>, code: impl Into<SharedString>) -> Self {
    // Sezione libera con titolo proprio ed elenco puntato (una guida non fa solo «cosa fa / quando / limiti»).
    pub fn section<T: Into<SharedString>>(mut self, title: impl Into<SharedString>, items: impl IntoIterator<Item = T>) -> Self {
    // «Limiti»: elenco puntato.
    pub fn limits<T: Into<SharedString>>(mut self, items: impl IntoIterator<Item = T>) -> Self {
```

### `GuideExample`

`kosmos::GuideExample` · `crates/kosmos/src/modules/workbench/guide.rs`

Esempio guidato: una domanda e il testo che «Prova con questo» scrive nel parametro principale.

```rust
pub struct GuideExample {
    pub prompt: SharedString,
    pub code: SharedString,
}  // campi non pub omessi
```

### `GuideMode`

`kosmos::GuideMode` · `crates/kosmos/src/modules/workbench/plan.rs`

Dove sta la guida «Come si usa».

```rust
pub enum GuideMode {
    Hidden,
    /// Colonna accanto ai risultati.
    Side,
    /// Pannello a scomparsa a tutta altezza sopra la pagina, ancorato a destra, con velo che chiude al clic.
    Overlay,
}
```

### `GuideSection`

`kosmos::GuideSection` · `crates/kosmos/src/modules/workbench/guide.rs`

Sezione libera della guida: titolo ed elenco puntato.

```rust
pub struct GuideSection {
    pub title: SharedString,
    pub items: Vec<SharedString>,
}  // campi non pub omessi
```

### `HistoryEntry`

`kosmos::HistoryEntry` · `crates/kosmos/src/modules/settings_schema/mod.rs`

```rust
pub struct HistoryEntry {
    pub id: SharedString,
    pub when: SharedString,
    pub value: SharedString,
    pub by: Option<SharedString>,
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, when: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
    pub fn by(mut self, b: impl Into<SharedString>) -> Self {
```

### `Inset`

`kosmos::Inset` · `crates/kosmos/src/modules/boxes.rs`

Blocco con padding (`div().pt_2()`, `div().px_4()`): senza metodi è `div()` e basta.

```rust
pub struct Inset(Lay);
    pub fn new() -> Self {
```

### `inspector_shown`

`kosmos::inspector_shown` · `crates/kosmos/src/modules/workbench/plan.rs`

L'ispettore è aperto se l'utente l'ha deciso; altrimenti lo è dove c'è posto per lui e per i risultati (da `compact_below`).

```rust
pub fn inspector_shown(user: Option<bool>, width: Pixels, s: &Shape) -> bool {
```

### `InspectorPlacement`

`kosmos::InspectorPlacement` · `crates/kosmos/src/modules/workbench/plan.rs`

Dove stanno i campi dello strumento.

```rust
pub enum InspectorPlacement {
    /// Colonna a sinistra dei risultati (predefinito).
    #[default]
    Side,
    /// Card larga quanto la pagina sopra i risultati: i campi in griglia, i risultati a tutta larghezza.
    Top,
}
```

### `Items`

`kosmos::Items` · `crates/kosmos/src/modules/lay.rs`

Allineamento sull'asse trasversale (`items_*`, `self_*`).

```rust
pub enum Items {
    Start,
    Center,
    End,
    Stretch,
}
```

### `Justify`

`kosmos::Justify` · `crates/kosmos/src/modules/lay.rs`

Distribuzione sull'asse principale (`justify_*`).

```rust
pub enum Justify {
    Start,
    Center,
    End,
    Between,
}
```

### `Layer`

`kosmos::Layer` · `crates/kosmos/src/modules/boxes.rs`

Strato: contenitore di riferimento. `Layer::new()` è `relative`, `Layer::pin(Pin::TopRight)` un figlio appoggiato a un angolo o a tutta l'area (`absolute` + bordi), con `.inset(Spacing)` di distanza dal bordo (default `S0`: a filo). I figli `pin` non occupano spazio: senza almeno un figlio in flusso, o una misura (`.w`/`.h`), il `Layer` collassa a 0x0.

```rust
pub struct Layer(Lay);
    pub fn new() -> Self {
    // Figlio assoluto del genitore `Layer`, appoggiato a `at`.
    pub fn pin(at: Pin) -> Self {
    // Distanza dai bordi a cui è appoggiato (default nessuna).
    pub fn inset(mut self, s: Spacing) -> Self {
```

### `LEFT_W`

`kosmos::LEFT_W` · `crates/kosmos/src/modules/three_pane.rs`

Larghezza di un pannello laterale aperto a sinistra (fonti) e a destra (uscite), e di quello ridotto a striscia.

```rust
pub const LEFT_W: f32 = 288.;
```

### `ListCell`

`kosmos::ListCell` · `crates/kosmos/src/modules/master_detail_columns.rs`

Cella di colonna.

```rust
pub enum ListCell {
    /// Testo, numero, stato o vuoto: lo stesso [`Cell`] delle tabelle.
    Data(Cell),
    /// Contenuto dell'app (icona + nome, barra di carico…), disegnato a ogni fotogramma.
    Element(ElementFn),
    /// Cella dati con un tooltip suo al posto di quello predefinito (vedi [`ListCell::detail`]).
    Described(Cell, SharedString),
}
    // Testo: ellissi e, se non ci sta, tooltip col testo intero.
    pub fn text(s: impl Into<SharedString>) -> Self {
    // Numero in mono, allineato come la colonna; `None` = valore ignoto, «—» in `fg3`.
    pub fn number(value: impl Into<Option<f64>>) -> Self {
    // Numero con unità (`«%»`, `«MB»`).
    pub fn number_unit(value: impl Into<Option<f64>>, unit: impl Into<SharedString>) -> Self {
    // Stato con etichetta: punto del tono e testo (`StatusDot`); `Tone::Unknown` resta `fg3`.
    pub fn status(label: impl Into<SharedString>, tone: Tone) -> Self {
    // Tooltip della cella, separato dall'etichetta (per `status`: perché è in quello stato, da quando). Non vale per
    pub fn detail(self, text: impl Into<SharedString>) -> Self {
    // Cella vuota.
    pub fn empty() -> Self {
    // Contenuto disegnato dall'app.
    pub fn element(f: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
```

### `ListItem`

`kosmos::ListItem` · `crates/kosmos/src/modules/master_detail_item.rs`

Voce dell'elenco.  `id` è stabile e identifica la voce negli eventi.

```rust
pub struct ListItem {
    pub id: SharedString,
    pub title: SharedString,
    pub subtitle: Option<SharedString>,
    pub trailing: Option<(SharedString, Tone)>,
    pub icon: Option<IconName>,
    pub group: bool,
    pub parent: Option<SharedString>,
    pub folder: bool,
    pub cells: Vec<ListCell>,
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
    // Riga di gruppo: la disegna l'app (o, senza disegno proprio, un titolo di sezione). Con una ricerca attiva resta
    pub fn group(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
    // Cartella: clic = apri/chiudi, non si seleziona.
    pub fn folder(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
    pub fn parent(mut self, id: impl Into<SharedString>) -> Self {
    pub fn subtitle(mut self, s: impl Into<SharedString>) -> Self {
    pub fn trailing(mut self, label: impl Into<SharedString>, tone: Tone) -> Self {
    pub fn icon(mut self, name: IconName) -> Self {
    // Colore dell'icona della cartella: un tono di `Palette` (vale anche per le voci con icona, ma solo sulle cartelle
    pub fn icon_tone(mut self, tone: Tone) -> Self {
    // Colore dell'icona della cartella scelto dall'utente: un dato dell'app (come l'etichetta di una cartella), non uno
    pub fn icon_color(mut self, color: Hsla) -> Self {
    // Celle per colonna dell'elenco a colonne; la prima colonna porta rientro, chevron e icona della voce.
    pub fn cells(mut self, cells: Vec<ListCell>) -> Self {
```

### `ListStatus`

`kosmos::ListStatus` · `crates/kosmos/src/modules/master_detail_list.rs`

Stato dell'elenco dato dall'app, al posto delle righe: il testo è suo (lessico dell'app). «Ignoto» (non ho potuto chiedere) e «vuoto» (non c'è) restano due cose diverse.

```rust
pub struct ListStatus {
}  // campi non pub omessi
    // Attesa: indicatore che gira e il testo.
    pub fn loading(title: impl Into<SharedString>) -> Self {
    // Dato non ottenuto, né «vuoto» né errore dell'app (archivio assente, nessuna risposta).
    pub fn unknown(title: impl Into<SharedString>) -> Self {
    pub fn error(title: impl Into<SharedString>) -> Self {
    pub fn detail(mut self, d: impl Into<SharedString>) -> Self {
```

### `MasterDetail`

`kosmos::MasterDetail` · `crates/kosmos/src/modules/master_detail.rs`

Elenco a sinistra e dettaglio a destra (separati da uno [`Split`]). Sotto `Shape::compact_below` mostra una colonna alla volta, con «Elenco» per tornare indietro. Stati vuoti integrati; frecce su/giù con l'elenco a fuoco.

```rust
pub struct MasterDetail {
}  // campi non pub omessi
    // `search` = segnaposto del campo di ricerca (`None` = nessuna ricerca); `detail` disegna il dettaglio di una voce.
    pub fn new(
        id: &'static str,
        items: Vec<ListItem>,
        search: Option<&str>,
        detail: impl Fn(&ListItem, &mut Window, &mut App) -> AnyElement + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
    // Riga disegnata dall'app al posto di quella standard: Kosmos tiene id stabile, selezione, sfondo, fuoco, menu e
    pub fn row(mut self, f: impl Fn(&ListItem, MasterRowState, &mut Window, &mut App) -> AnyElement + 'static) -> Self {
    // Elenco a colonne con intestazione; celle da `ListItem::cells`.
    pub fn columns(mut self, columns: Vec<Column>) -> Self {
    // Proporzione iniziale dell'elenco (default 0,34).
    pub fn ratio(mut self, ratio: f32) -> Self {
    // Minimi in px di elenco e dettaglio (220 e 320).
    pub fn min(mut self, master: f32, detail: f32) -> Self {
    // Al rilascio del divisore, con la proporzione da salvare.
    pub fn on_ratio_change(mut self, f: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
    // Azioni di riga a destra.
    pub fn row_actions(mut self, f: impl Fn(&ListItem, MasterRowState, &mut Window, &mut App) -> AnyElement + 'static) -> Self {
    // Fissa la larghezza dello slot delle azioni di riga, uguale per tutte le righe. Senza, Kosmos riserva quella della
    pub fn row_actions_width(mut self, width: impl Into<crate::Extent>) -> Self {
    // Livello su cui poggia il componente (default `Bg`): il velo delle liste che scorrono sfuma verso questo colore;
    pub fn over(mut self, level: VeilLevel) -> Self {
    // Selezione multipla: clic, Ctrl+clic (aggiunge o toglie), Maiusc+clic (intervallo). Il dettaglio mostra la voce
    pub fn multi_select(mut self) -> Self {
    // Menu del tasto destro: le voci si calcolano all'apertura con la voce cliccata e gli id selezionati (se la voce
    pub fn menu(mut self, f: impl Fn(&ListItem, &[SharedString]) -> Vec<MenuEntry> + 'static) -> Self {
    // Barra sotto l'elenco (azioni di gruppo): l'app riceve gli id selezionati e restituisce `None` per nasconderla.
    pub fn footer(mut self, f: impl Fn(&[SharedString], &mut Window, &mut App) -> Option<AnyElement> + 'static) -> Self {
    // Stato dell'elenco fornito dall'app (caricamento, ignoto, errore) al posto delle righe; `None` torna all'elenco.
    pub fn set_status(&mut self, status: Option<ListStatus>, cx: &mut Context<Self>) {
    // Nasconde o mostra il dettaglio anche sopra `Shape::compact_below` (scorciatoia dell'app); sotto la soglia vale
    pub fn set_detail_hidden(&mut self, hidden: bool, cx: &mut Context<Self>) {
    pub fn detail_hidden(&self) -> bool {
    // Sostituisce le voci; selezione e voce attiva restano sugli stessi id.
    pub fn set_items(&mut self, items: Vec<ListItem>, cx: &mut Context<Self>) {
    // La voce attiva (quella del dettaglio).
    pub fn selected(&self) -> Option<&ListItem> {
    // Id selezionati, nell'ordine dell'elenco.
    pub fn selected_ids(&self) -> Vec<SharedString> {
    // Seleziona per id (senza emettere l'evento: è l'app a chiederlo). Sotto `compact_below` non apre il dettaglio:
    pub fn select(&mut self, id: &str, cx: &mut Context<Self>) {
    // Sotto `compact_below` mostra il dettaglio della voce attiva al posto dell'elenco (per un gesto dell'app, come un
    pub fn open_detail(&mut self, cx: &mut Context<Self>) {
```

### `MasterDetailEvent`

`kosmos::MasterDetailEvent` · `crates/kosmos/src/modules/master_detail.rs`

Eventi dell'elenco. `#[non_exhaustive]`: ascoltali con un `match` con braccio `_`.

```rust
pub enum MasterDetailEvent {
    /// Id della voce scelta dall'utente (clic o frecce).
    Selected(SharedString),
    /// Id della voce attivata: doppio clic o Invio sulla riga (mai una cartella o un gruppo: si aprono e si chiudono).
    Activated(SharedString),
}
```

### `MasterDetailMove`

`kosmos::MasterDetailMove` · `crates/kosmos/src/modules/master_detail_tree.rs`

```rust
pub struct MasterDetailMove {
    pub ids: Vec<SharedString>,
    pub into: Option<SharedString>,
    pub before: Option<SharedString>,
}  // campi non pub omessi
    // Applica lo spostamento al vettore delle voci.
    pub fn apply(&self, items: &mut Vec<ListItem>) {
```

### `MasterDetailSelection`

`kosmos::MasterDetailSelection` · `crates/kosmos/src/modules/master_detail.rs`

Selezione.  Emessa a ogni cambio, anche con selezione singola: `ids` nell'ordine dell'elenco, `active` è la voce che mostra il dettaglio.

```rust
pub struct MasterDetailSelection {
    pub ids: Vec<SharedString>,
    pub active: Option<SharedString>,
}  // campi non pub omessi
```

### `MasterDetailToggle`

`kosmos::MasterDetailToggle` · `crates/kosmos/src/modules/master_detail_tree.rs`

```rust
pub struct MasterDetailToggle {
    pub id: SharedString,
    pub open: bool,
}  // campi non pub omessi
```

### `MasterRowState`

`kosmos::MasterRowState` · `crates/kosmos/src/modules/master_detail_list.rs`

Stato di riga dell'app: `selected` = nell'insieme selezionato, `active` = voce del dettaglio, `depth` = livello di rientro (Kosmos lo disegna), `open` = `Some` per le cartelle (chevron di Kosmos), `count` = voci contenute in una cartella (cartelle escluse, ignorando la ricerca).

```rust
pub struct MasterRowState {
    pub selected: bool,
    pub active: bool,
    pub depth: u16,
    pub open: Option<bool>,
    pub count: usize,
}  // campi non pub omessi
```

### `MetricRow`

`kosmos::MetricRow` · `crates/kosmos/src/modules/grid.rs`

Riga di tile (di norma `MetricTile`, o card di statistica) che dividono in parti uguali tutta la larghezza disponibile: nessun vuoto a destra con 2-5 tile.

```rust
pub struct MetricRow {
}  // campi non pub omessi
    pub fn new() -> Self {
    pub fn tile(mut self, tile: impl IntoElement) -> Self {
    pub fn tiles<E: IntoElement>(mut self, tiles: impl IntoIterator<Item = E>) -> Self {
```

### `MiniMonth`

`kosmos::MiniMonth` · `crates/kosmos/src/modules/calendar/mini.rs`

Utilizzabile da solo o accanto a un `Calendar` (l'app gira `Select` in `Calendar::set_anchor`).

```rust
pub struct MiniMonth {
}  // campi non pub omessi
    pub fn new(month: CalDate, cx: &mut Context<Self>) -> Self {
    pub fn set_month(&mut self, d: CalDate, cx: &mut Context<Self>) {
    // Giorno scelto: la sua settimana è evidenziata e il mese mostrato lo contiene.
    pub fn set_selected(&mut self, d: Option<CalDate>, cx: &mut Context<Self>) {
    pub fn set_today(&mut self, d: CalDate, cx: &mut Context<Self>) {
    pub fn set_marks(&mut self, mut marks: Vec<(CalDate, usize)>, cx: &mut Context<Self>) {
    pub fn set_labels(&mut self, labels: CalLabels, cx: &mut Context<Self>) {
    pub fn month(&self) -> CalDate {
```

### `MiniMonthEvent`

`kosmos::MiniMonthEvent` · `crates/kosmos/src/modules/calendar/mini.rs`

```rust
pub enum MiniMonthEvent {
    /// Clic su un giorno.
    Select(CalDate),
    /// ◀ ▶: il mese mostrato è cambiato.
    Navigate(CalDate),
}
```

### `month_grid`

`kosmos::month_grid` · `crates/kosmos/src/modules/calendar/geom.rs`

Le 42 date (6 settimane da lunedì) che coprono il mese di `anchor`.

```rust
pub fn month_grid(anchor: CalDate) -> [CalDate; 42] {
```

### `NavHistory`

`kosmos::NavHistory` · `crates/kosmos/src/modules/history.rs`

Pila di rotte con indietro e avanti, come la cronologia di un browser. Non è mai vuota: ha sempre una rotta corrente.

```rust
pub struct NavHistory<R> {
}  // campi non pub omessi
    pub fn new(start: R) -> Self {
    // `max_depth` è il numero massimo di rotte tenute (almeno 1).
    pub fn with_depth(start: R, max_depth: usize) -> Self {
    pub fn current(&self) -> &R {
    pub fn can_back(&self) -> bool {
    pub fn can_forward(&self) -> bool {
    // Va a una rotta nuova: scarta l'«avanti» e, se supera il tetto, la rotta più vecchia. Una rotta uguale alla
    pub fn push(&mut self, route: R) -> bool {
    // Sostituisce la rotta corrente senza toccare né indietro né avanti (redirect, rotta rinominata).
    pub fn replace(&mut self, route: R) {
    // Torna alla rotta precedente e la restituisce; `None` se non si può.
    pub fn back(&mut self) -> Option<&R> {
    pub fn forward(&mut self) -> Option<&R> {
    // Rotte da indietro-più-lontana a corrente (per un menu «cronologia»), con l'indice della corrente.
    pub fn routes(&self) -> (impl Iterator<Item = &R>, usize) {
    pub fn len(&self) -> usize {
    pub fn is_empty(&self) -> bool {
```

### `next_item`

`kosmos::next_item` · `crates/kosmos/src/modules/timeline/logic.rs`

La voce «prossima»: nel primo giorno marcato `today`, la prima che comincia da `now` (minuto del giorno) in poi; a fine giornata, nessuna. Le voci senza `minute` non partecipano. Restituisce l'`id`.

```rust
pub fn next_item(days: &[TimelineDay], now: i32) -> Option<SharedString> {
```

### `now_line_index`

`kosmos::now_line_index` · `crates/kosmos/src/modules/timeline/logic.rs`

Posizione della riga «ora»: indice della prima voce che comincia da `minute` in poi (`items.len()` se non c'è). Le voci senza `minute` non decidono: se tutte quelle con orario sono passate, la riga va prima di loro.

```rust
pub fn now_line_index(items: &[TimelineItem], minute: i32) -> usize {
```

### `NumberSpec`

`kosmos::NumberSpec` · `crates/kosmos/src/modules/settings_controls.rs`

Parametri di un campo numerico di impostazioni. I valori viaggiano come `f32` (come [`SettingValue::Number`]).

```rust
pub struct NumberSpec {
    pub value: f32,
    pub min: f32,
    pub max: f32,
    pub step: f32,
    pub decimals: usize,
    pub unit: Option<SharedString>,
}  // campi non pub omessi
    pub fn new(value: f32, min: f32, max: f32, step: f32) -> Self {
    // Cifre decimali mostrate e conservate.
    pub fn decimals(mut self, d: usize) -> Self {
    pub fn unit(mut self, u: impl Into<SharedString>) -> Self {
```

### `on_navigate`

`kosmos::on_navigate` · `crates/kosmos/src/modules/navigation.rs`

Gestori dell'app per `Back` e `Forward`. Chi ascolta decide se si può (`NavHistory::back` è `None` al capolinea).

```rust
pub fn on_navigate(
    cx: &mut App,
    on_back: impl Fn(&mut Window, &mut App) + 'static,
    on_forward: impl Fn(&mut Window, &mut App) + 'static,
) {
```

### `on_toggle_side_dock`

`kosmos::on_toggle_side_dock` · `crates/kosmos/src/modules/side_dock.rs`

Gestore dell'app per [`ToggleSideDock`] (rimandato come la palette: l'azione arriva durante l'aggiornamento della finestra).

```rust
pub fn on_toggle_side_dock(cx: &mut App, f: impl Fn(&mut Window, &mut App) + 'static) {
```

### `Page`

`kosmos::Page` · `crates/kosmos/src/modules/page.rs`

Pagina: intestazione (eyebrow, titolo, sottotitolo, azioni) e corpo scorrevole di larghezza leggibile. Gli stati vuoto, caricamento ed errore si disegnano al posto dei figli.

```rust
pub struct Page {
}  // campi non pub omessi
    pub fn new(title: impl Into<SharedString>) -> Self {
    pub fn eyebrow(mut self, e: impl Into<SharedString>) -> Self {
    pub fn subtitle(mut self, s: impl Into<SharedString>) -> Self {
    pub fn action(mut self, a: impl IntoElement) -> Self {
    pub fn state(mut self, s: PageState) -> Self {
    // Pagina senza intestazione: parte direttamente dal contenuto (dashboard già titolata dalle sue card). Titolo, eyebrow,
    pub fn headless(mut self) -> Self {
    // Pagina a tutta altezza: l'intestazione resta ferma e il corpo riempie il resto della finestra senza scorrere. Serve
    pub fn fill(mut self) -> Self {
```

### `PageHeader`

`kosmos::PageHeader` · `crates/kosmos/src/modules/page_header.rs`

Intestazione di pagina da sola: occhiello, titolo, sottotitolo a sinistra, azioni a destra. È quella che `Page` usa al suo interno; serve quando la pagina non è una `Page` (corpo e scorrimento propri) ma la testata deve essere la stessa. Margini, distanza, a-capo delle azioni e peso del sottotitolo vengono dal tema (`page_header_*`, `page_*_text`).

```rust
pub struct PageHeader {
}  // campi non pub omessi
    pub fn new(title: impl Into<SharedString>) -> Self {
    pub fn eyebrow(mut self, e: impl Into<SharedString>) -> Self {
    pub fn subtitle(mut self, s: impl Into<SharedString>) -> Self {
    // Freccia indietro davanti al titolo, con l'etichetta della pagina precedente («Progetti»): per le pagine di
    pub fn back(mut self, label: impl Into<SharedString>, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    pub fn action(mut self, a: impl IntoElement) -> Self {
```

### `PageState`

`kosmos::PageState` · `crates/kosmos/src/modules/page.rs`

Cosa mostra il corpo della pagina.

```rust
pub enum PageState {
    Ready,
    Loading,
    Empty { title: SharedString, detail: Option<SharedString>, action: Option<AnyElement> },
    Error { title: SharedString, detail: Option<SharedString>, retry: Option<AnyElement> },
}
    pub fn empty(title: impl Into<SharedString>) -> Self {
    pub fn error(title: impl Into<SharedString>) -> Self {
    // Spiegazione sotto il titolo (vale per vuoto ed errore).
    pub fn detail(mut self, d: impl Into<SharedString>) -> Self {
    // Azione offerta (vale per vuoto ed errore): di solito un `Button`.
    pub fn action(mut self, a: impl IntoElement) -> Self {
```

### `PANE_CENTER_MIN` (`CENTER_MIN`)

`kosmos::PANE_CENTER_MIN` · `crates/kosmos/src/modules/three_pane_resize.rs`

Larghezza minima del centro: i laterali non lo schiacciano sotto questa misura.

```rust
pub const CENTER_MIN: f32 = 320.;
```

### `pane_width`

`kosmos::pane_width` · `crates/kosmos/src/modules/three_pane.rs`

Larghezza di un pannello laterale: `open` se aperto, la striscia di `COLLAPSED_W` se compresso.

```rust
pub fn pane_width(collapsed: bool, open: Pixels) -> Pixels {
```

### `PaneEdge`

`kosmos::PaneEdge` · `crates/kosmos/src/modules/three_pane.rs`

Lato del pannello: dice quale icona di pannello mostrare nel bottone che comprime/espande.

```rust
pub enum PaneEdge {
    Left,
    Right,
}
```

### `Panel`

`kosmos::Panel` · `crates/kosmos/src/modules/workbench/panels.rs`

Slot generico della griglia dei risultati (risultato, grafico 2D, scena 3D, considerazioni, passaggi…): titolo, icona, nota a destra e un [`ResultView`]. Larghezza predefinita: tutta la riga stretto, metà da `bp_md`.

```rust
pub struct Panel {
}  // campi non pub omessi
    pub fn new(title: impl Into<SharedString>, view: ResultView) -> Self {
    // Pannello senza intestazione: solo il corpo nella card (titolo vuoto; nelle schede compare col titolo vuoto).
    pub fn untitled(view: ResultView) -> Self {
    pub fn icon(mut self, i: impl Into<IconSource>) -> Self {
    // Nota in piccolo accanto al titolo («dal motore»).
    pub fn note(mut self, n: impl Into<SharedString>) -> Self {
    // Colonne su 12 (o uno `Span` per breakpoint): `Span::new(12).lg(5)` = tutta riga stretto, 5/12 da `bp_lg`.
    pub fn span(mut self, s: impl Into<Span>) -> Self {
    // Righe della griglia occupate (di serie 1): un pannello alto accanto a due corti non lascia vuoto sotto.
    pub fn row_span(mut self, n: u16) -> Self {
    // Posizione del pannello da `bp` in su (chiave come `order` di CSS, di serie 0; vedi [`Col::order_at`]): a 1024 px
    pub fn order_at(mut self, bp: Breakpoint, key: i32) -> Self {
    // Pillola nell'intestazione, a destra del titolo (es. uno stato: «verificato»).
    pub fn badge(mut self, text: impl Into<SharedString>, tone: Tone) -> Self {
    // Icona davanti al testo della pillola di `badge` (es. una spunta per «verificato»); senza `badge` non si vede.
    pub fn badge_icon(mut self, name: impl Into<IconSource>) -> Self {
    // Altezza del corpo al posto di quella predefinita.
    pub fn body_height(mut self, h: Pixels) -> Self {
```

### `PANEL_DEFAULT`

`kosmos::PANEL_DEFAULT` · `crates/kosmos/src/modules/canvas_workspace/logic.rs`

Larghezza iniziale, minima e massima del pannello sinistro affiancato al canvas (px).

```rust
pub const PANEL_DEFAULT: f32 = 320.;
```

### `PANEL_MAX`

`kosmos::PANEL_MAX` · `crates/kosmos/src/modules/canvas_workspace/logic.rs`

```rust
pub const PANEL_MAX: f32 = 480.;
```

### `PANEL_MIN`

`kosmos::PANEL_MIN` · `crates/kosmos/src/modules/canvas_workspace/logic.rs`

```rust
pub const PANEL_MIN: f32 = 240.;
```

### `panel_mode`

`kosmos::panel_mode` · `crates/kosmos/src/modules/canvas_workspace/logic.rs`

Cassetto sotto `below` px di finestra, affiancato da `below` in su.

```rust
pub fn panel_mode(width: f32, below: f32) -> PanelPlacement {
```

### `PanelMode`

`kosmos::PanelMode` · `crates/kosmos/src/modules/workbench/plan.rs`

Come si mostrano i pannelli dei risultati.

```rust
pub enum PanelMode {
    /// Griglia a 12 colonne.
    Grid,
    /// Una scheda per pannello (sotto `Shape::compact_below`).
    Tabs,
}
```

### `PanelPlacement`

`kosmos::PanelPlacement` · `crates/kosmos/src/modules/canvas_workspace/logic.rs`

Come si mostra il pannello sinistro.

```rust
pub enum PanelPlacement {
    /// Affiancato al canvas, ridimensionabile con la maniglia.
    Docked,
    /// Sopra il canvas, con velo cliccabile e pulsante di chiusura.
    Drawer,
}
```

### `Pin`

`kosmos::Pin` · `crates/kosmos/src/modules/lay.rs`

Dove si appoggia. Un [`Layer::pin`](crate::Layer::pin) dentro il suo genitore (`absolute` con i bordi indicati).

```rust
pub enum Pin {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    /// Su tutta l'area del genitore.
    Fill,
}
```

### `place_coach`

`kosmos::place_coach` · `crates/kosmos/src/modules/tour/place.rs`

Mette una scheda di dimensione `card` sul lato `want` di `target`. Se non c'è spazio passa al lato opposto; se non ce n'è da nessuna parte, sceglie quello con più spazio. Poi la tiene dentro la finestra con `margin` dai bordi. `window` è l'area utile (la finestra meno gli ingombri del guscio, es. il dock in basso).

```rust
pub fn place_coach(target: Bounds<Pixels>, card: Size<Pixels>, want: Placement, window: Size<Pixels>, gap: Pixels, margin: Pixels) -> Coach {
```

### `Readout`

`kosmos::Readout` · `crates/kosmos/src/modules/workbench/types.rs`

Lettura sopra il risultato; senza `value` né `text` è il valore ignoto («—»). L'unità si vede accanto al valore.

```rust
pub struct Readout {
    pub label: SharedString,
    pub value: Option<f64>,
    pub text: Option<SharedString>,
    pub unit: SharedString,
}  // campi non pub omessi
    pub fn new(label: impl Into<SharedString>, value: Option<f64>, unit: impl Into<SharedString>) -> Self {
    // Lettura testuale («verificato», «min (−1, −1/e)»); testo vuoto = ignoto.
    pub fn text(label: impl Into<SharedString>, text: impl Into<SharedString>, unit: impl Into<SharedString>) -> Self {
```

### `Reel`

`kosmos::Reel` · `crates/kosmos/src/modules/scroll.rs`

Nastro che scorre. Orizzontale (`flex flex_row id overflow_x_scroll`).

```rust
pub struct Reel(Lay);
    pub fn new(id: impl Into<ElementId>) -> Self {
```

### `remap_category`

`kosmos::remap_category` · `crates/kosmos/src/modules/tool_grid/plan.rs`

Il filtro di categoria dopo un cambio di catalogo: stessa categoria (per id) nella nuova lista, `None` se non c'è più.

```rust
pub fn remap_category(old: &[ToolCategory], new: &[ToolCategory], selected: Option<usize>) -> Option<usize> {
```

### `ResultTab`

`kosmos::ResultTab` · `crates/kosmos/src/modules/workbench/types.rs`

```rust
pub struct ResultTab {
    pub title: Option<SharedString>,
    pub view: ResultView,
}  // campi non pub omessi
```

### `ResultView`

`kosmos::ResultView` · `crates/kosmos/src/modules/workbench/types.rs`

```rust
pub enum ResultView {
    Plot(Entity<PlotState>),
    Table(Entity<DataTable>),
    Steps(Vec<Step>),
    Custom(AnyView),
}
    // Tabella già pronta di stringhe con intestazioni (scheda `Tabella`); per dati numerici o grandi un `DataTable` proprio.
    pub fn strings<H: Into<SharedString>, T: Into<SharedString>>(headers: impl IntoIterator<Item = H>, rows: Vec<Vec<T>>, window: &mut Window, cx: &mut App) -> Self {
    // Scheda con titolo proprio al posto di quello di default.
    pub fn titled(self, title: impl Into<SharedString>) -> ResultTab {
```

### `RIGHT_W`

`kosmos::RIGHT_W` · `crates/kosmos/src/modules/three_pane.rs`

```rust
pub const RIGHT_W: f32 = 312.;
```

### `Risk`

`kosmos::Risk` · `crates/kosmos/src/modules/settings_schema/mod.rs`

```rust
pub struct Risk {
    pub level: RiskLevel,
    pub text: Option<SharedString>,
}  // campi non pub omessi
    pub fn new(level: RiskLevel) -> Self {
    pub fn text(mut self, t: impl Into<SharedString>) -> Self {
```

### `RiskLevel`

`kosmos::RiskLevel` · `crates/kosmos/src/modules/settings_schema/mod.rs`

```rust
pub enum RiskLevel {
    None,
    Low,
    Medium,
    High,
}
    pub fn tone(self) -> Tone {
```

### `Row`

`kosmos::Row` · `crates/kosmos/src/modules/flex.rs`

Riga di figli (`div().flex()`): senza distanza e con i figli stirati in altezza finché non si sceglie (`.gap(Spacing::S2).items(Items::Center)`), come la forma più frequente nelle app.

```rust
pub struct Row(Lay);
    pub fn new() -> Self {
```

### `safe_insets`

`kosmos::safe_insets` · `crates/kosmos/src/modules/safe_area.rs`

I margini dati con [`set_safe_insets`]; zero se l'app non ne ha dati.

```rust
pub fn safe_insets(window: &Window, cx: &App) -> Edges<Pixels> {
```

### `SafeArea`

`kosmos::SafeArea` · `crates/kosmos/src/modules/safe_area.rs`

Contenitore che rientra il contenuto dei margini sicuri della finestra. Si veste come un `div`: il fondo dato qui copre tutto, margini compresi. Il padding è quello dei margini: un padding proprio va sul figlio. Annidata in un'altra `SafeArea` non aggiunge niente. `SafeArea::new().size_full().bg(p.bg).child(vista)`, con `set_safe_insets(..)` quando cambiano.

```rust
pub struct SafeArea {
}  // campi non pub omessi
    pub fn new() -> Self {
    // Riempie il genitore (`size_full`) disponendo i figli in colonna flessibile.
    pub fn fill(mut self) -> Self {
```

### `SchemaEvent`

`kosmos::SchemaEvent` · `crates/kosmos/src/modules/settings_schema/mod.rs`

```rust
pub enum SchemaEvent {
    /// Valore chiesto: non alza il rischio, o il gesto è stato concesso con [`SettingsSchema::confirm`].
    Change { key: SharedString, value: SettingValue },
    /// Il valore alzerebbe il rischio: l'app chiede il gesto e chiude con [`SettingsSchema::confirm`].
    ConfirmRequested { key: SharedString, value: SettingValue, gesture: Gesture },
    /// «Ripristina» su una voce della cronologia.
    Rollback { key: SharedString, id: SharedString },
}
```

### `SchemaLabels`

`kosmos::SchemaLabels` · `crates/kosmos/src/modules/settings_schema/labels.rs`

```rust
pub struct SchemaLabels {
    pub scope_all: SharedString,
    pub scope_host: SharedString,
    pub scope_project: SharedString,
    pub scope_live: SharedString,
    pub origin_default: SharedString,
    pub origin: SharedString,
    pub scopes: SharedString,
    pub risk_none: SharedString,
    pub risk_low: SharedString,
    pub risk_medium: SharedString,
    pub risk_high: SharedString,
    pub gesture_confirm: SharedString,
    pub gesture_fingerprint: SharedString,
    pub gesture_passkey: SharedString,
    pub pending: SharedString,
    pub history: SharedString,
    pub rollback: SharedString,
    pub loosened_one: SharedString,
    pub loosened: SharedString,
}  // campi non pub omessi
    pub fn italian() -> Self {
    pub fn english() -> Self {
```

### `SchemaSection`

`kosmos::SchemaSection` · `crates/kosmos/src/modules/settings_schema/mod.rs`

```rust
pub struct SchemaSection {
    pub title: SharedString,
    pub description: Option<SharedString>,
    pub specs: Vec<SettingSpec>,
}  // campi non pub omessi
    pub fn new(title: impl Into<SharedString>, specs: Vec<SettingSpec>) -> Self {
    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
```

### `scrim_rects`

`kosmos::scrim_rects` · `crates/kosmos/src/modules/tour/place.rs`

I quattro rettangoli del velo attorno a `hole` (alto, basso, sinistra, destra), contenuti nella finestra: il bersaglio resta scoperto, senza sfocatura.

```rust
pub fn scrim_rects(hole: Bounds<Pixels>, window: Size<Pixels>) -> [Bounds<Pixels>; 4] {
```

### `Scroll`

`kosmos::Scroll` · `crates/kosmos/src/modules/scroll.rs`

Colonna che scorre. Verticale (`flex flex_col id overflow_y_scroll`): dentro una colonna di altezza data va con `.grow().no_min_h()`; da sola si ferma a `.max_h(..)`.

```rust
pub struct Scroll(Lay);
    pub fn new(id: impl Into<ElementId>) -> Self {
```

### `Section`

`kosmos::Section` · `crates/kosmos/src/modules/shell.rs`

Sezione di navigazione del guscio.

```rust
pub struct Section {
    pub id: SharedString,
    pub label: SharedString,
    pub icon: IconSource,
    pub badge: Option<SharedString>,
    pub separated: bool,
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, icon: impl Into<IconSource>) -> Self {
    pub fn badge(mut self, b: impl Into<SharedString>) -> Self {
    // Una linea sottile sopra questa sezione nel rail: separa i gruppi (es. lavoro / profilo e impostazioni).
    pub fn separated(mut self) -> Self {
```

### `set_safe_insets`

`kosmos::set_safe_insets` · `crates/kosmos/src/modules/safe_area.rs`

Margini sicuri di `window`, in pixel logici. Ridisegna la finestra solo se cambiano.

```rust
pub fn set_safe_insets(insets: Edges<Pixels>, window: &mut Window, cx: &mut App) {
```

### `SettingChanged`

`kosmos::SettingChanged` · `crates/kosmos/src/modules/settings_form.rs`

Evento del modulo: la riga `id` ha ora `value`.

```rust
pub struct SettingChanged {
    pub id: SharedString,
    pub value: SettingValue,
}  // campi non pub omessi
```

### `SettingControl`

`kosmos::SettingControl` · `crates/kosmos/src/modules/settings_form.rs`

Controllo di una riga di impostazioni. Gli stati di campo e slider li possiede l'app (come altrove in Kosmos); interruttore, scelta, numero, lista e azione li tiene il modulo, salvo [`SettingRow::controlled`].

```rust
pub enum SettingControl {
    Switch(bool),
    /// Etichette e indice selezionato.
    Choice(Vec<SharedString>, usize),
    Text(Entity<InputState>),
    Slider(Entity<SliderState>),
    /// Pulsante con etichetta: l'evento è [`SettingValue::Clicked`].
    Action(SharedString),
    /// Campo numerico con «−» e «+», minimo, massimo e passo: l'evento è [`SettingValue::Number`].
    Number(NumberSpec),
    /// Elenco di voci di testo con «togli» su ciascuna e un campo (stato dell'app) per aggiungerne: Invio o «Aggiungi».
    /// Una voce vuota o già presente non si aggiunge. L'evento è [`SettingValue::List`] con l'elenco intero.
    List(Vec<SharedString>, Entity<InputState>),
    /// Pulsante la cui azione richiede tempo: al clic passa a «in corso» ed emette [`SettingValue::Clicked`]; l'app
    /// chiude con [`SettingsForm::set_task`] o lascia fare a [`SettingsForm::run_task`]. Esito e errore stanno sulla riga.
    Task(SharedString, TaskState),
    /// Via d'uscita per i casi rari: l'app disegna il controllo (ridisegnato a ogni fotogramma).
    Custom(CustomControl),
}
    pub fn custom(f: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
    pub fn task(label: impl Into<SharedString>) -> Self {
```

### `SettingRow`

`kosmos::SettingRow` · `crates/kosmos/src/modules/settings_form.rs`

```rust
pub struct SettingRow {
    pub id: SharedString,
    pub label: SharedString,
    pub description: Option<SharedString>,
    pub control: SettingControl,
    pub controlled: bool,
    pub meta: Option<CustomControl>,
    pub below: Option<CustomControl>,
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, control: SettingControl) -> Self {
    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
    // Stato posseduto dall'app (vale per `Switch`, `Choice`, `Number`, `List`, `Task`): clic ed evento ci sono, la
    pub fn controlled(mut self) -> Self {
    pub fn meta(mut self, f: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
    pub fn below(mut self, f: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
```

### `SettingScope`

`kosmos::SettingScope` · `crates/kosmos/src/modules/settings_schema/mod.rs`

```rust
pub enum SettingScope {
    All,
    Host,
    Project,
    /// Vale per la sessione in corso, senza riavvio.
    Live,
}
```

### `SettingsForm`

`kosmos::SettingsForm` · `crates/kosmos/src/modules/settings_form.rs`

Sezioni con titolo e descrizione, righe «etichetta a sinistra, controllo a destra» in una card, larghezza leggibile.

```rust
pub struct SettingsForm {
}  // campi non pub omessi
    pub fn new(sections: Vec<SettingsSection>, window: &mut Window, cx: &mut Context<Self>) -> Self {
    // Valore corrente di una riga (`None` per id ignoto; i campi di testo e gli slider si leggono dai loro stati).
    pub fn value(&self, id: &str) -> Option<SettingValue> {
    // L'app imposta il valore di una riga (`Bool`, `Index`, `Number`, `List`): serve alle righe [`SettingRow::controlled`]
    pub fn set_value(&mut self, id: &str, value: SettingValue, cx: &mut Context<Self>) {
```

### `SettingSpec`

`kosmos::SettingSpec` · `crates/kosmos/src/modules/settings_schema/mod.rs`

Voce di catalogo. `control` dà il tipo e il valore efficace iniziale; `default` è il valore dello schema. Rischio e gesto valgono per i controlli con valore leggibile (`Switch`, `Choice`, `Number`, `List`): testo e cursore cambiano da soli nel loro stato, per loro il rischio si calcola sul default.

```rust
pub struct SettingSpec {
}  // campi non pub omessi
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>, control: SettingControl, default: SettingValue) -> Self {
    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
    pub fn scopes(mut self, s: impl IntoIterator<Item = SettingScope>) -> Self {
    pub fn origin(mut self, o: ValueOrigin) -> Self {
    pub fn risk(mut self, f: impl Fn(&SettingValue) -> Risk + 'static) -> Self {
    // Costo del valore, testo dell'app («≈ 0,02 € l'ora»), accanto al rischio.
    pub fn cost(mut self, c: impl Into<SharedString>) -> Self {
    pub fn gesture(mut self, g: Gesture) -> Self {
    pub fn history(mut self, h: Vec<HistoryEntry>) -> Self {
```

### `SettingsSchema`

`kosmos::SettingsSchema` · `crates/kosmos/src/modules/settings_schema/mod.rs`

Da schema: [`SettingsForm`] con righe controllate e i dati del catalogo accanto al valore.

```rust
pub struct SettingsSchema {
}  // campi non pub omessi
    pub fn new(sections: Vec<SchemaSection>, window: &mut Window, cx: &mut Context<Self>) -> Self {
    // Esito del gesto chiesto con [`SchemaEvent::ConfirmRequested`]: concesso emette [`SchemaEvent::Change`] col
    pub fn confirm(&mut self, key: &str, granted: bool, cx: &mut Context<Self>) {
    // L'app fissa il valore efficace e la sua origine (dopo un `Change`, un ripristino o un ricaricamento).
    pub fn set_value(&mut self, key: &str, value: SettingValue, origin: ValueOrigin, cx: &mut Context<Self>) {
    pub fn set_history(&mut self, key: &str, history: Vec<HistoryEntry>, cx: &mut Context<Self>) {
    // Valore efficace noto (quello iniziale del controllo o l'ultimo di [`Self::set_value`]).
    pub fn value(&self, key: &str) -> Option<&SettingValue> {
    // Valore in attesa del gesto.
    pub fn pending(&self, key: &str) -> Option<&SettingValue> {
    // Chiavi delle impostazioni allentate: rischio del valore efficace sopra quello del default.
    pub fn loosened(&self) -> Vec<SharedString> {
    pub fn form(&self) -> &Entity<SettingsForm> {
```

### `SettingsSection`

`kosmos::SettingsSection` · `crates/kosmos/src/modules/settings_form.rs`

```rust
pub struct SettingsSection {
    pub title: SharedString,
    pub description: Option<SharedString>,
    pub rows: Vec<SettingRow>,
}  // campi non pub omessi
    pub fn new(title: impl Into<SharedString>, rows: Vec<SettingRow>) -> Self {
    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
```

### `SettingValue`

`kosmos::SettingValue` · `crates/kosmos/src/modules/settings_form.rs`

```rust
pub enum SettingValue {
    Bool(bool),
    Index(usize),
    Text(String),
    Number(f32),
    /// Elenco intero dopo un'aggiunta o una rimozione.
    List(Vec<String>),
    Clicked,
}
```

### `shell_layout`

`kosmos::shell_layout` · `crates/kosmos/src/modules/layout.rs`

Rail a sinistra da `dock_below` in su, dock in basso sotto (la soglia è `Shape::dock_below`).

```rust
pub fn shell_layout(width: Pixels, dock_below: Pixels) -> ShellLayout {
```

### `ShellLayout`

`kosmos::ShellLayout` · `crates/kosmos/src/modules/layout.rs`

Come il guscio dispone la navigazione.

```rust
pub enum ShellLayout {
    Rail,
    Dock,
}
```

### `SIDE_DOCK_MAX`

`kosmos::SIDE_DOCK_MAX` · `crates/kosmos/src/modules/side_dock.rs`

```rust
pub const SIDE_DOCK_MAX: f32 = 640.;
```

### `SIDE_DOCK_MIN`

`kosmos::SIDE_DOCK_MIN` · `crates/kosmos/src/modules/side_dock.rs`

Limiti del trascinamento in px.

```rust
pub const SIDE_DOCK_MIN: f32 = 280.;
```

### `SIDE_DOCK_W`

`kosmos::SIDE_DOCK_W` · `crates/kosmos/src/modules/side_dock.rs`

Larghezza di partenza del dock in px.

```rust
pub const SIDE_DOCK_W: f32 = 344.;
```

### `Sidebar`

`kosmos::Sidebar` · `crates/kosmos/src/modules/flow.rs`

Aside a larghezza fissa `side_w` + contenuto che prende il resto. Quando il contenuto scenderebbe sotto metà della larghezza del **contenitore** l'aside passa sopra (a tutta larghezza). `.aside_right()` mette l'aside a destra.

```rust
pub struct Sidebar {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, side_w: Pixels) -> Self {
    pub fn aside(mut self, c: impl IntoElement) -> Self {
    pub fn main(mut self, c: impl IntoElement) -> Self {
    pub fn aside_right(mut self) -> Self {
```

### `sidebar_stacked`

`kosmos::sidebar_stacked` · `crates/kosmos/src/modules/flow.rs`

`true` se un [`Sidebar`] largo `width` con aside largo almeno `side_w` deve impilare: il contenuto principale avrebbe meno di metà della larghezza (Every Layout: «va sotto quando manca spazio»). Larghezze non finite o nulle impilano.

```rust
pub fn sidebar_stacked(width: Pixels, side_w: Pixels, gap: Pixels) -> bool {
```

### `SideDock`

`kosmos::SideDock` · `crates/kosmos/src/modules/side_dock.rs`

Dock destro: contenuto a destra del guscio con maniglia di trascinamento sul bordo sinistro. `open(false)` non disegna nulla. La larghezza data da [`SideDock::width`] è quella salvata dall'app; durante il trascinamento vale quella dell'utente e, al rilascio, [`SideDock::on_resize`] riceve il valore da salvare.

```rust
pub struct SideDock {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>) -> Self {
    pub fn open(mut self, open: bool) -> Self {
    // Larghezza in px salvata dall'app (default [`SIDE_DOCK_W`]).
    pub fn width(mut self, w: f32) -> Self {
    // Limiti del trascinamento in px (default [`SIDE_DOCK_MIN`], [`SIDE_DOCK_MAX`]).
    pub fn limits(mut self, min: f32, max: f32) -> Self {
    // Al rilascio della maniglia: la larghezza in px da salvare.
    pub fn on_resize(mut self, f: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
    pub fn content(mut self, c: impl IntoElement) -> Self {
```

### `SidePane`

`kosmos::SidePane` · `crates/kosmos/src/modules/three_pane.rs`

Un pannello laterale comprimibile. Lo stato (`collapsed`) lo possiede la vista: `on_toggle` lo inverte. Aperto mostra intestazione (titolo, azioni, bottone di compressione) e `body`; compresso mostra la striscia con il bottone di espansione e le voci `mini` (icone, tessere) una sotto l'altra.

```rust
pub struct SidePane {
}  // campi non pub omessi
    // Pannello di sinistra, largo `LEFT_W` da aperto.
    pub fn left(id: impl Into<SharedString>, title: impl Into<SharedString>, body: impl IntoElement) -> Self {
    // Pannello di destra, largo `RIGHT_W` da aperto.
    pub fn right(id: impl Into<SharedString>, title: impl Into<SharedString>, body: impl IntoElement) -> Self {
    pub fn collapsed(mut self, c: bool) -> Self {
    // Larghezza da aperto, al posto del default.
    pub fn width(mut self, w: Pixels) -> Self {
    // Rende il pannello ridimensionabile con la maniglia (serve l'`id` del `ThreePane`): larghezza da aperto fra
    pub fn resizable(mut self, min: f32, max: f32) -> Self {
    // Suggerimento del bottone di compressione (testo dell'app).
    pub fn toggle_tooltip(mut self, t: impl Into<SharedString>) -> Self {
    // Azione nell'intestazione, prima del bottone di compressione.
    pub fn header_action(mut self, a: impl IntoElement) -> Self {
    // Voce della striscia compressa (di norma un `IconButton` o un `IconTile`).
    pub fn mini(mut self, m: impl IntoElement) -> Self {
    // Un separatore sottile fra gruppi di voci della striscia.
    pub fn mini_separator(mut self) -> Self {
    pub fn on_toggle(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
```

### `SideSize`

`kosmos::SideSize` · `crates/kosmos/src/modules/three_pane_resize.rs`

Un laterale ridimensionabile: larghezza richiesta e limiti.

```rust
pub struct SideSize {
    pub width: f32,
    pub min: f32,
    pub max: f32,
}  // campi non pub omessi
```

### `Spacer`

`kosmos::Spacer` · `crates/kosmos/src/modules/boxes.rs`

Prende lo spazio libero del genitore (`div().flex_1()`): vuoto spinge i fratelli ai lati, con figli è la parte che cresce (`.no_min_w()` perché il testo tronchi invece di allargare la riga).

```rust
pub struct Spacer(Lay);
    pub fn new() -> Self {
```

### `Span`

`kosmos::Span` · `crates/kosmos/src/modules/grid12.rs`

Colonne occupate (su 12) per breakpoint: `Span::new(12).md(8).xl(6)` vale 12 sotto `md`, 8 da `md`, 6 da `xl`. Un breakpoint non impostato eredita quello più piccolo; il risultato è sempre fra 1 e 12.

```rust
pub struct Span {
}  // campi non pub omessi
    pub fn new(n: u16) -> Self {
    pub fn sm(mut self, n: u16) -> Self {
    pub fn md(mut self, n: u16) -> Self {
    pub fn lg(mut self, n: u16) -> Self {
    pub fn xl(mut self, n: u16) -> Self {
    // Colonne a questo breakpoint.
    pub fn at(&self, bp: Breakpoint) -> u16 {
```

### `Stack`

`kosmos::Stack` · `crates/kosmos/src/modules/flex.rs`

Colonna di blocchi a tutta larghezza con `Shape::gutter` fra l'uno e l'altro. `.gap(..)` cambia la distanza, `.hug()` toglie la larghezza piena (`div().flex().flex_col()` senza `w_full`).

```rust
pub struct Stack(Lay);
    pub fn new() -> Self {
    // La colonna prende la larghezza del contenuto invece di quella del genitore.
    pub fn hug(mut self) -> Self {
```

### `Step`

`kosmos::Step` · `crates/kosmos/src/modules/workbench/types.rs`

Un passaggio di calcolo. `badge` è una pillola libera accanto al titolo; `verified` è l'esito della verifica numerica (`None` = non richiesta) e, senza `badge`, si disegna come pillola coi testi di `WorkbenchLabels`.

```rust
pub struct Step {
    pub title: SharedString,
    pub detail: SharedString,
    pub verified: Option<bool>,
    pub badge: Option<(SharedString, Tone)>,
}  // campi non pub omessi
    pub fn new(title: impl Into<SharedString>, detail: impl Into<SharedString>) -> Self {
    // Pillola accanto al titolo, con il testo e il tono scelti dall'app (vince su `verified`).
    pub fn badge(mut self, text: impl Into<SharedString>, tone: Tone) -> Self {
    // Comodità: pillola «verificato» (ok) o «non verificato» (avviso) coi testi di `WorkbenchLabels`.
    pub fn verified(mut self, ok: bool) -> Self {
```

### `Switcher`

`kosmos::Switcher` · `crates/kosmos/src/modules/flow.rs`

Riga che diventa colonna quando il **contenitore** è più stretto di `threshold`; in riga i figli si dividono la larghezza in parti uguali.

```rust
pub struct Switcher {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, threshold: Pixels) -> Self {
    pub fn child(mut self, c: impl IntoElement) -> Self {
    pub fn children<E: IntoElement>(mut self, cs: impl IntoIterator<Item = E>) -> Self {
```

### `switcher_stacked`

`kosmos::switcher_stacked` · `crates/kosmos/src/modules/flow.rs`

`true` se uno [`Switcher`] largo `width` con soglia `threshold` mostra una colonna invece di una riga.

```rust
pub fn switcher_stacked(width: Pixels, threshold: Pixels) -> bool {
```

### `TaskState`

`kosmos::TaskState` · `crates/kosmos/src/modules/settings_controls.rs`

Stato dell'azione lunga di una riga ([`SettingControl::Task`]): a riposo, in corso, esito, errore (il testo è dell'app).

```rust
pub enum TaskState {
    Idle,
    Running,
    Done(SharedString),
    Failed(SharedString),
}
    pub fn done(msg: impl Into<SharedString>) -> Self {
    pub fn failed(msg: impl Into<SharedString>) -> Self {
```

### `text_matches`

`kosmos::text_matches` · `crates/kosmos/src/modules/data_view.rs`

Filtro predefinito sul testo: la ricerca deve comparire (senza maiuscole) in almeno una cella di testo o di stato.

```rust
pub fn text_matches(cells: impl IntoIterator<Item = Cell>, query: &str) -> bool {
```

### `ThreePane`

`kosmos::ThreePane` · `crates/kosmos/src/modules/three_pane.rs`

Tre pannelli affiancati: due laterali comprimibili e un centro che prende lo spazio rimasto. I pannelli stanno su `Card` senza margine interno; l'altezza è quella del contenitore.

```rust
pub struct ThreePane {
}  // campi non pub omessi
    pub fn new() -> Self {
    // Id stabile: serve alle maniglie dei pannelli `resizable`, che tengono le larghezze trascinate nella finestra.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
    // Soglia di larghezza del contenitore sotto cui i laterali diventano cassetti (default `Shape::compact_below`): restano le
    pub fn compact_below(mut self, w: Pixels) -> Self {
    // Cassetto già aperto la prima volta che il contenitore è compatto (poi decide l'utente): per anteprime e catture.
    pub fn drawer_initially(mut self, edge: PaneEdge) -> Self {
    // Larghezza minima del centro (default `CENTER_MIN`): i laterali non lo schiacciano.
    pub fn center_min(mut self, px: f32) -> Self {
    // Al rilascio di una maniglia: larghezze (px) scelte per sinistro e destro (`None` = mai trascinato). Qui l'app le salva
    pub fn on_resize_end(mut self, f: impl Fn(Option<f32>, Option<f32>, &mut Window, &mut App) + 'static) -> Self {
    pub fn left(mut self, p: SidePane) -> Self {
    // Contenuto del centro: sta sulla stessa superficie dei laterali.
    pub fn center(mut self, c: impl IntoElement) -> Self {
    pub fn right(mut self, p: SidePane) -> Self {
```

### `Timeline`

`kosmos::Timeline` · `crates/kosmos/src/modules/timeline/mod.rs`

La timeline. Senza stato dell'app: «mostra altro» vive in uno stato chiavato da `id`.

```rust
pub struct Timeline {
}  // campi non pub omessi
    pub fn new(days: Vec<TimelineDay>) -> Self {
    // Serve solo con più timeline nella stessa vista (stato di «mostra altro»).
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
    // Evidenzia la voce con questo `id` («adesso»).
    pub fn now(mut self, id: impl Into<SharedString>) -> Self {
    // Evidenzia la prima voce di oggi che comincia da `minute` in poi (vedi [`next_item`]); `now` ha la precedenza.
    pub fn upcoming(mut self, minute: i32) -> Self {
    // Mostra i primi `n` giorni e «Mostra altro» per il resto.
    pub fn max_days(mut self, n: usize) -> Self {
    // Riga dell'ora corrente nel giorno `today`: `label` (di solito «14:12») e un filo in accento fra la voce che finisce
    pub fn now_line(mut self, minute: i32, label: impl Into<SharedString>) -> Self {
    // Nasconde l'intestazione dei giorni: per una timeline di un solo giorno già titolato dalla card che la contiene.
    pub fn no_day_headers(mut self) -> Self {
    // Voci in forma piana, da lista: niente riquadro per voce, un quadratino di tinta davanti al dettaglio, la voce corrente
    pub fn plain(mut self) -> Self {
    // Briefing a colonne: un giorno per colonna, affiancate (di solito 7), con l'intestazione (numero grande in `label`,
    pub fn week_grid(mut self) -> Self {
    // Corsie orarie per giorno; `now_line` è la linea del momento. Ignora giorni e voci.
    pub fn hour_lanes(mut self, lanes: Vec<DayLane>) -> Self {
    // Stato vuoto (nessun giorno o nessuna voce) senza azione.
    pub fn empty(mut self, title: impl Into<SharedString>) -> Self {
    // Stato vuoto con un'azione (un `Button`).
    pub fn empty_action(mut self, title: impl Into<SharedString>, action: impl IntoElement) -> Self {
```

### `TimelineDay`

`kosmos::TimelineDay` · `crates/kosmos/src/modules/timeline/mod.rs`

Un giorno: intestazione (`label` «Oggi», `sub` «gio 12 nov») e voci, ordinate per `minute` quando c'è.

```rust
pub struct TimelineDay {
}  // campi non pub omessi
    pub fn new(label: impl Into<SharedString>, sub: impl Into<SharedString>) -> Self {
    // Il giorno corrente: intestazione in accento e sede della voce «prossima».
    pub fn today(mut self, t: bool) -> Self {
    pub fn items(mut self, items: impl IntoIterator<Item = TimelineItem>) -> Self {
```

### `TimelineItem`

`kosmos::TimelineItem` · `crates/kosmos/src/modules/timeline/mod.rs`

Una voce. `time` è il testo dell'ora («10:00–12:00»), `minute` l'inizio per ordinare e scegliere la prossima.

```rust
pub struct TimelineItem {
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
    pub fn time(mut self, t: impl Into<SharedString>) -> Self {
    // Minuto d'inizio nel giorno (0..1440): ordina le voci e fa scegliere la «prossima».
    pub fn minute(mut self, m: i32) -> Self {
    pub fn subtitle(mut self, s: impl Into<SharedString>) -> Self {
    // Etichetta del tipo in maiuscoletto accanto all'icona («Riunione», «Scadenza»).
    pub fn label(mut self, l: impl Into<SharedString>) -> Self {
    // Indice di `Palette::series`.
    pub fn tint(mut self, series: usize) -> Self {
    pub fn icon(mut self, i: impl Into<IconSource>) -> Self {
    // `Block` = a tinta, `Outline` = tratteggiata (da fare, proposta), `Emphasis` = piena con anello (scadenza).
    pub fn kind(mut self, k: EventKind) -> Self {
    // Voce già passata o completata: pallino pieno con spunta (tono `ok`), titolo attenuato, linea piena fino a qui.
    pub fn done(mut self, d: bool) -> Self {
    // Azione in fondo alla voce («Apri»).
    pub fn action(mut self, label: impl Into<SharedString>, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
```

### `ToggleSideDock`

`kosmos::ToggleSideDock` · `crates/kosmos/src/modules/side_dock.rs`

Apre o chiude il dock destro: l'app ascolta con [`on_toggle_side_dock`] e cambia il suo stato.

```rust
actions!(…, [ToggleSideDock])  // azione gpui
```

### `ToolCategory`

`kosmos::ToolCategory` · `crates/kosmos/src/modules/tool_grid/plan.rs`

Categoria di strumenti: sezione, chip di filtro e tinta delle sue card (di default `series(posizione)`; con [`ToolCategory::tint`] o [`ToolCategory::tone`] la sceglie l'app). L'ordine delle categorie è quello dato.

```rust
pub struct ToolCategory {
    pub id: SharedString,
    pub name: SharedString,
    pub description: SharedString,
    pub icon: crate::IconSource,
    pub tint: Option<Tint>,
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, name: impl Into<SharedString>, icon: impl Into<crate::IconSource>) -> Self {
    // Una riga accanto al titolo della sezione, prima del filetto.
    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
    // Tinta dal colore di serie `i` invece che dalla posizione.
    pub fn tint(mut self, i: usize) -> Self {
    // Tinta da un tono semantico.
    pub fn tone(mut self, t: Tone) -> Self {
```

### `ToolEntry`

`kosmos::ToolEntry` · `crates/kosmos/src/modules/tool_grid/plan.rs`

Uno strumento del launcher. `category` è l'`id` di una [`ToolCategory`].

```rust
pub struct ToolEntry {
    pub id: SharedString,
    pub name: SharedString,
    pub summary: SharedString,
    pub example: SharedString,
    pub category: SharedString,
    pub icon: crate::IconSource,
}  // campi non pub omessi
    pub fn new(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        category: impl Into<SharedString>,
        icon: impl Into<crate::IconSource>,
    ) -> Self {
    pub fn summary(mut self, s: impl Into<SharedString>) -> Self {
    pub fn example(mut self, e: impl Into<SharedString>) -> Self {
```

### `ToolGrid`

`kosmos::ToolGrid` · `crates/kosmos/src/modules/tool_grid/mod.rs`

Launcher: `tools` raggruppati in `categories` (la posizione della categoria dà la tinta), `recents` e `favorites` sono id in ordine di comparsa. Un clic su una card (o Invio) chiama `on_open(id)`; la stella chiama `on_toggle_favorite(id)` e l'app aggiorna i preferiti con [`ToolGrid::set_favorites`]. Frecce spostano la card attiva, Invio la apre, Esc azzera ricerca e filtro. Le colonne vengono dalla larghezza del contenitore.

```rust
pub struct ToolGrid {
}  // campi non pub omessi
    pub fn new(id: &'static str, tools: Vec<ToolEntry>, categories: Vec<ToolCategory>, window: &mut Window, cx: &mut Context<Self>) -> Self {
    // Testi di questo launcher (il lessico dell'istanza: «azione», «servizio»…); senza, valgono quelli di `set_labels`.
    pub fn set_labels(&mut self, labels: ToolGridLabels, window: &mut Window, cx: &mut Context<Self>) {
    pub fn on_open(&mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) {
    pub fn on_toggle_favorite(&mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) {
    // Nuovo catalogo: aggiorna voci e categorie conservando ricerca, filtro di categoria (per id: se la categoria non c'è più
    pub fn set_tools(&mut self, tools: Vec<ToolEntry>, categories: Vec<ToolCategory>, cx: &mut Context<Self>) {
    // Strumenti usati di recente, id dal più recente.
    pub fn set_recents(&mut self, ids: Vec<SharedString>, cx: &mut Context<Self>) {
    pub fn set_favorites(&mut self, ids: Vec<SharedString>, cx: &mut Context<Self>) {
    // Porta il cursore nel campo di ricerca (la scorciatoia «/» dell'app).
    pub fn focus_search(&self, window: &mut Window, cx: &mut Context<Self>) {
    // Con `true` la sezione Preferiti compare anche senza preferiti, con lo slot tratteggiato «aggiungi» (default: nascosta, come Recenti).
    pub fn show_empty_favorites(mut self, on: bool) -> Self {
    // Riga di suggerimenti in fondo (tasto, azione), es. `[("↑↓", "per muoverti"), ("↵", "per aprire")]`; i testi li dà l'app.
    pub fn hints(mut self, hints: impl IntoIterator<Item = (SharedString, SharedString)>) -> Self {
    pub fn favorites(&self) -> &[SharedString] {
```

### `Tour`

`kosmos::Tour` · `crates/kosmos/src/modules/tour/mod.rs`

```rust
pub struct Tour {
}  // campi non pub omessi
    pub fn new(steps: Vec<TourStep>, _window: &mut Window, cx: &mut Context<Self>) -> Self {
    pub fn labels(mut self, labels: TourLabels) -> Self {
    pub fn is_active(&self) -> bool {
    // Passo mostrato (da 0).
    pub fn step(&self) -> usize {
    // Parte dal primo passo, prende il fuoco (lo restituisce a `stop`/fine) ed emette `StepChanged(0)`.
    pub fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    // Chiude senza eventi (l'app ha già deciso).
    pub fn stop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    pub fn next(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    pub fn back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    pub fn skip(&mut self, window: &mut Window, cx: &mut Context<Self>) {
```

### `tour_anchor`

`kosmos::tour_anchor` · `crates/kosmos/src/modules/tour/anchor.rs`

Marca `element` come bersaglio `key` di un [`crate::Tour`]: lo avvolge in un contenitore `relative` con il segnaposto. Se l'avvolgimento disturba il layout, usare [`tour_anchor_probe`] dentro l'elemento.

```rust
pub fn tour_anchor(key: impl Into<SharedString>, element: impl IntoElement) -> Div {
```

### `tour_anchor_bounds` (`anchor_bounds`)

`kosmos::tour_anchor_bounds` · `crates/kosmos/src/modules/tour/anchor.rs`

Limiti, nell'ultimo fotogramma, dell'elemento marcato `key`; `None` se non è disegnato (mai, o non più).

```rust
pub fn anchor_bounds(cx: &App, key: &str) -> Option<Bounds<Pixels>> {
```

### `tour_anchor_probe`

`kosmos::tour_anchor_probe` · `crates/kosmos/src/modules/tour/anchor.rs`

Segnaposto che registra i limiti del suo genitore sotto `key`: da mettere come figlio di un elemento `relative()`. Non disegna e non prende il mouse. Se i limiti cambiano chiede un nuovo fotogramma, così il tour li segue.

```rust
pub fn tour_anchor_probe(key: impl Into<SharedString>) -> impl IntoElement {
```

### `TourEvent`

`kosmos::TourEvent` · `crates/kosmos/src/modules/tour/flow.rs`

Cosa è successo al tour; l'app decide se ricordarlo (il `Tour` non salva niente).

```rust
pub enum TourEvent {
    /// Avanti sull'ultimo passo.
    Finished,
    /// Salta / Esc, al passo indicato.
    Skipped(usize),
    /// Il passo mostrato è cambiato (anche all'avvio: `StepChanged(0)`).
    StepChanged(usize),
}
```

### `TourLabels`

`kosmos::TourLabels` · `crates/kosmos/src/modules/tour/mod.rs`

Testi dei pulsanti e del contatore. `Tour` e `TourCard` senza testi propri leggono `Labels::tour`.

```rust
pub struct TourLabels {
    pub next: SharedString,
    pub back: SharedString,
    pub skip: SharedString,
    pub done: SharedString,
    pub of: SharedString,
    pub close: SharedString,
    pub step_of: SharedString,
    pub on_screen: SharedString,
}  // campi non pub omessi
    pub fn italian() -> Self {
    pub fn english() -> Self {
```

### `TourStep`

`kosmos::TourStep` · `crates/kosmos/src/modules/tour/mod.rs`

Un passo: `anchor` è la chiave data a `tour_anchor`.

```rust
pub struct TourStep {
}  // campi non pub omessi
    // Di partenza la scheda sta sotto il bersaglio (`Placement::Bottom`).
    pub fn new(anchor: impl Into<SharedString>, title: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
    // Lato preferito; se non c'è spazio la scheda si ribalta sul lato opposto.
    pub fn placement(mut self, p: Placement) -> Self {
```

### `ValueOrigin`

`kosmos::ValueOrigin` · `crates/kosmos/src/modules/settings_schema/mod.rs`

```rust
pub enum ValueOrigin {
    Default,
    Scope(SettingScope),
    /// Fonte dell'app (testo suo).
    Other(SharedString),
}
```

### `visible_days`

`kosmos::visible_days` · `crates/kosmos/src/modules/timeline/logic.rs`

(giorni mostrati, giorni nascosti) dato il tetto `max` e se l'utente ha chiesto «mostra altro».

```rust
pub fn visible_days(total: usize, max: Option<usize>, expanded: bool) -> (usize, usize) {
```

### `Workbench`

`kosmos::Workbench` · `crates/kosmos/src/modules/workbench/mod.rs`

```rust
pub struct Workbench {
}  // campi non pub omessi
    pub fn new(title: impl Into<SharedString>, inspector: Entity<ParamInspector>, console: Entity<Console>, cx: &mut Context<Self>) -> Self {
    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
    // Testo dell'azione principale; senza, `WorkbenchLabels::run`.
    pub fn run_label(mut self, l: impl Into<SharedString>) -> Self {
    // Azione secondaria (es. «Esporta»); emette `WorkbenchEvent::Command(id)`. Nella barra compatta sta nel menu ⋯.
    pub fn command(mut self, id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
    // Console aperta (predefinito) o chiusa all'avvio; l'utente la apre e chiude dal pulsante in barra. Chiusa lascia ai risultati
    pub fn console_open(mut self, open: bool) -> Self {
    // `false` = banco senza console: niente pannello né pulsante, ai risultati tutta l'altezza (di partenza `true`).
    pub fn console(mut self, shown: bool) -> Self {
    // Testo del pannello «Spiega»; senza, l'interruttore non compare.
    pub fn explanation(mut self, text: impl Into<SharedString>) -> Self {
    pub fn set_explanation(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) {
    // Barra compatta: freccia indietro (tooltip con `Alt ←`) davanti al titolo; di solito chiama `NavHistory::back`.
    pub fn back(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    // Barra compatta: riquadro con l'icona dello strumento accanto al titolo.
    pub fn icon(mut self, i: impl Into<IconSource>) -> Self {
    // Barra compatta: categoria a pillola accanto al titolo («Algebra»).
    pub fn category(mut self, c: impl Into<SharedString>) -> Self {
    // Percorso sopra la barra («Strumenti › Algebra › Disequazioni»); l'ultima voce è la pagina corrente.
    pub fn breadcrumb(mut self, crumbs: impl IntoIterator<Item = Crumb>, on_click: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
    // Barra compatta: l'ingranaggio apre questo contenuto in un `Popover` (campi, interruttori delle impostazioni dello strumento).
    pub fn settings(mut self, content: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
    // Colonna dei campi di un form proprio al posto dell'ispettore: stessa card a sinistra, senza intestazione. I valori
    pub fn fields(mut self, content: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
    // Dove stanno i campi: `Side` (predefinito) colonna a sinistra, `Top` card in alto con i campi dell'ispettore (o di `fields`) in
    pub fn inspector_placement(mut self, p: InspectorPlacement) -> Self {
    // Guida «Come si usa»: il «?» della barra la apre accanto ai risultati (o sopra, se non c'è spazio).
    pub fn guide(mut self, g: Guide) -> Self {
    // Guida aperta all'avvio.
    pub fn guide_open(mut self, open: bool) -> Self {
    pub fn set_results<T: Into<ResultTab>>(&mut self, results: impl IntoIterator<Item = T>, cx: &mut Context<Self>) {
    // Pannelli dei risultati (hanno la precedenza sulle schede di `set_results`): griglia a 12 colonne, schede sotto `compact_below`.
    pub fn set_panels(&mut self, panels: impl IntoIterator<Item = Panel>, cx: &mut Context<Self>) {
    pub fn set_readouts(&mut self, readouts: Vec<Readout>, cx: &mut Context<Self>) {
    // `Loading` disegna lo scheletro, `Error` lo stato d'errore con «Riprova» (emette `Run`);
    pub fn set_state(&mut self, state: PageState, cx: &mut Context<Self>) {
    // Riduce (`true`) o riapre i campi in alto da codice; senza effetto con i campi a lato.
    pub fn set_fields_folded(&mut self, folded: bool, cx: &mut Context<Self>) {
    pub fn fields_folded(&self) -> bool {
```

### `workbench_plan`

`kosmos::workbench_plan` · `crates/kosmos/src/modules/workbench/plan.rs`

La guida sta accanto solo se ai risultati restano almeno `bp_lg` di larghezza (due colonne di pannelli), dopo l'ispettore (se aperto) e la guida stessa; altrimenti è una scheda sopra.

```rust
pub fn workbench_plan(width: Pixels, s: &Shape, guide_open: bool, inspector_open: bool) -> WorkbenchPlan {
```

### `workbench_plan_for`

`kosmos::workbench_plan_for` · `crates/kosmos/src/modules/workbench/plan.rs`

Come [`workbench_plan`] con la posizione dei campi: `Top` non toglie larghezza ai risultati.

```rust
pub fn workbench_plan_for(placement: InspectorPlacement, width: Pixels, s: &Shape, guide_open: bool, inspector_open: bool) -> WorkbenchPlan {
```

### `WorkbenchEvent`

`kosmos::WorkbenchEvent` · `crates/kosmos/src/modules/workbench/mod.rs`

```rust
pub enum WorkbenchEvent {
    /// Azione principale (o «Riprova» dallo stato d'errore).
    Run,
    /// Azione secondaria, con l'id dato a [`Workbench::command`].
    Command(SharedString),
    /// «Prova con questo» della guida: il testo dell'esempio, da scrivere nel parametro principale.
    UseExample(SharedString),
    Param(ParamEvent),
    Console(ConsoleEvent),
}
```

### `WorkbenchPlan`

`kosmos::WorkbenchPlan` · `crates/kosmos/src/modules/workbench/plan.rs`

```rust
pub struct WorkbenchPlan {
    pub panels: PanelMode,
    pub guide: GuideMode,
}  // campi non pub omessi
```
