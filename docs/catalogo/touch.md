# Kosmos · touch

Generato da `scripts/catalogo.py`: non modificarlo a mano. 56 simboli; indice in [INDICE.md](INDICE.md).

### `ActivityPill`

`kosmos::ActivityPill` · `crates/kosmos/src/touch/home/activity.rs`

Pastiglia di un'attività in corso: punto d'accento, nome e cifre (il tempo che resta). Si tocca su almeno 48×48.  Il nome accessibile è «nome, cifre»; testo e cifre sono dell'app.

```rust
pub struct ActivityPill {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>, digits: impl Into<SharedString>) -> Self {
    // Cosa succede toccandola (aprire la tendina).
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
```

### `AppGrid`

`kosmos::touch::AppGrid` · `crates/kosmos/src/touch/home/app_grid.rs`

Griglia di [`AppIcon`] a celle uguali divisa in pagine: colonne, spazi e margini dalla classe di larghezza della finestra ([`AppMetrics`]), tante righe quante ne stanno nel contenitore, che deve avere un'altezza. Le pagine si sfogliano come in [`PageView`], che costruisce solo quelle in vista; dentro una pagina le icone sono una sola fermata di Tab, percorsa con le frecce in ordine di lettura.  Una pagina sola sta al centro in verticale; con più pagine tutte hanno le stesse righe, così le icone non cambiano altezza da una all'altra. La pagina corrente è dell'app (`page`, `on_page`).

```rust
pub struct AppGrid {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, apps: impl IntoIterator<Item = AppIcon>) -> Self {
    pub fn page(mut self, i: usize) -> Self {
    // Chiamata con la pagina scelta, mai con la corrente.
    pub fn on_page(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
```

### `AppIcon`

`kosmos::touch::AppIcon` · `crates/kosmos/src/touch/home/app_icon.rs`

Icona di app: il disegno ritagliato nella sagoma, oppure una superellisse piena e illuminata con un glifo centrato, con bordo di luce e ombra, l'etichetta sotto e il distintivo. Misure dalla classe di larghezza della finestra ([`AppMetrics`]).  Con [`AppIcon::new`], `art` è il percorso di un'immagine (PNG, SVG…) già risolto da chi la usa: un quadrato pieno, senza ritaglio né bordo, che mette Kosmos. Lettura, decodifica e composizione stanno in sottofondo; finché non sono pronte, e se il file non si legge, resta un tondo pieno.  Con [`AppIcon::glyph`], la superellisse si tinge col gradiente di `Palette::series(series)`, senza alcuna scheda esterna: l'etichetta poggia direttamente sullo sfondo, centrata, su due righe fisse così le righe restano uguali.

```rust
pub struct AppIcon {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>, art: impl Into<Arc<Path>>) -> Self {
    // Icona vettoriale piena: superellisse saturata e illuminata da `Palette::series(series)` con glifo ad alto
    pub fn glyph(id: impl Into<ElementId>, name: impl Into<SharedString>, icon: IconName, series: usize) -> Self {
    // Conteggio nel distintivo; 0 = nessun distintivo, oltre 99 si legge «99+».
    pub fn badge(mut self, n: u32) -> Self {
    // Nome accessibile per intero («Posta, 3 non lette»); senza, nome e conteggio.
    pub fn spoken(mut self, s: impl Into<SharedString>) -> Self {
    // Come sta in un dock: più piccola e senza etichetta.
    pub fn docked(mut self) -> Self {
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
```

### `AxisDrag`

`kosmos::touch::AxisDrag` · `crates/kosmos/src/touch/drag.rs`

Posizione di un contenitore fra arresti crescenti (`stops`, px). In mano segue il dito 1:1, con l'elastico oltre gli estremi; lasciato va all'arresto scelto da posizione e velocità, con una molla che si può riprendere a metà.  Un numero esterno (0-1, [`drive`](Self::drive)) lo muove come il dito: stessa velocità stimata, stesso rilascio.

```rust
pub struct AxisDrag {
}  // campi non pub omessi
    // Fermo sull'arresto `current`; la geometria la dà [`layout`](Self::layout).
    pub fn new(current: usize) -> Self {
    // Un rilascio sposta al più di un arresto (pagine).
    pub fn one_step(mut self) -> Self {
    // Sotto il primo arresto non si va, nemmeno con l'elastico (foglio chiuso, lista in cima).
    pub fn hard_min(mut self) -> Self {
    // Un arresto vale solo se il dito c'è arrivato: né la vicinanza né un lancio bastano (tirare per aggiornare).
    pub fn must_reach(mut self) -> Self {
    // Arresti crescenti, misura del contenitore (corsa massima dell'elastico) e durata della molla. Si chiama a ogni
    pub fn layout(&mut self, stops: &[f32], dimension: f32, settle: Duration, now: Instant) {
    // Arresto su cui è posato o verso cui va.
    pub fn current(&self) -> usize {
    pub fn held(&self) -> bool {
    // Una molla è in corsa.
    pub fn settling(&self, now: Instant) -> bool {
    pub fn position(&self, now: Instant) -> f32 {
    pub fn velocity(&self, now: Instant) -> f32 {
    // Posizione fra il primo (0) e l'ultimo arresto (1); fuori da 0-1 con l'elastico.
    pub fn progress(&self, now: Instant) -> f32 {
    // Il dito tocca: il contenitore si ferma dov'è, anche a metà di una corsa.
    pub fn grab(&mut self, now: Instant) {
    // Il dito è a `offset` px dal punto di presa (totale, non incremento), nel verso crescente degli arresti.
    pub fn drag(&mut self, offset: f32, now: Instant) {
    // Il numero esterno dice dove stare (0 = primo arresto, 1 = ultimo): lo stesso effetto di [`drag`](Self::drag).
    pub fn drive(&mut self, progress: f32, now: Instant) {
    // Lasciato: sceglie l'arresto e ci va dalla velocità del dito. Un tocco che non ha mosso nulla riprende la corsa di
    pub fn release(&mut self, animate: bool, now: Instant) -> usize {
    // Va all'arresto `ix` da posizione e velocità correnti (anche a metà di un'altra corsa o dalla mano).
    pub fn settle_to(&mut self, ix: usize, animate: bool, now: Instant) {
    // Chiude la corsa se è arrivata; vero se serve un altro fotogramma.
    pub fn tick(&mut self, now: Instant) -> bool {
```

### `Backdrop`

`kosmos::Backdrop` · `crates/kosmos/src/touch/home/wallpaper.rs`

Sfondo sotto il contenuto. Le [`super::GlassSurface`] che contiene ne mostrano la copia sfocata; i testi del tema vi si leggono sempre, perché uno sfondo troppo vicino al loro colore si vela da sé.

```rust
pub struct Backdrop {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, wallpaper: &Wallpaper) -> Self {
    // Angoli tondi dello sfondo, per un'anteprima in un riquadro (raggio da `Shape`). Ritaglia solo l'immagine:
    pub fn corner_radius(mut self, radius: Pixels) -> Self {
```

### `BottomSheet`

`kosmos::BottomSheet` · `crates/kosmos/src/touch/bottom_sheet.rs`

Foglio dal basso con punti d'arresto: segue il dito, si lascia riprendere a metà corsa e si chiude tirandolo giù.  Lo stato aperto è dell'app: `open` dice se c'è, `on_open_change` arriva quando il gesto, Esc, il velo o la X lo chiudono (o un numero esterno lo apre). Si mette come ultimo figlio della vista radice, sempre: da chiuso non disegna nulla. Da tastiera la maniglia passa da un arresto all'altro e la X chiude.

```rust
pub struct BottomSheet {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
    pub fn open(mut self, open: bool) -> Self {
    // Altezze d'arresto come frazioni (0-1) dell'altezza disponibile, in qualunque ordine; si apre sulla più bassa.
    pub fn stops(mut self, stops: impl IntoIterator<Item = f32>) -> Self {
    pub fn body(mut self, el: impl IntoElement) -> Self {
    // Un numero esterno al posto del dito, finché è `Some`: 0 = chiuso, 1 = l'arresto più alto. Quando torna `None` il
    pub fn progress(mut self, p: Option<f32>) -> Self {
    pub fn on_open_change(mut self, f: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
```

### `Cap`

`kosmos::touch::keyboard::Cap` · `crates/kosmos/src/touch/keyboard/model.rs`

Cosa c'è su un tasto.

```rust
pub enum Cap {
    /// Spazio vuoto che centra una riga.
    Gap,
    /// Il carattere già nella cassa che si vede.
    Char(char),
    Shift(Shift),
    Backspace,
    Enter,
    Space,
    /// Passa a questo livello.
    Layer(Layer),
    Language,
}
```

### `ColorSwatch`

`kosmos::ColorSwatch` · `crates/kosmos/src/touch/color_swatch.rs`

Cerchio pieno del colore dato su un bersaglio da dito. Il nome del colore è obbligatorio: è tutto ciò che si annuncia. In un `interact::FocusGroup` le frecce passano da un pallino all'altro.

```rust
pub struct ColorSwatch {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, color: Hsla, name: impl Into<SharedString>) -> Self {
    // Lo stato lo tiene l'app.
    pub fn selected(mut self, selected: bool) -> Self {
    pub fn disabled(mut self, disabled: bool) -> Self {
    // Tocco, clic, Invio o Spazio.
    pub fn on_press(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
```

### `drag_frame`

`kosmos::touch::drag_frame` · `crates/kosmos/src/touch/layer.rs`

Posizione da disegnare in questo fotogramma; ne chiede un altro solo se la molla è in corsa.

```rust
pub fn drag_frame(state: &Entity<DragState>, window: &mut Window, cx: &mut App) -> f32 {
```

### `drag_state`

`kosmos::touch::drag_state` · `crates/kosmos/src/touch/layer.rs`

Lo stato del contenitore `id`, tenuto finché lo si chiede a ogni disegno.

```rust
pub fn drag_state(id: &ElementId, window: &mut Window, cx: &mut App, init: impl FnOnce() -> AxisDrag) -> Entity<DragState> {
```

### `DragLayer`

`kosmos::touch::DragLayer` · `crates/kosmos/src/touch/layer.rs`

Strato invisibile che copre il contenitore (`relative`) e ne muove lo stato: va aggiunto come **ultimo** figlio.

```rust
pub struct DragLayer {
}  // campi non pub omessi
    // `axis` è l'asse del trascinamento; gli arresti crescono verso destra o verso il basso.
    pub fn new(state: &Entity<DragState>, axis: Axis) -> Self {
    // Gli arresti crescono verso sinistra o verso l'alto (pagine, foglio dal basso).
    pub fn reversed(mut self) -> Self {
    // Se il contenitore vuole questo gesto, chiesto una volta sola quando l'asse è deciso; altrimenti va a chi lo contiene
    pub fn can_start(mut self, f: impl Fn(DragStart, &App) -> bool + 'static) -> Self {
    // Al rilascio, con l'arresto verso cui il contenitore sta andando.
    pub fn on_release(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
```

### `DragStart`

`kosmos::touch::DragStart` · `crates/kosmos/src/touch/layer.rs`

Il gesto che sta per cominciare, per decidere se il contenitore lo vuole.

```rust
pub struct DragStart {
    pub delta: f32,
    pub local: Point<Pixels>,
}  // campi non pub omessi
```

### `DragState`

`kosmos::touch::DragState` · `crates/kosmos/src/touch/layer.rs`

Stato di un contenitore trascinabile: il controllore, chi lo muove e la misura dell'ultimo disegno.

```rust
pub struct DragState {
    pub drag: AxisDrag,
}  // campi non pub omessi
    // Misura del contenitore nell'ultimo disegno (zero prima del primo).
    pub fn size(&self) -> Size<Pixels> {
    // Un numero esterno guida il contenitore finché è `Some`. Quando torna `None` è un rilascio: restituisce l'arresto scelto.
    pub fn external(&mut self, progress: Option<f32>, animate: bool, now: std::time::Instant) -> Option<usize> {
```

### `ENGLISH`

`kosmos::touch::keyboard::ENGLISH` · `crates/kosmos/src/touch/keyboard/layouts.rs`

```rust
pub static ENGLISH: KeyLayout = KeyLayout {
```

### `FLING`

`kosmos::touch::physics::FLING` · `crates/kosmos/src/touch/physics.rs`

Velocità oltre cui il rilascio è un lancio e va almeno all'arresto successivo nel suo verso.

```rust
pub const FLING: f32 = 400.;
```

### `GlassSurface`

`kosmos::GlassSurface` · `crates/kosmos/src/touch/home/glass.rs`

Vetro su un `Backdrop`. Sfondo sfocato, tinta, filo di luce, angoli continui e ombra.  Da ferma è una sola immagine, calcolata in sottofondo quando cambiano posto, misura o tema. Mentre si muove, o finché quell'immagine non è pronta, sono due: il ritaglio della copia sfocata e la cornice (tinta, luce, bordo, ombra), che non dipende dal posto. Il disegno non aspetta mai un calcolo. Fuori da un `Backdrop` è una superficie piena. Si dispone come un `div` (accetta gli stili di disposizione); il fondo lo disegna lei.

```rust
pub struct GlassSurface {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>) -> Self {
    pub fn kind(mut self, kind: Glass) -> Self {
```

### `HomeDock`

`kosmos::HomeDock` · `crates/kosmos/src/touch/home/dock.rs`

Dock flottante in vetro ([`Glass::Dock`]; il vetro si vede dentro un [`crate::Backdrop`]). Si dispone in una riga larga quanto il contenitore: sul telefono la riempie e distribuisce gli elementi, altrimenti abbraccia il contenuto al centro. La classe di larghezza è quella della finestra. Le recenti, col loro filo, compaiono solo oltre il telefono.  Gli elementi arrivano già pronti e restano com'erano: bersaglio, fuoco e nome accessibile sono loro (di solito icone di lato [`HomeDockMetrics::icon`]). I controlli di Kosmos che stanno in un gruppo, come le icone di app, qui hanno una sola fermata di Tab e si percorrono con frecce, Home e Fine.

```rust
pub struct HomeDock {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>) -> Self {
    // Le preferite, prima del filo.
    pub fn items(mut self, items: impl IntoIterator<Item = impl IntoElement>) -> Self {
    // Le recenti, dopo il filo.
    pub fn recents(mut self, items: impl IntoIterator<Item = impl IntoElement>) -> Self {
```

### `ImageViewer`

`kosmos::ImageViewer` · `crates/kosmos/src/touch/image_viewer/view.rs`

Un'immagine a tutta la sua area (che deve avere un'altezza) con zoom e trascinamento: doppio tocco o Invio adattano e ingrandiscono, `+` `-` `0` la scala, le frecce spostano. Ad immagine adattata, sfogliare di lato col dito o con ← → emette [`ImageViewerEvent`]. I comandi sovrapposti al visore devono essere `occlude()`, o il dito resta suo. L'immagine va ridotta dall'app entro il lato massimo di texture della GPU.

```rust
pub struct ImageViewer {
}  // campi non pub omessi
    // `name` è il nome accessibile dell'immagine.
    pub fn new(image: Arc<RenderImage>, name: impl Into<SharedString>, cx: &mut Context<Self>) -> Self {
    // Un'altra immagine, adattata. La precedente esce dalla memoria della GPU.
    pub fn set_image(&mut self, image: Arc<RenderImage>, name: impl Into<SharedString>, window: &mut Window, cx: &mut Context<Self>) {
    // Ingrandimento rispetto all'immagine adattata, quello di arrivo se è in corso un'animazione.
    pub fn zoom(&self) -> f32 {
    // Un tocco grezzo (posizione in coordinate di finestra), prima del riconoscitore di GPUI: serve al pinch, un dito
    pub fn touch(&mut self, id: TouchId, phase: TouchPhase, position: Point<Pixels>, _window: &mut Window, cx: &mut Context<Self>) -> bool {
```

### `ImageViewerEvent`

`kosmos::ImageViewerEvent` · `crates/kosmos/src/touch/image_viewer/mod.rs`

Ciò che il visore chiede all'app: un'altra immagine (da passare a [`ImageViewer::set_image`]).

```rust
pub enum ImageViewerEvent {
    Previous,
    Next,
}
```

### `ITALIAN`

`kosmos::touch::keyboard::ITALIAN` · `crates/kosmos/src/touch/keyboard/layouts.rs`

```rust
pub static ITALIAN: KeyLayout = KeyLayout {
```

### `KeyboardEvent`

`kosmos::touch::keyboard::KeyboardEvent` · `crates/kosmos/src/touch/keyboard/model.rs`

Ciò che l'app riceve.

```rust
pub enum KeyboardEvent {
    Text(SharedString),
    Backspace,
    Enter,
    /// La lingua scelta ([`KeyLayout::id`]).
    Language(&'static str),
}
```

### `KeyboardState`

`kosmos::touch::keyboard::KeyboardState` · `crates/kosmos/src/touch/keyboard/model.rs`

```rust
pub struct KeyboardState {
}  // campi non pub omessi
    // `languages` in ordine di rotazione; vuoto = solo italiano.
    pub fn new(languages: impl IntoIterator<Item = &'static KeyLayout>) -> Self {
    pub fn layout(&self) -> &'static KeyLayout {
    pub fn layer(&self) -> Layer {
    pub fn shift(&self) -> Shift {
    // Varianti da offrire a pressione lunga sul carattere `c` (nella cassa di `c`).
    pub fn alternates(&self, c: char) -> Vec<char> {
    // Le quattro righe visibili; ognuna somma [`ROW_UNITS`].
    pub fn rows(&self) -> Vec<Vec<KeySpec>> {
    // Preme un tasto (per una variante scelta: `Cap::Char` della variante).
    pub fn press(&mut self, cap: Cap) -> Outcome {
```

### `KeyLayout`

`kosmos::touch::keyboard::KeyLayout` · `crates/kosmos/src/touch/keyboard/layouts.rs`

Una disposizione: tre righe di lettere e le varianti di ciascuna (pressione lunga).

```rust
pub struct KeyLayout {
    pub id: &'static str,
    pub name: &'static str,
    pub letters: [&'static str; 3],
    pub accents: &'static [(char, &'static str)],
}  // campi non pub omessi
```

### `KeySpec`

`kosmos::touch::keyboard::KeySpec` · `crates/kosmos/src/touch/keyboard/model.rs`

```rust
pub struct KeySpec {
    pub cap: Cap,
    pub units: u8,
}  // campi non pub omessi
```

### `Layer`

`kosmos::touch::keyboard::Layer` · `crates/kosmos/src/touch/keyboard/model.rs`

```rust
pub enum Layer {
    #[default]
    Letters,
    Symbols,
    MoreSymbols,
}
```

### `LockClock`

`kosmos::LockClock` · `crates/kosmos/src/touch/home/lock_clock.rs`

Cifre a larghezza fissa e spaziatura stretta: al cambio di minuto non si muove nulla. La misura segue la classe di larghezza della finestra. Si annuncia come un'etichetta sola con l'ora intera.

```rust
pub struct LockClock {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, time: impl Into<SharedString>) -> Self {
```

### `LONG_PRESS`

`kosmos::touch::keyboard::LONG_PRESS` · `crates/kosmos/src/touch/keyboard/model.rs`

Dopo quanto una pressione ferma è «lunga» (varianti, inizio della ripetizione).

```rust
pub const LONG_PRESS: Duration = Duration::new(0, 400_000_000);
```

### `Notification`

`kosmos::touch::Notification` · `crates/kosmos/src/touch/notification.rs`

Scheda di notifica per pannelli e tendine da tocco. Tutti i bersagli interattivi (corpo se cliccabile, ignora, espandi gruppo, azioni) sono separati e alti almeno [`MIN_TARGET`].

```rust
pub struct Notification {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
    // Tono dell'icona (senza [`Self::series`]) e dell'eventuale barra di avanzamento.
    pub fn tone(mut self, tone: Tone) -> Self {
    // Tinta `Palette::series(i)` per il riquadro icona (prevale sul tono).
    pub fn series(mut self, i: usize) -> Self {
    pub fn app(mut self, app: impl Into<SharedString>) -> Self {
    pub fn body(mut self, body: impl Into<SharedString>) -> Self {
    pub fn time(mut self, time: impl Into<SharedString>) -> Self {
    // Avanzamento in `0..=1`; `None` mostra la traccia vuota (valore ignoto, mai uno zero finto).
    pub fn progress(mut self, fraction: Option<f32>) -> Self {
    pub fn action(mut self, action: NotificationAction) -> Self {
    pub fn actions(mut self, actions: impl IntoIterator<Item = NotificationAction>) -> Self {
    // Stato raggruppato: `more` notifiche aggiuntive e se il gruppo è espanso (deciso dall'app).
    pub fn group(mut self, more: usize, expanded: bool) -> Self {
    // Callback del pulsante espandi/comprimi del gruppo.
    pub fn on_toggle(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
    // Callback del pulsante di chiusura (sempre visibile, mai solo al passaggio).
    pub fn on_dismiss(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
    // Callback del tocco sul corpo della notifica.
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
```

### `NotificationAction`

`kosmos::touch::NotificationAction` · `crates/kosmos/src/touch/notification.rs`

Azione secondaria (o primaria) in fondo a una [`Notification`].

```rust
pub struct NotificationAction {
}  // campi non pub omessi
    pub fn new(label: impl Into<SharedString>, on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
    // Azione in evidenza (piena `primary`): al più una per notifica.
    pub fn primary(mut self) -> Self {
```

### `NotificationCard`

`kosmos::NotificationCard` · `crates/kosmos/src/touch/home/notification_card.rs`

Scheda di notifica in vetro, da mettere su un [`Backdrop`](super::Wallpaper).  Con [`on_dismiss`](Self::on_dismiss) si scarta trascinandola di lato. Da tastiera o con un lettore di schermo compare il pulsante che fa lo stesso; al tocco non si vede.

```rust
pub struct NotificationCard {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, app: impl Into<SharedString>) -> Self {
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
    // Colore del glifo: `Palette::series(i)`.
    pub fn series(mut self, i: usize) -> Self {
    pub fn time(mut self, time: impl Into<SharedString>) -> Self {
    // Conto alla rovescia in cifre tabulari grandi in alto a destra (timer, attività in corso).
    pub fn countdown(mut self, value: impl Into<SharedString>) -> Self {
    // Barra di avanzamento compatta (0..=1) sotto il testo, lontana dagli angoli curvi.
    pub fn progress(mut self, value: Option<f32>) -> Self {
    // In grassetto, davanti al testo.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
    pub fn body(mut self, body: impl Into<SharedString>) -> Self {
    // Righe oltre cui titolo e testo si troncano coi puntini.
    pub fn lines(mut self, lines: usize) -> Self {
    pub fn action(mut self, label: impl Into<SharedString>, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
    // Gruppo di notifiche: mostra un contorno arrotondato concentrico di scheda sottostante quando compresso e un
    pub fn group(mut self, more: usize, expanded: bool, on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
    // Contenuto nascosto (schermo bloccato): `placeholder`, dato dall'app, prende il posto di titolo e testo; azioni,
    pub fn hidden(mut self, placeholder: impl Into<SharedString>) -> Self {
    // Tocco sulla scheda, fuori dalle azioni.
    pub fn on_open(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
    // Scartata: chi lo riceve toglie la scheda dall'elenco.
    pub fn on_dismiss(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
```

### `Outcome`

`kosmos::touch::keyboard::Outcome` · `crates/kosmos/src/touch/keyboard/model.rs`

Effetto di un tasto: l'evento da emettere e se le facce dei tasti sono cambiate.

```rust
pub struct Outcome {
    pub event: Option<KeyboardEvent>,
    pub changed: bool,
}  // campi non pub omessi
```

### `PadKey`

`kosmos::PadKey` · `crates/kosmos/src/touch/pad_key.rs`

Grande quanto il genitore, mai meno del bersaglio minimo. L'etichetta è anche il nome accessibile; con [`icon`](Self::icon) si vede l'icona e l'etichetta resta solo il nome.

```rust
pub struct PadKey {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
    pub fn icon(mut self, name: impl Into<IconSource>) -> Self {
    pub fn tone(mut self, tone: PadTone) -> Self {
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
```

### `PadTone`

`kosmos::PadTone` · `crates/kosmos/src/touch/pad_key.rs`

La famiglia del tasto.

```rust
pub enum PadTone {
    /// Cifre: neutro, il più chiaro sul fondo.
    #[default]
    Plain,
    /// Funzioni (azzera, parentesi, cancella): neutro più marcato, inchiostro secondario.
    Muted,
    /// Operatori: velo dell'accento e inchiostro d'accento.
    Accent,
    /// L'azione principale: pieno.
    Filled,
}
```

### `PageView`

`kosmos::PageView` · `crates/kosmos/src/touch/page_view.rs`

Pagine affiancate a tutta larghezza, una alla volta: si sfogliano col dito o col mouse, o dai segni in basso (← e → fra i segni, Invio apre la pagina). Riempie il contenitore, che deve avere un'altezza.  La pagina corrente è dell'app (`index`, `on_change`). Si costruiscono solo le pagine che si vedono: una da ferme, due durante lo sfoglio.

```rust
pub struct PageView {
}  // campi non pub omessi
    pub fn new<E: IntoElement>(id: impl Into<ElementId>, count: usize, index: usize, page: impl Fn(usize, &mut Window, &mut App) -> E + 'static) -> Self {
    // Nomi accessibili delle pagine; senza, «Pagina 2».
    pub fn names<S: Into<SharedString>>(mut self, names: impl IntoIterator<Item = S>) -> Self {
    // Un numero esterno al posto del dito, finché è `Some`: 0 = prima pagina, 1 = ultima.
    pub fn progress(mut self, p: Option<f32>) -> Self {
    // Chiamata con la pagina scelta, mai con la corrente.
    pub fn on_change(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
```

### `pick_stop`

`kosmos::touch::physics::pick_stop` · `crates/kosmos/src/touch/physics.rs`

Indice dell'arresto (`stops` crescenti) dove posarsi: il più vicino al punto in cui porta la velocità; un lancio va almeno al primo arresto nel suo verso. Zero se non ci sono arresti.

```rust
pub fn pick_stop(stops: &[f32], position: f32, velocity: f32) -> usize {
```

### `PinDots`

`kosmos::PinDots` · `crates/kosmos/src/touch/home/pin_pad.rs`

I pallini del PIN: pieni per le cifre scritte, ad anello per i posti che mancano. Senza stato e senza cifre: chi lo usa gli dice solo quanti, e ne dà il nome a parole accanto.

```rust
pub struct PinDots {
}  // campi non pub omessi
    pub fn new(filled: usize, slots: usize) -> Self {
```

### `PinPad`

`kosmos::PinPad` · `crates/kosmos/src/touch/home/pin_pad.rs`

Tre colonne di tasti tondi, `0` al centro dell'ultima riga e la cancellazione alla sua destra.  Un tocco o un clic non spostano il fuoco: l'ultimo tasto premuto non resta segnato. Con Tab il fuoco si muove come su ogni pulsante.

```rust
pub struct PinPad {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>) -> Self {
    // Una cifra da `'0'` a `'9'` per ogni tocco.
    pub fn on_digit(mut self, f: impl Fn(char, &mut Window, &mut App) + 'static) -> Self {
    // Mostra il tasto che cancella l'ultima cifra.
    pub fn on_delete(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    // Il tasto di conferma, pieno dell'accento, a destra dello `0`: la cancellazione passa a sinistra. `name` è ciò che
    pub fn on_confirm(
        mut self,
        name: impl Into<SharedString>,
        f: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
    // Falso finché non c'è niente da cancellare: il tasto resta visibile e spento.
    pub fn can_delete(mut self, yes: bool) -> Self {
    // Falso finché il PIN è troppo corto: il tasto resta visibile, spento e senza accento.
    pub fn can_confirm(mut self, yes: bool) -> Self {
    // Tasti grandi, per chi mette il tastierino in basso sullo schermo di un dispositivo da tenere in mano.
    pub fn large(mut self) -> Self {
    // Verifica in corso o attesa dopo troppi tentativi: i tasti restano visibili e non rispondono.
    pub fn disabled(mut self, disabled: bool) -> Self {
```

### `PullToRefresh`

`kosmos::PullToRefresh` · `crates/kosmos/src/touch/pull_to_refresh.rs`

Area che scorre e si aggiorna tirandola giù quando è in cima. L'equivalente senza gesto è il bottone «Aggiorna» nella riga in testa, accanto al titolo. Riempie il contenitore, che deve avere un'altezza.  L'aggiornamento è dell'app: `on_refresh` lo avvia e `refreshing` dice finché dura; l'area torna su da sola.

```rust
pub struct PullToRefresh {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, refreshing: bool) -> Self {
    // Titolo nella riga in testa, accanto al bottone.
    pub fn title(mut self, t: impl Into<SharedString>) -> Self {
    // Lo scorrimento dell'area, se l'app deve leggerlo o spostarlo.
    pub fn handle(mut self, h: &ScrollHandle) -> Self {
    // Un numero esterno al posto del dito, finché è `Some`: 1 = tirata fino alla soglia.
    pub fn progress(mut self, p: Option<f32>) -> Self {
    pub fn on_refresh(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
```

### `QuickToggle`

`kosmos::touch::QuickToggle` · `crates/kosmos/src/touch/quick_toggle.rs`

Riquadro di controllo rapido: icona, etichetta e stato in testo. Con [`Self::on_details`] la freccia «dettagli» è un secondo bersaglio separato (pensato per la variante larga).

```rust
pub struct QuickToggle {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, icon: impl Into<IconSource>, label: impl Into<SharedString>, state: ToggleState) -> Self {
    // Testo dello stato sotto l'etichetta (es. il nome della rete); senza, usa il testo di `Labels::quick_toggle`.
    pub fn state_text(mut self, text: impl Into<SharedString>) -> Self {
    // Variante larga a riga intera.
    pub fn wide(mut self, wide: bool) -> Self {
    pub fn on_toggle(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
    // Secondo bersaglio «dettagli» a destra, separato dall'interruttore.
    pub fn on_details(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
```

### `REPEAT_EVERY`

`kosmos::touch::keyboard::REPEAT_EVERY` · `crates/kosmos/src/touch/keyboard/model.rs`

Intervallo della ripetizione di «cancella».

```rust
pub const REPEAT_EVERY: Duration = Duration::new(0, 60_000_000);
```

### `RoundButton`

`kosmos::RoundButton` · `crates/kosmos/src/touch/home/round_button.rs`

Cerchio di vetro con il glifo al centro; il bersaglio è l'intero cerchio. Il nome è obbligatorio: è ciò che si annuncia al posto dell'icona.

```rust
pub struct RoundButton {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, icon: impl Into<IconSource>, name: impl Into<SharedString>) -> Self {
    // Fa del pulsante un interruttore: acceso si riempie dell'accento. Lo stato lo tiene l'app.
    pub fn active(mut self, active: bool) -> Self {
    pub fn disabled(mut self, disabled: bool) -> Self {
    // Tocco, clic, Invio o Spazio.
    pub fn on_press(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
```

### `ROW_UNITS`

`kosmos::touch::keyboard::ROW_UNITS` · `crates/kosmos/src/touch/keyboard/model.rs`

Larghezza di una riga in mezze lettere (una lettera ne vale 2).

```rust
pub const ROW_UNITS: u8 = 20;
```

### `rubber_band`

`kosmos::touch::physics::rubber_band` · `crates/kosmos/src/touch/physics.rs`

Posizione visibile di un dito a `raw`: dentro `min..=max` è la stessa, fuori cede sempre meno e non supera mai `dimension`.

```rust
pub fn rubber_band(raw: f32, min: f32, max: f32, dimension: f32) -> f32 {
```

### `rubber_band_inverse`

`kosmos::touch::physics::rubber_band_inverse` · `crates/kosmos/src/touch/physics.rs`

L'inverso di [`rubber_band`]: dove sarebbe il dito, per afferrare senza salti un contenitore già oltre il limite.

```rust
pub fn rubber_band_inverse(shown: f32, min: f32, max: f32, dimension: f32) -> f32 {
```

### `SearchPill`

`kosmos::SearchPill` · `crates/kosmos/src/touch/home/search.rs`

Campo di ricerca a pillola in vetro. Lo stato (testo, segnaposto, eventi) è dell'app.  Il nome accessibile è il segnaposto dello stato; se è vuoto il componente vi mette il «Cerca» di [`Labels`].

```rust
pub struct SearchPill {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, state: &Entity<InputState>) -> Self {
    // Etichetta breve in coda, dentro la pillola (dove si cerca: «Locale»).
    pub fn accessory(mut self, text: impl Into<SharedString>) -> Self {
```

### `SelectTile`

`kosmos::SelectTile` · `crates/kosmos/src/touch/select_tile.rs`

Campioni di colore, titolo e riga di spiegazione, centrati; il bersaglio è tutto il riquadro. Si dispone in una riga o griglia dell'app (riempie la sua cella), e in un `interact::FocusGroup` le frecce passano fra i riquadri.

```rust
pub struct SelectTile {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
    // Pallini di anteprima sopra il titolo (fondo e accento del tema offerto); solo decorativi.
    pub fn colors(mut self, colors: impl IntoIterator<Item = Hsla>) -> Self {
    // Lo stato lo tiene l'app.
    pub fn selected(mut self, selected: bool) -> Self {
    pub fn disabled(mut self, disabled: bool) -> Self {
    // Tocco, clic, Invio o Spazio.
    pub fn on_press(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
```

### `Shift`

`kosmos::touch::keyboard::Shift` · `crates/kosmos/src/touch/keyboard/model.rs`

```rust
pub enum Shift {
    #[default]
    Off,
    /// Maiuscola per il solo carattere seguente.
    Once,
    Locked,
}
```

### `split_row`

`kosmos::touch::keyboard::split_row` · `crates/kosmos/src/touch/keyboard/model.rs`

Le due metà di una riga per la tastiera divisa: lo spazio si sdoppia, uno per pollice.

```rust
pub fn split_row(row: &[KeySpec]) -> (Vec<KeySpec>, Vec<KeySpec>) {
```

### `Spring`

`kosmos::touch::physics::Spring` · `crates/kosmos/src/touch/physics.rs`

Molla analitica a smorzamento critico da posizione e velocità date verso `target`. Si interrompe in ogni istante: `position(now)` e `velocity(now)` sono le condizioni iniziali della successiva.  Una velocità verso la meta non la fa superare: se è troppa per la durata chiesta la molla si irrigidisce quanto basta.

```rust
pub struct Spring {
}  // campi non pub omessi
    // `settle` è la durata di una corsa da fermo (`Motion::slow`).
    pub fn new(from: f32, velocity: f32, target: f32, settle: Duration, now: Instant) -> Self {
    pub fn target(&self) -> f32 {
    pub fn position(&self, now: Instant) -> f32 {
    pub fn velocity(&self, now: Instant) -> f32 {
    // Arrivata: resta meno di mezzo pixel e non si muove più in modo visibile.
    pub fn done(&self, now: Instant) -> bool {
```

### `SwipeAction`

`kosmos::SwipeAction` · `crates/kosmos/src/touch/swipe_row.rs`

Azione scoperta trascinando una [`SwipeRow`]: icona con il suo nome sotto.

```rust
pub struct SwipeAction {
}  // campi non pub omessi
    pub fn new(label: impl Into<SharedString>, icon: impl Into<IconSource>) -> Self {
    // Azione distruttiva, in `err`.
    pub fn danger(mut self) -> Self {
    pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
```

### `SwipeRow`

`kosmos::SwipeRow` · `crates/kosmos/src/touch/swipe_row.rs`

Riga con azioni ai lati: trascinandola si scoprono e restano aperte finché se ne sceglie una o la si richiude. L'equivalente senza gesto è il bottone «…» in fondo alla riga, che le mostra una alla volta per lato e le rende raggiungibili da Tab. Lo stato aperto è della riga.

```rust
pub struct SwipeRow {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, content: impl IntoElement) -> Self {
    // Azioni a sinistra, scoperte trascinando verso destra.
    pub fn leading(mut self, actions: impl IntoIterator<Item = SwipeAction>) -> Self {
    // Azioni a destra, scoperte trascinando verso sinistra.
    pub fn trailing(mut self, actions: impl IntoIterator<Item = SwipeAction>) -> Self {
```

### `ToggleState`

`kosmos::touch::ToggleState` · `crates/kosmos/src/touch/quick_toggle.rs`

Stato di un [`QuickToggle`].

```rust
pub enum ToggleState {
    On,
    Off,
    /// Funzione non presente o non attivabile: bordo tratteggiato, non risponde al clic.
    Unavailable,
}
```

### `TouchKeyboard`

`kosmos::touch::TouchKeyboard` · `crates/kosmos/src/touch/keyboard/view.rs`

Tastiera a schermo da tocco. Possiede [`KeyboardState`] e una `Entity` per tasto (in cache). Emette [`KeyboardEvent`] tramite [`EventEmitter`].  Col dito: chi ha i tocchi grezzi li passa a [`Self::handle_touch`] (più dita, ognuna per sé). Senza, la tastiera usa il trascinamento diretto di GPUI, che **segue un dito solo**: scrivendo con due pollici si perdono tasti.

```rust
pub struct TouchKeyboard {
}  // campi non pub omessi
    // Crea la tastiera con le lingue in ordine di rotazione (vuoto = italiano).
    pub fn new(languages: impl IntoIterator<Item = &'static KeyLayout>, cx: &mut Context<Self>) -> Self {
    // Variante divisa in due metà ai lati (per tablet in orizzontale).
    pub fn split(mut self, split: bool) -> Self {
    // Cambia la disposizione divisa a caldo, riusando tutte le entità dei tasti.
    pub fn set_split(&mut self, split: bool, cx: &mut Context<Self>) {
    // Abbandona tutti i tocchi in corso senza scrivere nulla: dita, pressioni lunghe, ripetizioni e varianti aperte.
    pub fn cancel_touches(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
    pub fn state(&self) -> &KeyboardState {
```

### `TouchSlider`

`kosmos::touch::TouchSlider` · `crates/kosmos/src/touch/quick_toggle.rs`

Cursore grande da dito (luminosità, volume): avvolge [`SliderState`] con traccia spessa, presa ampia, icona a sinistra e valore tabulare a destra.

```rust
pub struct TouchSlider {
}  // campi non pub omessi
    pub fn new(state: &Entity<SliderState>) -> Self {
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
    // Id scelto dall'app, stabile fra un avvio e l'altro (prove, ispettore); senza, deriva dall'entità dello stato.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
    // Nome accessibile del cursore.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
    // Testo mostrato a destra; senza, mostra la percentuale tabulare (`72%`).
    pub fn value_text(mut self, text: impl Into<SharedString>) -> Self {
    pub fn tone(mut self, tone: Tone) -> Self {
    pub fn disabled(mut self, disabled: bool) -> Self {
    // Traccia a gradiente (fermate equidistanti, per la tinta [`hue_stops`](crate::hue_stops)) al posto del
    pub fn gradient(mut self, stops: impl IntoIterator<Item = Hsla>) -> Self {
```

### `VelocityTracker`

`kosmos::touch::physics::VelocityTracker` · `crates/kosmos/src/touch/physics.rs`

Velocità del dito dai suoi ultimi campioni.

```rust
pub struct VelocityTracker {
}  // campi non pub omessi
    pub fn clear(&mut self) {
    pub fn push(&mut self, now: Instant, position: f32) {
    // Pendenza ai minimi quadrati dei campioni recenti; zero se il dito si è fermato prima di `now`. Una pausa in mezzo
    pub fn velocity(&self, now: Instant) -> f32 {
```

### `Wallpaper`

`kosmos::Wallpaper` · `crates/kosmos/src/touch/home/wallpaper.rs`

Sfondo di schermata. Un'immagine, un gradiente o onde a strati: si crea una volta e si tiene nella vista (`clone` è economico).  Una sorgente più piccola della finestra si mostra così com'è, ingrandita dalla GPU. La copia a misura di finestra di una più grande, o da velare, e quella sfocata per le superfici traslucide si calcolano in sottofondo e si rifanno solo se cambiano misura o tema: il disegno non le aspetta, e intanto mostra l'ultima pronta (la prima volta, la sorgente).

```rust
pub struct Wallpaper(Arc<Inner>);
    // Da un'immagine già decodificata (`Image::use_render_image`): riempie la finestra tagliando ciò che avanza.
    pub fn image(image: Arc<RenderImage>) -> Self {
    // Gradiente in diagonale, dall'angolo in alto a sinistra, a fermate equidistanti.
    pub fn gradient(stops: impl IntoIterator<Item = Hsla>) -> Self {
    // Sfondo a onde morbide sovrapposte derivato solo dai ruoli della [`Palette`]: punto caldo in alto, quattro creste
    pub fn waves(p: &Palette) -> Self {
    // Versione sfocata e leggermente arretrata dello stesso sfondo (cassetto, tendina, recenti): mantiene la firma
    pub fn frosted(&self) -> Self {
```
