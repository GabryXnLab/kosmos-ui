# Kosmos · components

Generato da `scripts/catalogo.py`: non modificarlo a mano. 239 simboli; indice in [INDICE.md](INDICE.md).

### `Accordion`

`kosmos::Accordion` · `crates/kosmos/src/components/collapse.rs`

Elenco di sezioni a fisarmonica: intestazione (Invio, Spazio o clic) con la freccia che ruota, corpo che si apre in altezza. Le aperture sono dell'app (`on_toggle(chiave, aperta)`): una alla volta o più insieme lo decide lei.

```rust
pub struct Accordion {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>) -> Self {
    pub fn item(mut self, it: AccordionItem) -> Self {
    pub fn on_toggle(mut self, f: impl Fn(&SharedString, bool, &mut Window, &mut App) + 'static) -> Self {
```

### `AccordionItem`

`kosmos::AccordionItem` · `crates/kosmos/src/components/collapse.rs`

Voce di un [`Accordion`]: titolo, apertura e contenuto.

```rust
pub struct AccordionItem {
}  // campi non pub omessi
    pub fn new(key: impl Into<SharedString>, title: impl Into<SharedString>, open: bool) -> Self {
    pub fn content(mut self, c: impl IntoElement) -> Self {
```

### `ActionTile`

`kosmos::ActionTile` · `crates/kosmos/src/components/action_tiles.rs`

Tessera generatrice: tessera-icona, titolo e, se serve, un sottotitolo breve; un clic la attiva.

```rust
pub struct ActionTile {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, icon: impl Into<IconSource>, title: impl Into<SharedString>) -> Self {
    pub fn subtitle(mut self, s: impl Into<SharedString>) -> Self {
    // Colore `series(i)` dell'icona.
    pub fn series(mut self, i: usize) -> Self {
    pub fn tone(mut self, t: Tone) -> Self {
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
```

### `ActionTileGrid`

`kosmos::ActionTileGrid` · `crates/kosmos/src/components/action_tiles.rs`

Griglia di `ActionTile` (Quiz, Ripasso…): per tessere strette dentro un pannello; per card larghe e responsive c'è `CardGrid`.

```rust
pub struct ActionTileGrid {
}  // campi non pub omessi
    pub fn new() -> Self {
    pub fn columns(mut self, n: usize) -> Self {
    pub fn tile(mut self, t: ActionTile) -> Self {
    pub fn tiles(mut self, ts: impl IntoIterator<Item = ActionTile>) -> Self {
```

### `AllAssets`

`kosmos::AllAssets`, ri-esportato da `gpui_kit::assets::AllAssets`.

### `apply_key`

`kosmos::apply_key` · `crates/kosmos/src/components/symbol_keyboard/model.rs`

Applica `action` a un testo con selezione `sel` (byte; vuota = cursore). `None` per i tasti che non toccano il testo (`Close`, `Submit`): li gestisce l'app.

```rust
pub fn apply_key(text: &str, sel: Range<usize>, action: &KeyAction) -> Option<TextEdit> {
```

### `apply_to_keyboard_target`

`kosmos::apply_to_keyboard_target` · `crates/kosmos/src/components/keyboard_dock/target.rs`

Applica un tasto al bersaglio della finestra e gli rende il focus. `false` se non c'è un bersaglio vivo o il tasto non tocca il testo (`Close`, `Submit`): in quel caso non succede nulla.

```rust
pub fn apply_to_keyboard_target(action: &KeyAction, window: &mut Window, cx: &mut App) -> bool {
```

### `Assets`

`kosmos::Assets`, ri-esportato da `gpui_kit::assets::Assets`.

### `Avatar`

`kosmos::Avatar` · `crates/kosmos/src/components/avatar.rs`

Cerchio con le iniziali su un gradiente dalla serie 3 all'accento.

```rust
pub struct Avatar {
}  // campi non pub omessi
    pub fn new(name: impl Into<SharedString>) -> Self {
    pub fn size(mut self, s: Pixels) -> Self {
```

### `balanced_lines`

`kosmos::balanced_lines` · `crates/kosmos/src/components/balanced_text.rs`

Gli a capo bilanciati di `text`, già modellato su una riga in `full`, alla larghezza `max`: intervalli di byte delle righe e larghezza della più larga. È ciò che `Text` fa nei titoli; pubblico per i test e le misure.

```rust
pub fn balanced_lines(text: &str, full: &ShapedLine, max: Pixels) -> (Vec<Range<usize>>, Pixels) {
```

### `Board`

`kosmos::Board` · `crates/kosmos/src/components/board.rs`

Bacheca. Riempie l'altezza del contenitore; ogni colonna scorre da sé e, se non stanno tutte, la bacheca scorre di lato.  ```ignore Board::new("bacheca").columns(cols.iter().map(|c| BoardColumn::new(c.id.clone(), c.nome.clone()) .cards(c.carte.iter().map(|k| BoardCard::new(k.id.clone(), k.titolo.clone(), Text::body(k.titolo.clone())))))) .on_move(cx.listener(|this, m: &BoardMove, _, cx| { this.sposta(m); cx.notify(); })) ```

```rust
pub struct Board {
}  // campi non pub omessi
    // Livello su cui poggia la bacheca (default `Desk`): il velo laterale, che segnala le colonne oltre il bordo, sfuma verso questo colore.
    pub fn over(mut self, level: VeilLevel) -> Self {
    pub fn new(id: impl Into<ElementId>) -> Self {
    pub fn columns(mut self, columns: impl IntoIterator<Item = BoardColumn>) -> Self {
    // Larghezza delle colonne, se diversa da quella predefinita (7 volte `Shape::control_h`).
    pub fn column_width(mut self, w: Pixels) -> Self {
    // Altezza di ogni carta (tutte uguali), se diversa da una volta e mezza `Shape::control_h_lg`.
    pub fn card_height(mut self, h: Pixels) -> Self {
    pub fn on_move(mut self, f: impl Fn(&BoardMove, &mut Window, &mut App) + 'static) -> Self {
    // Dove una carta si può lasciare: `f(carta, da dove, colonna d'arrivo)`; di solito «esiste un'azione per questo
    pub fn accepts(mut self, f: impl Fn(&SharedString, BoardPos, usize) -> bool + 'static) -> Self {
```

### `BoardCard`

`kosmos::BoardCard` · `crates/kosmos/src/components/board.rs`

Carta di una colonna: chiave stabile, nome accessibile e contenuto.

```rust
pub struct BoardCard {
}  // campi non pub omessi
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>, content: impl IntoElement) -> Self {
```

### `BoardColumn`

`kosmos::BoardColumn` · `crates/kosmos/src/components/board.rs`

Colonna: chiave, titolo e carte.

```rust
pub struct BoardColumn {
}  // campi non pub omessi
    pub fn new(key: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
    // Le carte della colonna, già pronte.
    pub fn cards(mut self, cards: impl IntoIterator<Item = BoardCard>) -> Self {
    // `len` carte costruite a richiesta: `build(i)` si chiama solo per quelle in vista (colonne lunghe senza costo
    pub fn lazy_cards(mut self, len: usize, build: impl FnMut(usize) -> BoardCard + 'static) -> Self {
```

### `BoardMove`

`kosmos::BoardMove` · `crates/kosmos/src/components/board.rs`

Spostamento di una carta. `from`: dov'era; `to`: dove va, con l'indice che la carta avrà nella colonna d'arrivo dopo lo spostamento (stessa colonna: come in `ReorderList`, `remove(from.idx)` poi `insert(to.idx)`).

```rust
pub struct BoardMove {
    pub card: SharedString,
    pub from: BoardPos,
    pub to: BoardPos,
}  // campi non pub omessi
```

### `BoardPos`

`kosmos::BoardPos` · `crates/kosmos/src/components/board.rs`

Un posto della bacheca: colonna e indice nella colonna.

```rust
pub struct BoardPos {
    pub col: usize,
    pub idx: usize,
}  // campi non pub omessi
```

### `Breadcrumb`

`kosmos::Breadcrumb` · `crates/kosmos/src/components/breadcrumb.rs`

Percorso «Materie › Analisi 1 › Funzioni»: voci cliccabili, l'ultima è la corrente (non cliccabile, più marcata). Con `.max_width(px)` il percorso che non entra si accorcia in mezzo con «…» (tooltip con le voci nascoste); senza, non si accorcia. `.on_click(|id, w, cx| ..)` riceve l'id della voce.

```rust
pub struct Breadcrumb {
}  // campi non pub omessi
    pub fn new(crumbs: impl IntoIterator<Item = Crumb>) -> Self {
    // Id del percorso, base degli id delle voci (hover, focus, ispettore). Senza, deriva dagli id delle voci: serve
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
    pub fn max_width(mut self, w: Pixels) -> Self {
    pub fn on_click(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
```

### `BudgetBar`

`kosmos::BudgetBar` · `crates/kosmos/src/components/budget_bar.rs`

Spesa contro il suo tetto: nome a sinistra, «speso di tetto» a destra e la barra sotto, che avvisa da quattro quinti in su ed è d'errore al tetto. Spesa `None` = non misurata («—», traccia vuota); tetto `None` = nessun limite.

```rust
pub struct BudgetBar {
}  // campi non pub omessi
    pub fn new(label: impl Into<SharedString>, spent: Option<f64>, cap: Option<f64>) -> Self {
    // Unità dopo l'ultimo numero («€», «kWh»).
    pub fn unit(mut self, u: impl Into<SharedString>) -> Self {
    // Cifre decimali (default 0).
    pub fn decimals(mut self, d: usize) -> Self {
    // Con un id la barra scorre al nuovo valore.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
```

### `Button`

`kosmos::Button` · `crates/kosmos/src/components/button.rs`

```rust
pub struct Button {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
    pub fn variant(mut self, v: ButtonVariant) -> Self {
    pub fn primary(self) -> Self {
    pub fn ghost(self) -> Self {
    pub fn danger(self) -> Self {
    pub fn size(mut self, s: ButtonSize) -> Self {
    pub fn icon(mut self, name: impl Into<IconSource>) -> Self {
    pub fn disabled(mut self, d: bool) -> Self {
    // Operazione in corso: uno `Spinner` al posto dell'icona (o, senza icona, a sinistra dell'etichetta, che resta
    pub fn loading(mut self, l: bool) -> Self {
    // Azione negata ma visibile: bottone spento che dice perché in un suggerimento.
    pub fn disabled_reason(mut self, reason: impl Into<SharedString>) -> Self {
    // Scorciatoia mostrata a destra dell'etichetta («Ctrl ↵»), in un riquadro mono; il tasto vero lo gestisce chi la dichiara.
    pub fn shortcut(mut self, text: impl Into<SharedString>) -> Self {
    // Badge numerico (o breve testo) in un riquadro pieno dopo l'etichetta, mono: «Applica piano [14]».
    pub fn badge(mut self, text: impl Into<SharedString>) -> Self {
    // Etichetta lunga: il testo va a capo e il bottone cresce in altezza (`min_h`), a tutta larghezza, testo a sinistra.
    pub fn wrap(mut self, w: bool) -> Self {
    // Corpo dell'etichetta diverso da quello della taglia: una riga da leggere e non solo da premere.
    pub fn role_size(mut self, r: TypeRole) -> Self {
    // Etichetta a filo, senza margine ai lati: un ghost in colonna con altri testi si allinea a loro.
    pub fn flush(mut self) -> Self {
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
```

### `ButtonSize`

`kosmos::ButtonSize` · `crates/kosmos/src/components/button.rs`

```rust
pub enum ButtonSize {
    Sm,
    Md,
    Lg,
}
```

### `ButtonVariant`

`kosmos::ButtonVariant` · `crates/kosmos/src/components/button.rs`

```rust
pub enum ButtonVariant {
    /// Una sola per vista.
    Primary,
    Secondary,
    Ghost,
    Danger,
}
```

### `Callout`

`kosmos::Callout` · `crates/kosmos/src/components/callout.rs`

Avviso in linea (non un toast): fondo tenue del tono, icona, titolo opzionale e testo o figli arbitrari. `Tone::Ok` successo, `Warn` avviso, `Err` errore, `Accent`/`Neutral`/`Highlight` informazione.

```rust
pub struct Callout {
}  // campi non pub omessi
    pub fn new(tone: Tone) -> Self {
    // Cambia il tono dopo la costruzione (`Callout::new(tone)` lo dà subito).
    pub fn tone(mut self, tone: Tone) -> Self {
    // Scorciatoie per i quattro casi comuni.
    pub fn info(text: impl Into<SharedString>) -> Self {
    pub fn success(text: impl Into<SharedString>) -> Self {
    pub fn warning(text: impl Into<SharedString>) -> Self {
    pub fn error(text: impl Into<SharedString>) -> Self {
    // Icona diversa da quella del tono.
    pub fn icon(mut self, name: impl Into<IconSource>) -> Self {
    pub fn title(mut self, t: impl Into<SharedString>) -> Self {
    pub fn text(mut self, t: impl Into<SharedString>) -> Self {
    // Elemento d'azione a destra (un `Button` per riprovare, chiudere...).
    pub fn action(mut self, a: impl IntoElement) -> Self {
    // Resa «tipizzata» del mockup di Studio: barra piena a sinistra, bordo tenue del tono e titolo in maiuscoletto del
    pub fn marked(mut self, marked: bool) -> Self {
```

### `Card`

`kosmos::Card` · `crates/kosmos/src/components/card.rs`

Superficie `surface` con raggio `r_xl`; l'ombra segue `Elevation` e il tema (`card_shadow`).

```rust
pub struct Card {
}  // campi non pub omessi
    pub fn new() -> Self {
    pub fn elevation(mut self, e: Elevation) -> Self {
    // Livello della superficie: `Level::Raised` per una card dentro un'altra card (altrimenti, in chiaro, bianco su bianco).
    pub fn radius(mut self, r: RadiusStep) -> Self {
    pub fn level(mut self, l: Level) -> Self {
    pub fn padding(mut self, p: Pixels) -> Self {
    // Banda «Corner Aura» in alto (hero, card di una categoria).
    pub fn aura(mut self, a: CardAura) -> Self {
    // Segnaposto «aggiungi»: bordo tratteggiato, fondo trasparente e niente ombra né aura. Con `.on_click` resta cliccabile.
    pub fn dashed(mut self) -> Self {
    // Piede a due stati con l'altezza di `rest`: a riposo si vede `rest` (es. i chip), con il mouse sopra la card compare
    pub fn footer_swap(mut self, rest: impl IntoElement, hover: impl IntoElement) -> Self {
    // Occupa lo spazio libero della riga (`flex_1`).
    pub fn fill(mut self) -> Self {
    // Dà alla card uno stato proprio; richiesto da `on_click`.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
    // Card cliccabile; senza `.id(..)` il clic non è collegato.
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
```

### `CardAura`

`kosmos::CardAura` · `crates/kosmos/src/components/card.rs`

Luce d'angolo di una card: banda superiore sfumata dal colore verso il trasparente (`Palette::aura`; i temi senza decorazioni, come Mono, non la disegnano). Per hero e card in evidenza (es. il progetto, la categoria), non per card qualunque.

```rust
pub enum CardAura {
    /// Colore d'accento, banda alta 120 px (hero).
    Accent,
    /// Colore `series(i)`, banda alta 88 px (card di una categoria, di un progetto).
    Series(usize),
}
```

### `CellGrid`

`kosmos::CellGrid` · `crates/kosmos/src/components/cell_grid.rs`

Griglia a celle modificabili: intestazione, numero di riga, selezione da tastiera (frecce, Tab, Home/End), modifica con Invio, F2, doppio clic o digitando; Invio conferma e scende, Tab conferma e va a destra, Esc annulla. `on_commit(riga, colonna, testo)` riceve il testo confermato (indici delle sole righe modificabili); la griglia non cambia i dati: l'app li ricalcola e li rida con [`CellGrid::set_rows`]. Con [`CellGrid::set_completions`] il nome di funzione che si sta scrivendo si completa con ↑/↓ e Tab/Invio. Entità con stato: `cx.new(|cx| CellGrid::new(window, cx))`.

```rust
pub struct CellGrid {
}  // campi non pub omessi
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
    pub fn set_columns(&mut self, columns: impl IntoIterator<Item = GridColumn>, cx: &mut Context<Self>) {
    // Dati correnti: la selezione resta se esiste ancora.
    pub fn set_rows(&mut self, rows: impl IntoIterator<Item = GridRow>, cx: &mut Context<Self>) {
    // Nomi offerti dal completamento (es. funzioni): l'app li dà, la griglia non ne conosce nessuno.
    pub fn set_completions(&mut self, names: impl IntoIterator<Item = impl Into<SharedString>>, cx: &mut Context<Self>) {
    // Chiamata quando un testo viene confermato: `(riga, colonna, testo)`.
    pub fn on_commit(&mut self, f: impl Fn(usize, usize, SharedString, &mut Window, &mut App) + 'static) {
    // Cella selezionata `(riga, colonna)`.
    pub fn selected(&self) -> (usize, usize) {
    pub fn is_editing(&self) -> bool {
    pub fn select(&mut self, row: usize, col: usize, cx: &mut Context<Self>) {
```

### `ChatMessage`

`kosmos::ChatMessage` · `crates/kosmos/src/components/chat_message.rs`

Messaggio di una chat: il contenuto è fatto di figli arbitrari (testo, formule, blocchi come `FigureCard`, `Pill` di fonte), messi in colonna nel fumetto; `Pill`, `Button` e `IconButton` restano di larghezza naturale. Sotto il fumetto possono stare le azioni (copia, voto, rigenera).

```rust
pub struct ChatMessage {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, role: ChatRole) -> Self {
    pub fn user(id: impl Into<ElementId>) -> Self {
    pub fn assistant(id: impl Into<ElementId>) -> Self {
    // Nome o sigla da cui ricavare le iniziali dell'avatar (default «AI» per l'assistente, nessuno per l'utente).
    pub fn avatar(mut self, name: impl Into<SharedString>) -> Self {
    // Mostra i tre puntini «sta scrivendo» in coda al contenuto (fermi con il movimento ridotto).
    pub fn typing(mut self, typing: bool) -> Self {
    // Larghezza massima del messaggio (avatar compreso); default 760 px.
    pub fn max_width(mut self, w: Pixels) -> Self {
    // Azione sotto il fumetto (di solito un `IconButton`); ripetibile.
    pub fn action(mut self, a: impl IntoElement) -> Self {
```

### `ChatPanel`

`kosmos::ChatPanel` · `crates/kosmos/src/components/chat_panel.rs`

Pannello di conversazione: intestazione (icona, titolo, sessione, azioni), chip di contesto «sta guardando: …», messaggi che scorrono (di solito [`super::ChatMessage`]), avviso facoltativo e [`Composer`] in fondo. Non possiede lo stato: la vista dà i messaggi e il composer; per stare in coda ai messaggi passa il suo `ScrollHandle` e chiama `scroll_to_bottom()` quando ne arriva uno. Vive di solito dentro un [`crate::SideDock`].

```rust
pub struct ChatPanel {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
    // Nome della sessione accanto al titolo, in tono attenuato.
    pub fn session(mut self, s: impl Into<SharedString>) -> Self {
    // Azione a destra dell'intestazione (nuova chat, chiudi); ripetibile.
    pub fn action(mut self, a: impl IntoElement) -> Self {
    // Cosa sta guardando l'utente, in chip sotto l'intestazione: arriva al tutor come contesto. Ripetibile.
    pub fn context(mut self, c: impl Into<SharedString>) -> Self {
    pub fn message(mut self, m: impl IntoElement) -> Self {
    pub fn messages(mut self, m: impl IntoIterator<Item = impl IntoElement>) -> Self {
    // Cosa si vede finché non ci sono messaggi (suggerimenti di partenza).
    pub fn empty(mut self, e: impl IntoElement) -> Self {
    // Avviso sopra il composer (es. «chiedere vale come aiuto»).
    pub fn notice(mut self, n: impl Into<SharedString>) -> Self {
    pub fn composer(mut self, c: Composer) -> Self {
    // Handle dello scorrimento dei messaggi, per seguire l'ultimo.
    pub fn scroll_handle(mut self, h: &ScrollHandle) -> Self {
```

### `ChatRole`

`kosmos::ChatRole` · `crates/kosmos/src/components/chat_message.rs`

Chi parla in un [`ChatMessage`].

```rust
pub enum ChatRole {
    /// L'utente: fumetto in accento, allineato a destra, senza avatar.
    User,
    /// L'assistente: fumetto su `surface` con ombra, avatar a sinistra.
    Assistant,
}
```

### `check_state`

`kosmos::check_state` · `crates/kosmos/src/components/check_list.rs`

Nessuna, alcune o tutte le righe spuntate (una lista vuota è `None`).

```rust
pub fn check_state(checked: &[bool]) -> CheckState {
```

### `Checkbox`

`kosmos::Checkbox` · `crates/kosmos/src/components/checkbox.rs`

Casella con etichetta: spuntata = `primary` con segno, vuota = bordo `line_strong`. Lo stato lo possiede la vista (`on_click` lo inverte, come `Switch`); tutta la riga, etichetta compresa, è cliccabile.

```rust
pub struct Checkbox {
}  // campi non pub omessi
    // `label` è il testo accanto alla casella e il suo nome accessibile: obbligatorio (P-20).
    pub fn new(id: impl Into<ElementId>, checked: bool, label: impl Into<SharedString>) -> Self {
    // Stato misto (alcuni sì, altri no): fondo pieno con un trattino, come la casella «tutti» di una lista.
    pub fn mixed(mut self, m: bool) -> Self {
    // L'etichetta resta solo nome accessibile, non disegnata: per una casella il cui testo sta fuori (intestazione di lista).
    pub fn hide_label(mut self) -> Self {
    pub fn enabled(mut self, e: bool) -> Self {
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
```

### `CheckList`

`kosmos::CheckList` · `crates/kosmos/src/components/check_list.rs`

Lista con una casella per riga e la riga «tutti» in testa (stato misto) con il conteggio dei selezionati. Lo stato lo possiede la vista: `on_toggle` riceve l'indice e il nuovo valore, `on_toggle_all` il nuovo valore di tutte. Le scritte («Seleziona tutto», «3 di 4 attive») le dà l'app.

```rust
pub struct CheckList {
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, select_all: impl Into<SharedString>) -> Self {
    // Conteggio mostrato a sinistra della riga «tutti» (es. «3 di 4 attive»).
    pub fn count(mut self, c: impl Into<SharedString>) -> Self {
    pub fn row(mut self, r: CheckRow) -> Self {
    pub fn rows(mut self, rs: impl IntoIterator<Item = CheckRow>) -> Self {
    pub fn on_toggle(mut self, f: impl Fn(usize, bool, &mut Window, &mut App) + 'static) -> Self {
    pub fn on_toggle_all(mut self, f: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
```

### `CheckRow`

`kosmos::CheckRow` · `crates/kosmos/src/components/check_list.rs`

Riga di una `CheckList`: icona o tessera iniziale, titolo (due righe al massimo), riga secondaria, menu opzionale.

```rust
pub struct CheckRow {
}  // campi non pub omessi
    pub fn new(title: impl Into<SharedString>, checked: bool) -> Self {
    // Slot iniziale, di norma un `IconTile` piccolo.
    pub fn leading(mut self, el: impl IntoElement) -> Self {
    // Riga secondaria (`fg3`): testo, o un elemento composto (pallino di stato, `Pill`).
    pub fn subtitle(mut self, el: impl IntoElement) -> Self {
    // Riga attenuata (es. fonte esclusa); la casella resta attiva.
    pub fn dimmed(mut self, d: bool) -> Self {
    // Menu «⋯» della riga, visibile col mouse sopra: `|menu, _, _| menu.item(menu_item(…))`.
    pub fn menu(mut self, build: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static) -> Self {
```

### `CheckState`

`kosmos::CheckState` · `crates/kosmos/src/components/check_list.rs`

Stato della casella «tutti» di una lista di caselle.

```rust
pub enum CheckState {
    None,
    Some,
    All,
}
    // Valore che la casella «tutti» imposta al clic: da tutte spuntate si svuota, altrimenti si spunta tutto.
    pub fn toggled(self) -> bool {
```

### `ChipGroup`

`kosmos::ChipGroup` · `crates/kosmos/src/components/chip_group.rs`

Filtri a **selezione multipla** che vanno a capo: ogni chip è acceso o spento secondo `selected` (le chiavi attive, stato della vista) e un clic chiama `on_toggle(chiave)`; la vista aggiunge o toglie la chiave. Per una scelta singola usa `Segmented::wrap(true)`.

```rust
pub struct ChipGroup {
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, options: impl IntoIterator<Item = impl Into<ChipOption>>) -> Self {
    // Chiavi dei chip accesi.
    pub fn selected(mut self, keys: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
    pub fn on_toggle(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
```

### `ChipOption`

`kosmos::ChipOption` · `crates/kosmos/src/components/chip_group.rs`

Una scelta di un [`ChipGroup`]: chiave restituita alle closure ed etichetta mostrata.

```rust
pub struct ChipOption {
}  // campi non pub omessi
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
```

### `clamp_percent`

`kosmos::clamp_percent` · `crates/kosmos/src/components/progress.rs`

Percentuale ammessa: 0-100, un valore non numerico vale 0.

```rust
pub fn clamp_percent(p: f32) -> f32 {
```

### `clean_marks`

`kosmos::clean_marks` · `crates/kosmos/src/components/highlight.rs`

Intervalli (byte) utilizzabili: dentro il testo, su confini di carattere, in ordine e disgiunti. Un intervallo storto si scarta: chi li produce (un indice di ricerca) non deve poter far cadere il disegno.

```rust
pub fn clean_marks(text: &str, marks: &[(u32, u32)]) -> Vec<(usize, usize)> {
```

### `Collapsible`

`kosmos::Collapsible` · `crates/kosmos/src/components/collapse.rs`

Regione che si apre e si chiude in altezza. Lo stato `open` è dell'app (controllato); il componente anima solo.  ```ignore Collapsible::new("dettagli", self.open).child(intestazione).content(corpo) ```

```rust
pub struct Collapsible {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, open: bool) -> Self {
    // Ciò che si apre e si chiude; i figli (`child`) restano sempre visibili sopra.
    pub fn content(mut self, c: impl IntoElement) -> Self {
```

### `Combobox`

`kosmos::Combobox` · `crates/kosmos/src/components/combobox.rs`

Scelta di una voce da un elenco lungo, con ricerca per digitazione: tendina di gpui-component (frecce, Invio e Esc compresi) vestita dai token. Senza entità: la voce scelta (indice) la passa la vista a ogni render e `on_change` riceve l'indice nell'elenco originale, mai col filtro in mezzo, una volta per scelta.

```rust
pub struct Combobox {
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, options: impl IntoIterator<Item = impl Into<SharedString>>, selected: Option<usize>) -> Self {
    // Testo con nessuna voce scelta (default: «Scegli…» dai testi dell'app).
    pub fn placeholder(mut self, p: impl Into<SharedString>) -> Self {
    pub fn width(mut self, w: Pixels) -> Self {
    pub fn disabled(mut self, d: bool) -> Self {
    pub fn on_change(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
```

### `Composer`

`kosmos::Composer` · `crates/kosmos/src/components/composer.rs`

Barra di scrittura di una chat: campo multilinea che cresce con il testo (fino a sei righe), invio, stop durante lo streaming, slot a sinistra (allegati, selettore) e a destra (dettatura) del campo e riga di chip/azioni rapide sopra.  Lo stato lo possiede la vista e si crea con [`Composer::state`]; Enter invia e Shift+Enter va a capo, collegando l'invio da tastiera con [`Composer::subscribe_send`] (il bottone usa `on_send`).

```rust
pub struct Composer {
}  // campi non pub omessi
    pub fn new(state: &Entity<TextareaState>) -> Self {
    // Opt-in alla tastiera a schermo (`KeyboardDock`): con il focus il campo diventa il bersaglio dei tasti.
    pub fn math_keyboard(mut self, on: bool) -> Self {
    // Stato del campo: da tenere in un campo della vista. Enter non va a capo (invia), Shift+Enter sì.
    pub fn state(placeholder: impl Into<SharedString>, window: &mut Window, cx: &mut Context<TextareaState>) -> TextareaState {
    // Chiama `f` quando l'utente preme Enter (senza Shift) nel campo; la `Subscription` va tenuta nella vista.
    pub fn subscribe_send<V: 'static>(
        state: &Entity<TextareaState>,
        window: &Window,
        cx: &mut Context<V>,
        f: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
    ) -> Subscription {
    // Durante lo streaming il bottone d'invio diventa «stop» e chiama `on_stop`.
    pub fn streaming(mut self, streaming: bool) -> Self {
    // Clic sul bottone d'invio; disattivato mentre il campo è vuoto.
    pub fn on_send(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    pub fn on_stop(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    // Chip o azioni rapide sopra la barra (es. `Pill` cliccabili); ripetibile.
    pub fn above(mut self, el: impl IntoElement) -> Self {
    // A sinistra del campo (allegato, selettore del modello); ripetibile.
    pub fn leading(mut self, el: impl IntoElement) -> Self {
    // Fra il campo e il bottone d'invio (dettatura); ripetibile.
    pub fn trailing(mut self, el: impl IntoElement) -> Self {
```

### `ControlledSlider`

`kosmos::ControlledSlider` · `crates/kosmos/src/components/slider.rs`

Slider **senza entità**: il valore sta nella vista, che lo passa a ogni render e lo riaggiorna in `on_change`. Sotto tiene uno `SliderState` per id (stato di elemento), così trascinamento e cursore sono quelli di [`Slider`]. `min`/`max` default 0 e 1 (una frazione); con altri estremi `on_change` riceve il valore in quelle unità.

```rust
pub struct ControlledSlider {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, value: f32) -> Self {
    // Estremi del valore (default 0 e 1).
    pub fn range(mut self, min: f32, max: f32) -> Self {
    // Nome accessibile (non visibile). Dentro un `LabeledField` non serve.
    pub fn label(mut self, l: impl Into<SharedString>) -> Self {
    pub fn step(mut self, step: f32) -> Self {
    pub fn disabled(mut self, d: bool) -> Self {
    // Chiamata al rilascio del cursore, con il valore finale: anteprima in `on_change` mentre si trascina,
    pub fn on_release(mut self, f: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
    // Chiamata a ogni spostamento del cursore, con il valore già arrotondato al passo.
    pub fn on_change(mut self, f: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
```

### `count_at`

`kosmos::count_at` · `crates/kosmos/src/components/motion_math.rs`

Valore di un numero che conta: da `from` a `to` dopo `elapsed` su `dur`.

```rust
pub fn count_at(from: f64, to: f64, elapsed: Duration, dur: Duration, easing: Easing, reduce: bool) -> f64 {
```

### `count_value`

`kosmos::count_value` · `crates/kosmos/src/components/count_up.rs`

Valore da mostrare ora per un numero che conta verso `target` (`Motion::slow`, partendo da dove si trovava). Il primo valore compare senza animazione; ignoto (`None` o non finito) resta `None` e azzera lo stato, quindi il numero che torna noto non parte da un valore vecchio. Con il movimento ridotto è sempre `target`.

```rust
pub fn count_value(id: &ElementId, target: Option<f64>, window: &mut Window, cx: &mut App) -> Option<f64> {
```

### `CountUp`

`kosmos::CountUp` · `crates/kosmos/src/components/count_up.rs`

Numero che conta da quello vecchio al nuovo: formattazione di `MetricTile` (`metric_text`), ignoto «—» senza animazione. Eredita stile del testo dal genitore.

```rust
pub struct CountUp {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, value: Option<f64>) -> Self {
```

### `Crumb`

`kosmos::Crumb` · `crates/kosmos/src/components/breadcrumb.rs`

Voce di un [`Breadcrumb`]: `id` torna al gestore del clic.

```rust
pub struct Crumb {
    pub id: SharedString,
    pub label: SharedString,
    pub icon: Option<IconSource>,
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
    // `IconTile` Xs davanti all'etichetta (la sezione con la sua icona).
    pub fn icon(mut self, i: impl Into<IconSource>) -> Self {
```

### `CrumbSlot` (`Slot`)

`kosmos::CrumbSlot` · `crates/kosmos/src/components/breadcrumb.rs`

Cosa si disegna di un percorso troppo largo: una voce o il «…» che ne sostituisce alcune.

```rust
pub enum Slot {
    Item(usize),
    Ellipsis,
}
```

### `DatePicker`

`kosmos::DatePicker` · `crates/kosmos/src/components/date_picker.rs`

Scelta di una data: campo che mostra «AAAA-MM-GG» e apre un mese. Invio sul campo apre; nel mese le frecce muovono di giorno (↑/↓ di settimana), PagSu/PagGiù di mese, Invio sceglie e chiude; Esc chiude e il fuoco torna al campo. Lo stato lo possiede la vista: `value` a ogni render, `on_change` una volta per data scelta (mai la già scelta).

```rust
pub struct DatePicker {
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, value: Option<CalDate>) -> Self {
    // Oggi: marcato nel mese e mese mostrato quando non c'è una data scelta (le app passano la data del loro orologio).
    pub fn today(mut self, d: CalDate) -> Self {
    // Come `today` con l'orologio di sistema (`CalDate::today()`, UTC): per le app senza un loro orologio.
    pub fn today_now(self) -> Self {
    // Testo senza data (default: «Scegli una data»).
    pub fn placeholder(mut self, p: impl Into<SharedString>) -> Self {
    pub fn disabled(mut self, d: bool) -> Self {
    // Parte con il mese aperto (collaudi e catture).
    pub fn open_initially(mut self, o: bool) -> Self {
    pub fn on_change(mut self, f: impl Fn(CalDate, &mut Window, &mut App) + 'static) -> Self {
```

### `DateTile`

`kosmos::DateTile` · `crates/kosmos/src/components/date_tile.rs`

Tessera data tinta: mese breve in maiuscolo sopra e giorno grande sotto, su tinta tenue di un colore di serie o di un tono, con bordo di 1 px al 20% (la sorella data di [`IconTile`](super::IconTile): stessi raggi e stesse taglie). Le stringhe arrivano dal chiamante: non calcola date. Nello slot iniziale di `ListRow`: `.leading(DateTile::new("dic", "9"))`.

```rust
pub struct DateTile {
}  // campi non pub omessi
    pub fn new(month: impl Into<SharedString>, day: impl Into<SharedString>) -> Self {
    // Colore `p.series(i)` (il colore della materia o della serie dell'elenco).
    pub fn series(mut self, i: usize) -> Self {
    pub fn tone(mut self, t: Tone) -> Self {
    // Taglia del riquadro; default `Md` (46 × 50 px).
    pub fn size(mut self, s: TileSize) -> Self {
    // Larghezza e altezza: il lato di `IconTile` più `s1_5` e più `s2_5` (Md = 46 × 50).
    pub fn dims(size: TileSize, sp: &Space) -> (Pixels, Pixels) {
```

### `DiffHunk`

`kosmos::DiffHunk` · `crates/kosmos/src/components/diff_view.rs`

Blocco di un diff: `removed` sono le righe tolte a partire dalla riga `old_start` (da 1), `added` quelle messe al loro posto. `context` (facoltativo) sono le righe invariate subito prima. Il diff lo calcola l'app.

```rust
pub struct DiffHunk {
    pub id: SharedString,
    pub old_start: usize,
    pub removed: Vec<SharedString>,
    pub added: Vec<SharedString>,
    pub context: Vec<SharedString>,
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, old_start: usize, removed: impl IntoIterator<Item = impl Into<SharedString>>, added: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
    // Righe invariate prima del blocco (grigie, senza segno).
    pub fn context(mut self, lines: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
```

### `DiffView`

`kosmos::DiffView` · `crates/kosmos/src/components/diff_view.rs`

Diff unificato di sola vista: ogni blocco è un riquadro con intestazione («Dalla riga n»), righe monospazio con gronda (numero della riga vecchia e segno `−`/`+`) e sfondo tenue di `Tone::Err`/`Tone::Ok`. Con `.on_toggle(f)` ogni intestazione ha una casella «scelto»: lo stato (`.chosen(ids)`) lo possiede il chiamante, che applica il testo.

```rust
pub struct DiffView {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, hunks: impl IntoIterator<Item = DiffHunk>) -> Self {
    // Id dei blocchi «scelti» (casella spuntata).
    pub fn chosen(mut self, ids: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
    // Mostra la casella di scelta in ogni intestazione; `f` riceve l'id del blocco cliccato.
    pub fn on_toggle(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
    // Nasconde la colonna dei numeri di riga (default: visibile).
    pub fn numbers(mut self, show: bool) -> Self {
```

### `Dock`

`kosmos::Dock` · `crates/kosmos/src/components/nav.rs`

Barra galleggiante (a pillola se il tema lo vuole) per gli schermi stretti; il posizionamento è di chi la usa.

```rust
pub struct Dock {
}  // campi non pub omessi
    pub fn new(items: Vec<DockItem>) -> Self {
```

### `DockItem`

`kosmos::DockItem` · `crates/kosmos/src/components/nav.rs`

Elemento del [`Dock`]: icona sopra, etichetta sotto.

```rust
pub struct DockItem {
    pub id: ElementId,
    pub icon: IconSource,
    pub label: SharedString,
    pub active: bool,
    pub on_click: Option<OnClick>,
    pub anchor: Option<SharedString>,
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, icon: impl Into<IconSource>, label: impl Into<SharedString>, active: bool) -> Self {
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
    // Registra la voce come bersaglio `key` di un [`crate::Tour`].
    pub fn anchor(mut self, key: impl Into<SharedString>) -> Self {
```

### `Dot`

`kosmos::Dot` · `crates/kosmos/src/components/badge.rs`

Pallino di stato da solo (senza etichetta), con l'alone del preset.

```rust
pub struct Dot {
}  // campi non pub omessi
    pub fn new(tone: Tone) -> Self {
```

### `Drop`

`kosmos::components::tree::Drop` · `crates/kosmos/src/components/tree/drop.rs`

Dove cade il trascinamento; gli indici sono di voce.

```rust
pub enum Drop {
    Before(u32),
    Into(u32),
    After(u32),
}
```

### `drop_target`

`kosmos::components::tree::drop_target` · `crates/kosmos/src/components/tree/drop.rs`

Destinazione per l'ordinata `y` (relativa alla cima della prima riga, righe alte `row_h`). Quarto alto = prima, quarto basso = dopo, metà centrale = dentro se la voce è `droppable` (altrimenti si divide a metà fra prima e dopo). `None` fuori dalle righe o se il bersaglio è una voce trascinata o un suo discendente (rilasciare un nodo in se stesso lo staccherebbe dall'albero).

```rust
pub fn drop_target(rows: &[Row], items: &[TreeItemGeom], dragged: &[u32], y: f32, row_h: f32) -> Option<Drop> {
```

### `DropZone`

`kosmos::DropZone` · `crates/kosmos/src/components/media.rs`

Zona dove si rilasciano file dal sistema: bordo tratteggiato, e con file trascinati sopra bordo e fondo dell'accento. `on_drop` riceve i percorsi una volta sola per rilascio. Per chi non può trascinare (tastiera), `on_browse` la rende un bottone focalizzabile (Invio o clic) con cui l'app apre la propria scelta file.

```rust
pub struct DropZone {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>) -> Self {
    pub fn on_drop(mut self, f: impl Fn(&[PathBuf], &mut Window, &mut App) + 'static) -> Self {
    pub fn on_browse(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
```

### `eased`

`kosmos::eased` · `crates/kosmos/src/components/motion.rs`

Avanzamento curvo (0-1) dopo `elapsed` su una transizione lunga `dur`.

```rust
pub fn eased(elapsed: Duration, dur: Duration, easing: Easing) -> f32 {
```

### `eased_level`

`kosmos::eased_level` · `crates/kosmos/src/components/motion.rs`

Valore 0-1 dell'elemento `id` che segue `target` (0 o 1) in `dur`: interrompibile (un cambio di meta a metà corsa riparte dal valore corrente) e, con il movimento ridotto, subito al valore finale. Chiede fotogrammi solo mentre corre.

```rust
pub fn eased_level(id: &ElementId, name: &'static str, target: f32, dur: Duration, easing: Easing, window: &mut Window, cx: &mut App) -> f32 {
```

### `EmptyState`

`kosmos::EmptyState` · `crates/kosmos/src/components/states.rs`

Non c'è niente da mostrare **e lo sappiamo**; un dato non letto non è questo.

```rust
pub struct EmptyState {
}  // campi non pub omessi
    pub fn new(title: impl Into<SharedString>) -> Self {
    // Seconda riga, più tenue: cosa fare (es. capacità assente su questo host: `.icon(Lock).detail(perché).hint(cosa fare)`).
    pub fn hint(mut self, h: impl Into<SharedString>) -> Self {
    pub fn icon(mut self, name: impl Into<IconSource>) -> Self {
    pub fn detail(mut self, d: impl Into<SharedString>) -> Self {
    pub fn action(mut self, a: impl IntoElement) -> Self {
```

### `enter_done`

`kosmos::enter_done` · `crates/kosmos/src/components/motion_math.rs`

L'ingresso è finito: niente più fotogrammi da chiedere.

```rust
pub fn enter_done(elapsed: Duration, delay: Duration, dur: Duration, reduce: bool) -> bool {
```

### `enter_progress`

`kosmos::enter_progress` · `crates/kosmos/src/components/motion_math.rs`

Avanzamento (0-1) di un ingresso dopo `elapsed`, con `delay` di attesa e `dur` di corsa. Con `reduce` è subito 1.

```rust
pub fn enter_progress(elapsed: Duration, delay: Duration, dur: Duration, easing: Easing, reduce: bool) -> f32 {
```

### `ErrorState`

`kosmos::ErrorState` · `crates/kosmos/src/components/states.rs`

Qualcosa è andato storto: dice cosa, e offre (se c'è) l'azione per riprovare.

```rust
pub struct ErrorState {
}  // campi non pub omessi
    pub fn new(title: impl Into<SharedString>) -> Self {
    // Icona diversa da quella del preset (`Controls::error_icon`).
    pub fn icon(mut self, name: impl Into<IconSource>) -> Self {
    pub fn detail(mut self, d: impl Into<SharedString>) -> Self {
    pub fn action(mut self, a: impl IntoElement) -> Self {
```

### `excerpt`

`kosmos::excerpt` · `crates/kosmos/src/components/preview_card.rs`

Estratto di al più `max` caratteri: taglia sull'ultimo spazio e aggiunge «…»; il testo corto resta com'è. Gli a capo e gli spazi multipli diventano uno spazio solo.

```rust
pub fn excerpt(text: &str, max: usize) -> String {
```

### `Expansion`

`kosmos::components::tree::Expansion` · `crates/kosmos/src/components/tree/item.rs`

Insieme degli id aperti (stato dell'app, per id: sopravvive a `set_items`).

```rust
pub struct Expansion(HashSet<SharedString>);
    pub fn new(open: impl IntoIterator<Item = SharedString>) -> Self {
    pub fn is_open(&self, id: &str) -> bool {
    // Imposta; `true` se è cambiato.
    pub fn set(&mut self, id: SharedString, open: bool) -> bool {
    // Maschera per indice di voce, nel buffer riusato, come la vuole `Flattener`.
    pub fn mask(&self, items: &[TreeItem], out: &mut Vec<bool>) {
```

### `Field`

`kosmos::Field` · `crates/kosmos/src/components/field.rs`

Involucro dell'`Input` di gpui-component con altezza, raggio e bordo del tema. Lo stato lo possiede la vista.

```rust
pub struct Field {
}  // campi non pub omessi
    pub fn new(state: &Entity<InputState>) -> Self {
    // Campo da ricerca di pagina: 56 px, testo nel ruolo `lead`, icona di 21 px, raggio `r_lg` e superficie in rilievo
    pub fn tall(mut self) -> Self {
    // Nome accessibile del campo (non visibile: lo legge l'ispettore e un lettore di schermo). Dentro un `LabeledField` non
    pub fn label(mut self, l: impl Into<SharedString>) -> Self {
    // A cosa serve il campo, per la tastiera a schermo del sistema. Un campo mascherato è una password (o un PIN, se numerico)
    pub fn purpose(mut self, purpose: TextPurpose) -> Self {
    // Testo che la tastiera non deve ricordare né suggerire (numero di carta, dato sanitario). I segreti lo sono già.
    pub fn sensitive(mut self, sensitive: bool) -> Self {
    // Opt-in alla tastiera a schermo (`KeyboardDock`): quando il campo ha il focus diventa il bersaglio dei tasti, finché un altro
    pub fn math_keyboard(mut self, on: bool) -> Self {
    // Elemento a destra del campo, dopo tutto il resto: per esempio `Kbd::new("/")`, il suggerimento della scorciatoia.
    pub fn trailing(mut self, el: impl IntoElement) -> Self {
    // Icona a sinistra (es. la lente di una ricerca).
    pub fn icon(mut self, name: impl Into<IconSource>) -> Self {
    // Contenuto non valido: bordo `err`.
    pub fn invalid(mut self, invalid: bool) -> Self {
    // Per un campo mascherato (`InputState::masked(true)`): un occhio in coda mostra o nasconde il testo, ed è raggiungibile
    pub fn revealable(mut self) -> Self {
    // Con del testo compare una «x» che svuota il campo (ricerche).
    pub fn clearable(mut self, clearable: bool) -> Self {
    // Non modificabile: opacità ridotta e `Input` disabilitato. Dentro un `LabeledField` il motivo sta nella nota.
    pub fn disabled(mut self, disabled: bool) -> Self {
    // Larghezza piena con l'altezza di controllo fissa: da usare in una colonna (`flex_col`), dove il `flex_1` di
    pub fn full_width(mut self) -> Self {
    // Unità di misura a destra, dentro il campo, in `fg3` e monospazio.
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
    // Esempio da offrire: finché il campo non lo contiene compare «Usa l'esempio», che con un clic lo scrive nel campo.
    pub fn example(mut self, example: impl Into<SharedString>) -> Self {
    // Chiamata dopo che «Usa l'esempio» ha riempito il campo (per rivalidare, ricalcolare).
    pub fn on_use_example(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    pub fn width(mut self, w: Pixels) -> Self {
```

### `FieldInfo`

`kosmos::FieldInfo` · `crates/kosmos/src/components/field_info.rs`

Che cosa sa un campo di sé stesso, per la scheda ⓘ. Tutto opzionale: le righe vuote non si disegnano. `FieldInfo::new("Il numero di giri").unit("giri/min").domain("da 0 a 6000").example("1200")`.

```rust
pub struct FieldInfo {
    pub description: SharedString,
    pub unit: Option<SharedString>,
    pub domain: Option<SharedString>,
    pub example: Option<SharedString>,
    pub extra: Vec<(SharedString, SharedString)>,
}  // campi non pub omessi
    pub fn new(description: impl Into<SharedString>) -> Self {
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
    pub fn domain(mut self, domain: impl Into<SharedString>) -> Self {
    pub fn example(mut self, example: impl Into<SharedString>) -> Self {
    // Una riga libera «etichetta → valore» (es. «Precisione», «±0,1»), dopo quelle fisse.
    pub fn row(mut self, label: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
    // Le righe «etichetta → valore» presenti, nell'ordine Unità, Dominio, Esempio e poi le libere; `true` = valore da comporre in codice.
    pub fn rows(&self, l: &FieldLabels) -> Vec<(SharedString, SharedString, bool)> {
```

### `FigureCard`

`kosmos::FigureCard` · `crates/kosmos/src/components/figure_card.rs`

Blocco grafico dentro un messaggio o una pagina: intestazione (icona, titolo, nota, azioni a destra), corpo arbitrario (un `Plot`, un canvas dell'app) di altezza fissa, riga di controlli e piè libero (es. «Calcolato dal motore»).

```rust
pub struct FigureCard {
}  // campi non pub omessi
    pub fn new(title: impl Into<SharedString>) -> Self {
    pub fn icon(mut self, name: impl Into<IconSource>) -> Self {
    // Testo secondario accanto al titolo (es. «sposta a e b»).
    pub fn note(mut self, n: impl Into<SharedString>) -> Self {
    // Azione a destra dell'intestazione (di solito un `IconButton` con tooltip: apri, stacca, schermo intero).
    pub fn action(mut self, a: impl IntoElement) -> Self {
    // Altezza del corpo; senza, il corpo prende quella dei figli.
    pub fn body_height(mut self, h: Pixels) -> Self {
    pub fn control(mut self, c: FigureControl) -> Self {
    // Riga sotto i controlli.
    pub fn footer(mut self, f: impl IntoElement) -> Self {
```

### `FigureControl`

`kosmos::FigureControl` · `crates/kosmos/src/components/figure_card.rs`

Un controllo sotto la figura: etichetta a sinistra, valore in mono a destra, sotto il controllo vero e proprio (di solito uno [`ControlledSlider`](super::ControlledSlider) o uno `Slider`). Più controlli stanno in riga in parti uguali.

```rust
pub struct FigureControl {
}  // campi non pub omessi
    pub fn new(label: impl Into<SharedString>, value: impl Into<SharedString>, control: impl IntoElement) -> Self {
```

### `fit_crumbs` (`fit`)

`kosmos::fit_crumbs` · `crates/kosmos/src/components/breadcrumb.rs`

Quali voci mostrare in `avail` pixel, date le larghezze `widths` delle voci, quella di un separatore (`sep`) e quella del «…» (`dots`). Ordine di rinuncia: prima si nascondono le voci in mezzo (la prima e l'ultima restano, poi si riprendono quante più voci finali possibile); se nemmeno prima+«…»+ultima entra, resta «…» + ultima, e l'ultima si accorcia da sola. Pura: testata senza finestra.

```rust
pub fn fit(widths: &[f32], sep: f32, dots: f32, avail: f32) -> Vec<Slot> {
```

### `fit_tool_bar` (`fit`)

`kosmos::fit_tool_bar` · `crates/kosmos/src/components/tool_bar/logic.rs`

Scelta in tre passi: tutte le etichette; solo quella del gruppo attivo; gruppi a sola icona e quelli che non stanno nel menu «altro». Il gruppo attivo resta in barra finché c'è posto per lui, gli altri si tolgono dalla coda (il primo che non entra ferma l'elenco: l'ordine in barra non si salta).

```rust
pub fn fit(groups: &[Measure], active: Option<usize>, avail: f32, k: &Metrics) -> Fit {
```

### `FitText`

`kosmos::FitText` · `crates/kosmos/src/components/fit_text.rs`

Riempie il riquadro del genitore, che ne decide larghezza e altezza: il corpo è il più grande che ci sta.  Di norma il testo sta in basso a destra, come un valore su uno schermo; [`centered`](Self::centered) lo mette al centro.

```rust
pub struct FitText {
}  // campi non pub omessi
    pub fn new(text: impl Into<SharedString>) -> Self {
    // Nodo dell'ispettore con questo id e il testo intero.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
    pub fn ink(mut self, ink: Ink) -> Self {
    // Colore di stato al posto del tono.
    pub fn tone(mut self, tone: Tone) -> Self {
    // Corpo massimo; senza, lo decide solo l'altezza del riquadro.
    pub fn max(mut self, size: Pixels) -> Self {
    pub fn centered(mut self) -> Self {
```

### `flatten`

`kosmos::components::tree::flatten` · `crates/kosmos/src/components/tree/flat.rs`

Comodità che alloca: per i test e i chiamanti che non misurano.

```rust
pub fn flatten(items: &[TreeItemGeom], open: &[bool], filter: Option<&str>) -> Vec<Row> {
```

### `Flattener`

`kosmos::components::tree::Flattener` · `crates/kosmos/src/components/tree/flat.rs`

Appiattitore con i buffer di lavoro riusati fra le chiamate: nessuna allocazione a regime.

```rust
pub struct Flattener {
}  // campi non pub omessi
    pub fn new() -> Self {
    // Riempie `out` (svuotato prima). `open[i]` = voce `i` espansa (indice mancante = chiusa).
    pub fn flatten(&mut self, items: &[TreeItemGeom], open: &[bool], filter: Option<&str>, out: &mut Vec<Row>) {
```

### `FlipCard`

`kosmos::FlipCard` · `crates/kosmos/src/components/flip_card.rs`

Carta a due facce, fronte e retro come elementi qualsiasi. Lo stato «girata» è del chiamante: clic, Invio o Spazio (con il focus sulla carta) chiamano `on_flip(nuovo_stato)` e il chiamante lo rimette in `.flipped(..)`. Il ribaltamento è una dissolvenza fra le facce in `motion.slow` (GPUI non ha trasformazioni 3D); con il movimento ridotto è istantaneo. Il retro ha un tenue riflesso d'accento. Larghezza 560 px al più (`.width(..)` per una più stretta), rapporto 16:10.  ```ignore FlipCard::new("carta").flipped(self.girata).front(domanda).back(risposta) .on_flip(move |g, _, cx| this.update(cx, |s, cx| { s.girata = g; cx.notify(); })) ```

```rust
pub struct FlipCard {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>) -> Self {
    pub fn flipped(mut self, flipped: bool) -> Self {
    pub fn front(mut self, el: impl IntoElement) -> Self {
    pub fn back(mut self, el: impl IntoElement) -> Self {
    // Nome accessibile della carta (lo legge l'ispettore): di solito il testo del fronte.
    pub fn label(mut self, l: impl Into<SharedString>) -> Self {
    // Larghezza voluta, mai oltre 560 px; l'altezza segue il rapporto 16:10.
    pub fn width(mut self, w: Pixels) -> Self {
    // Chiamata con il nuovo stato (`!flipped`) a ogni clic o Spazio.
    pub fn on_flip(mut self, f: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
```

### `FocusGroup`

`kosmos::components::interact::FocusGroup` · `crates/kosmos/src/components/interact/group.rs`

Contenitore «un gruppo, una fermata» per controlli di Kosmos: Tab entra sul selezionato (o sull'ultimo percorso, o sul primo) ed esce con una pressione; frecce, Home e Fine muovono il focus dentro, a giro, saltando i disabilitati. Muovere il focus non seleziona: Invio o Spazio attivano. Si veste come un `div`. `FocusGroup::new("risultati").vertical().flex().flex_col().children(righe)` con righe [`ListRow`](crate::ListRow).

```rust
pub struct FocusGroup {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>) -> Self {
    // ↑ e ↓ invece di ← e →.
    pub fn vertical(mut self) -> Self {
    // Tutte le frecce: per i gruppi che vanno a capo.
    pub fn wrapping(mut self) -> Self {
```

### `force_for`

`kosmos::components::interact::force_for` · `crates/kosmos/src/components/interact/force.rs`

Stato imposto al solo controllo `id` (la matrice della pagina «Stati»); `None` lo toglie. Vince sullo stato globale.

```rust
pub fn force_for(id: impl Into<ElementId>, state: Option<ForcedState>) {
```

### `forced`

`kosmos::components::interact::forced` · `crates/kosmos/src/components/interact/force.rs`

Lo stato imposto a `id`, se c'è.

```rust
pub fn forced(id: &ElementId) -> Option<ForcedState> {
```

### `ForcedState`

`kosmos::components::interact::ForcedState` · `crates/kosmos/src/components/interact/force.rs`

Stato imposto a un controllo del nucleo.

```rust
pub enum ForcedState {
    Hover,
    Press,
    Focus,
    Disabled,
    /// File del sistema trascinati sopra una `DropZone`.
    Drop,
}
    pub fn as_str(self) -> &'static str {
    pub fn parse(s: &str) -> Option<Self> {
    // `KOSMOS_FORCE_STATE=hover|press|focus|disabled|drop` (vetrina e galleria).
    pub fn from_env() -> Option<Self> {
```

### `geoms`

`kosmos::components::tree::geoms` · `crates/kosmos/src/components/tree/item.rs`

Vista geometrica delle voci per `flatten`: prende in prestito le etichette, nessuna copia. Il genitore diventa indice (una sola passata con mappa id → indice).

```rust
pub fn geoms<'a>(items: &'a [TreeItem], out: &mut Vec<TreeItemGeom<'a>>) {
```

### `GridCell`

`kosmos::GridCell` · `crates/kosmos/src/components/cell_grid.rs`

Cella: testo mostrato, testo in modifica (di default lo stesso: una formula si mostra col suo valore e si modifica come formula) ed eventuale errore, il cui suggerimento sta nel tooltip.

```rust
pub struct GridCell {
}  // campi non pub omessi
    pub fn new(shown: impl Into<SharedString>) -> Self {
    // Testo che si trova nel campo quando la cella entra in modifica (es. la formula).
    pub fn edit(mut self, text: impl Into<SharedString>) -> Self {
    // Cella in errore: `shown` è il codice o il testo breve, `hint` il suggerimento nel tooltip.
    pub fn error(mut self, hint: impl Into<SharedString>) -> Self {
```

### `GridColumn`

`kosmos::GridColumn` · `crates/kosmos/src/components/cell_grid.rs`

Colonna di una [`CellGrid`]: titolo, larghezza fissa opzionale (in unità di 4 px; senza, si divide lo spazio) e allineamento a destra per i numeri.

```rust
pub struct GridColumn {
}  // campi non pub omessi
    pub fn new(title: impl Into<SharedString>) -> Self {
    // Larghezza fissa in unità di 4 px.
    pub fn width(mut self, units: f32) -> Self {
    // Testo a destra, in monospazio con cifre tabulari.
    pub fn numeric(mut self) -> Self {
```

### `GridRow`

`kosmos::GridRow` · `crates/kosmos/src/components/cell_grid.rs`

Riga di una [`CellGrid`]: celle modificabili e, sotto, righe derivate in sola lettura (attenuate, senza numero di riga, non selezionabili), ciascuna con un testo per colonna.

```rust
pub struct GridRow {
}  // campi non pub omessi
    pub fn new(cells: impl IntoIterator<Item = impl Into<GridCell>>) -> Self {
    // Riga derivata in sola lettura sotto questa; ripetibile.
    pub fn derived(mut self, texts: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
```

### `Group`

`kosmos::Group` · `crates/kosmos/src/components/group.rs`

Righe (`ListRow`) dentro un unico riquadro `surface` con bordo `line`, con l'etichetta di sezione sopra ([`Group::new`]) o senza ([`Group::plain`]). Le righe date con [`Group::row`] stanno a filo del riquadro, separate da un filetto.

```rust
pub struct Group {
}  // campi non pub omessi
    pub fn new(label: impl Into<SharedString>) -> Self {
    // Il riquadro senza etichetta di sezione.
    pub fn plain() -> Self {
    // Una riga a filo: filetto sopra (non sulla prima) e angoli del riquadro solo alle estremità.
    pub fn row(mut self, row: ListRow) -> Self {
```

### `GroupArrows`

`kosmos::components::interact::GroupArrows` · `crates/kosmos/src/components/interact/group.rs`

Le frecce che muovono il focus nel gruppo.

```rust
pub enum GroupArrows {
    /// ← e → (schede, segmenti, dock).
    #[default]
    Horizontal,
    /// ↑ e ↓ (rail, liste, menu).
    Vertical,
    /// Tutte e quattro: un gruppo che va a capo (chip).
    Both,
    /// Nessuna: il gruppo dà solo la fermata unica di Tab, le frecce le gestisce il proprietario (`MasterDetail`).
    None,
}
```

### `has_keyboard_target`

`kosmos::has_keyboard_target` · `crates/kosmos/src/components/keyboard_dock/target.rs`

`true` se la finestra ha un bersaglio ancora vivo.

```rust
pub fn has_keyboard_target(window: &Window, cx: &mut App) -> bool {
```

### `HOLE`

`kosmos::HOLE` · `crates/kosmos/src/components/symbol_keyboard/model.rs`

Segnaposto vuoto di un template: `"(▢)/(▢)"` è una frazione con due buchi. Non finisce nel testo inserito.

```rust
pub const HOLE: char = '▢';
```

### `hover_level`

`kosmos::hover_level` · `crates/kosmos/src/components/motion.rs`

Livello di hover (0-1) dell'elemento `id`: va in `motion.fast`. Restituisce il livello da usare nel colore e la funzione da agganciare a `on_hover`. A riposo non chiede fotogrammi; con il movimento ridotto del sistema il livello salta al valore finale.

```rust
pub fn hover_level(id: &ElementId, window: &mut Window, cx: &mut App) -> (f32, impl Fn(&bool, &mut Window, &mut App) + 'static + use<>) {
```

### `Icon`

`kosmos::Icon` · `crates/kosmos/src/components/icon.rs`

Icona Lucide; senza misura e colore usa `shape.icon` e `fg2`.

```rust
pub struct Icon {
}  // campi non pub omessi
    pub fn size(mut self, size: Pixels) -> Self {
    pub fn color(mut self, color: Hsla) -> Self {
```

### `icon`

`kosmos::icon` · `crates/kosmos/src/components/icon.rs`

```rust
pub fn icon(name: impl Into<IconSource>) -> Icon {
```

### `IconButton`

`kosmos::IconButton` · `crates/kosmos/src/components/icon_button.rs`

Bottone rotondo con la sola icona (a pillola o a raggio di controllo, secondo il tema). L'etichetta è obbligatoria: è il nome accessibile e il suggerimento al passaggio (salvo `.tooltip` diverso).

```rust
pub struct IconButton {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, name: impl Into<IconSource>, label: impl Into<SharedString>) -> Self {
    // Lato proprio al posto di quello del tema (`None` = quello del tema), per l'icona dentro un campo: almeno `min_target`, anello dentro il bottone.
    pub fn side(mut self, side: Option<Pixels>) -> Self {
    // Premuto/attivo (es. pannello aperto): fondo `press` e icona piena.
    pub fn active(mut self, a: bool) -> Self {
    // Suggerimento diverso dall'etichetta (di norma non serve: l'etichetta è già il suggerimento).
    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
    // Scorciatoia mostrata in un `Kbd` nel suggerimento.
    pub fn shortcut(mut self, keys: impl Into<SharedString>) -> Self {
    // Il contrario di [`disabled`](Self::disabled): `.enabled(ok)` è `.disabled(!ok)`.
    pub fn enabled(self, e: bool) -> Self {
    // Spento: attenuato, senza hover né clic.
    pub fn disabled(mut self, d: bool) -> Self {
    // Il bersaglio riempie lo spazio che il genitore gli dà (parti uguali fra fratelli, tutta l'altezza); cerchio e
    pub fn fill(mut self) -> Self {
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
```

### `IconName`

`kosmos::IconName`, ri-esportato da `gpui_kit::assets::IconName`. Varianti in [icone.md](icone.md).

### `IconSource`

`kosmos::IconSource` · `crates/kosmos/src/components/icon.rs`

Da dove viene un'icona: un `IconName` di gpui-kit-assets o un file svg dell'app (percorso nel suo `AssetSource`). Ogni componente con un'icona prende `impl Into<IconSource>`: si passa un `IconName` come prima, oppure `IconSource::lucide("search")` (= `icons/search.svg`) o un `&'static str`/`SharedString` col percorso intero.

```rust
pub enum IconSource {
    Name(IconName),
    Path(SharedString),
}
    // Icona Lucide copiata in `assets/icons/<name>.svg` dell'app.
    pub fn lucide(name: &str) -> Self {
    pub fn path(&self) -> SharedString {
```

### `IconTile`

`kosmos::IconTile` · `crates/kosmos/src/components/icon_tile.rs`

Riquadro arrotondato con un'icona su tinta tenue di un colore di serie o di un tono (materie, fonti, categorie), con bordo di 1 px al 20% del colore.

```rust
pub struct IconTile {
}  // campi non pub omessi
    pub fn new(name: impl Into<IconSource>) -> Self {
    // Riquadro con l'iniziale (maiuscola, la prima lettera del testo) al posto dell'icona, negli stessi colori e taglie;
    pub fn letter(text: impl Into<SharedString>) -> Self {
    // Colore `p.series(i)`: indici diversi danno colori diversi (si riavvolge oltre l'ultima serie).
    pub fn series(mut self, i: usize) -> Self {
    pub fn tone(mut self, t: Tone) -> Self {
    // Taglia del riquadro; default `Md`.
    pub fn size(mut self, s: TileSize) -> Self {
```

### `info_button`

`kosmos::info_button` · `crates/kosmos/src/components/field_info.rs`

Icona ⓘ accanto a un'etichetta: dopo una sosta apre la scheda col titolo, la descrizione e le righe di `info`. Con `open` la scheda è già visibile (catture); `id` deve essere unico nella finestra.

```rust
pub fn info_button(id: impl Into<SharedString>, title: SharedString, info: FieldInfo) -> impl IntoElement {
```

### `info_card`

`kosmos::info_card` · `crates/kosmos/src/components/field_info.rs`

Contenuto della scheda ⓘ (titolo, descrizione, righe): lo stesso della `HoverCard`, usabile in linea per le catture.

```rust
pub fn info_card(title: &SharedString, info: &FieldInfo, cx: &App) -> Div {
```

### `initials`

`kosmos::initials` · `crates/kosmos/src/components/avatar.rs`

Iniziali (max due) di un nome: «Mario Rossi» → «MR».

```rust
pub fn initials(name: &str) -> String {
```

### `Ink`

`kosmos::Ink` · `crates/kosmos/src/components/text.rs`

Tono del testo, mai un colore libero.

```rust
pub enum Ink {
    /// Titoli, corpo, valori.
    Fg,
    /// Descrizioni, etichette.
    Fg2,
    /// Occhielli, unità, timestamp, segnaposto, valore ignoto.
    Fg3,
    /// Nessun colore: il testo prende quello del genitore (taglia e interlinea restano quelle del ruolo).
    Inherit,
}
    // Il colore del tono; `None` per [`Ink::Inherit`].
    pub fn color(self, p: &crate::Palette) -> Option<Hsla> {
```

### `InlineMath`

`kosmos::InlineMath` · `crates/kosmos/src/components/markdown.rs`

Disegno di una formula in linea: riceve il LaTeX senza i `$`, la tipografia ereditata dalla riga e restituisce l'elemento (con la linea di base, `InlineElement::with_baseline`), o `None` per lasciare il testo `$…$` com'è.

```rust
pub type InlineMath = Arc<dyn Fn(&str, &InlineRenderContext, &mut Window, &mut App) -> Option<InlineElement> + Send + Sync>;
```

### `InputState`

`kosmos::InputState`, ri-esportato da `gpui_kit::component::input::InputState`.

### `is_keyboard_target`

`kosmos::is_keyboard_target` · `crates/kosmos/src/components/keyboard_dock/target.rs`

`true` se `state` è il bersaglio attuale della finestra: per accendere solo il tasto tastiera del campo che riceve i tasti.

```rust
pub fn is_keyboard_target(state: &Entity<InputState>, window: &Window, cx: &mut App) -> bool {
```

### `is_keyboard_target_area`

`kosmos::is_keyboard_target_area` · `crates/kosmos/src/components/keyboard_dock/target.rs`

Come [`is_keyboard_target`] per un campo multilinea.

```rust
pub fn is_keyboard_target_area(state: &Entity<TextareaState>, window: &Window, cx: &mut App) -> bool {
```

### `is_keyboard_target_math`

`kosmos::is_keyboard_target_math` · `crates/kosmos/src/components/keyboard_dock/target.rs`

Come [`is_keyboard_target`] per un campo formula.

```rust
pub fn is_keyboard_target_math(state: &Entity<MathFieldState>, window: &Window, cx: &mut App) -> bool {
```

### `Kbd`

`kosmos::Kbd` · `crates/kosmos/src/components/kbd.rs`

Tasto o scorciatoia in mono.

```rust
pub struct Kbd(SharedString, bool);
    pub fn new(text: impl Into<SharedString>) -> Self {
    // Keycap rettangolare (altezza e raggio dalla scala tipografica e dallo spazio del tema): il suggerimento della scorciatoia in un campo di ricerca.
    pub fn keycap(mut self) -> Self {
```

### `Key`

`kosmos::Key` · `crates/kosmos/src/components/symbol_keyboard/model.rs`

```rust
pub struct Key {
    pub label: SharedString,
    pub tooltip: Option<SharedString>,
    pub kind: KeyKind,
    pub action: KeyAction,
    pub enabled: bool,
}  // campi non pub omessi
    // Tasto di solo testo: `src` può avere buchi (`"sqrt(▢)"`, `"(▢)/(▢)"`); la forma strutturata è `Insert::Text`.
    pub fn text(label: impl Into<SharedString>, src: &str) -> Self {
    // Tasto con le due forme esplicite: testo da `src` e sagoma strutturata di `math_edit`.
    pub fn shape(label: impl Into<SharedString>, src: &str, kind: ShapeKind, wrap: Wrap) -> Self {
    pub fn new(label: impl Into<SharedString>, kind: KeyKind, action: KeyAction) -> Self {
    pub fn kind(mut self, kind: KeyKind) -> Self {
    pub fn tooltip(mut self, tip: impl Into<SharedString>) -> Self {
    // Tasto non accettato dal profilo del campo (es. il parser del motore): resta visibile, spento, col motivo nel tooltip.
    pub fn enabled(mut self, enabled: bool) -> Self {
```

### `KeyAction`

`kosmos::KeyAction` · `crates/kosmos/src/components/symbol_keyboard/model.rs`

Cosa succede premendo un tasto. È anche l'evento che la tastiera emette.

```rust
pub enum KeyAction {
    /// `text`/`cursor` per un campo di testo; `structured` per l'editor `math_edit`.
    Insert { text: SharedString, cursor: usize, structured: Insert },
    /// Passa al buco seguente.
    NextField,
    Backspace,
    Left,
    Right,
    Close,
    Submit,
}
```

### `KeyboardDock`

`kosmos::KeyboardDock` · `crates/kosmos/src/components/keyboard_dock/mod.rs`

Tastiera a schede in un contenitore in basso. Dentro `CanvasWorkspace::dock` usa `.bare()`: il dock flottante ha già il suo bordo e la sua ombra.

```rust
pub struct KeyboardDock {
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, tabs: impl IntoIterator<Item = KeyTab>, selected: usize) -> Self {
    // Senza contenitore proprio (bordo superiore, sfondo, margini): per `CanvasWorkspace::dock`.
    pub fn bare(mut self) -> Self {
    // La scheda attiva la tiene l'app, come per `SymbolKeyboard`.
    pub fn on_select(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
    // Chiusura del dock (il tasto «chiudi» della tastiera): l'app mette `open = false`.
    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    // Mostra il tasto primario «Invio» e lo collega a `f` (invio del campo).
    pub fn on_submit(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    // Il tasto che apre e chiude il dock, da mettere accanto al campo. Non ruba il focus al campo.
    pub fn toggle(id: impl Into<ElementId>, open: bool, cx: &App) -> IconButton {
```

### `KeyKind`

`kosmos::KeyKind` · `crates/kosmos/src/components/symbol_keyboard/model.rs`

Aspetto del tasto: il significato (variabile, operatore, struttura) cambia il carattere, non il colore di stato.

```rust
pub enum KeyKind {
    #[default]
    Symbol,
    /// Corsivo (x, y, t).
    Variable,
    Operator,
    /// Template con buchi: i `▢` dell'etichetta si disegnano come caselle tratteggiate.
    Template,
    /// Mono, allineato a sinistra (comandi a firma lunga).
    Code,
}
```

### `KeyTab`

`kosmos::KeyTab` · `crates/kosmos/src/components/symbol_keyboard/model.rs`

Una scheda: etichetta, colonne della griglia e tasti in ordine di lettura.

```rust
pub struct KeyTab {
    pub label: SharedString,
    pub columns: usize,
    pub keys: Vec<Key>,
}  // campi non pub omessi
    pub fn new(label: impl Into<SharedString>, columns: usize, keys: impl IntoIterator<Item = Key>) -> Self {
```

### `LabeledField`

`kosmos::LabeledField` · `crates/kosmos/src/components/labeled_field.rs`

Etichetta + controllo + errori + avvisi + nota (suggerimento o motivo del blocco). Il controllo è un `Field`, una `TextArea` o qualunque elemento; se è disabilitato lo si dice anche qui con `.disabled(motivo)`, che prende il posto del suggerimento (il controllo si attenua da sé: `Field::disabled(true)`).

```rust
pub struct LabeledField {
}  // campi non pub omessi
    pub fn new(label: impl Into<SharedString>, control: impl IntoElement) -> Self {
    // Icona ⓘ accanto all'etichetta: la `HoverCard` con descrizione, unità, dominio ed esempio.
    pub fn info(mut self, info: FieldInfo) -> Self {
    // Chip «facoltativo» accanto all'etichetta (testo: `FieldLabels::optional`).
    pub fn optional(mut self) -> Self {
    pub fn hint(mut self, h: impl Into<SharedString>) -> Self {
    // Un solo errore, o nessuno (comodo con `Option`). Come `.errors`, aggiunge in coda.
    pub fn error(mut self, e: Option<SharedString>) -> Self {
    // Una riga per errore, in `err` con il pallino rosso. Chi li mostra dovrebbe anche passare `invalid` al controllo.
    pub fn errors(mut self, e: Vec<SharedString>) -> Self {
    // Una riga per avviso, in `fg2` con il pallino `warn`, dopo gli errori; non bloccano.
    pub fn warnings(mut self, w: Vec<SharedString>) -> Self {
    // Controllo non modificabile: il motivo prende il posto del suggerimento.
    pub fn disabled(mut self, reason: Option<SharedString>) -> Self {
```

### `LegendChip`

`kosmos::LegendChip` · `crates/kosmos/src/components/legend_chip.rs`

Chip di legenda a pillola (28 px): quadratino di colore, nome e, a destra, un valore in mono grassetto. Per le intestazioni dei grafici; con `.on(false)` si attenua e il quadratino diventa neutro (serie spenta).

```rust
pub struct LegendChip {
}  // campi non pub omessi
    pub fn new(name: impl Into<SharedString>) -> Self {
    // Colore `series(i)` del quadratino.
    pub fn series(mut self, i: usize) -> Self {
    // Colore di un tono (al posto della serie).
    pub fn tone(mut self, t: Tone) -> Self {
    // Valore corrente, in mono grassetto dopo il nome.
    pub fn value(mut self, v: impl Into<SharedString>) -> Self {
    // `false` = voce spenta (opacità ridotta, quadratino `fg3`).
    pub fn on(mut self, on: bool) -> Self {
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
```

### `lerp`

`kosmos::lerp` · `crates/kosmos/src/components/motion_math.rs`

```rust
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
```

### `Levels`

`kosmos::components::interact::Levels` · `crates/kosmos/src/components/interact/mod.rs`

Lo stato da disegnare in questo fotogramma: livelli 0-1 già animati in `motion.fast`.

```rust
pub struct Levels {
    pub hover: f32,
    pub press: f32,
    pub focus: bool,
    pub disabled: bool,
    pub selected: bool,
}  // campi non pub omessi
```

### `Line`

`kosmos::components::tree::Line` · `crates/kosmos/src/components/tree/section.rs`

Una riga dell'elenco disegnato: intestazione di sezione (indice nel vettore delle sezioni) o riga d'albero (indice nelle righe visibili).

```rust
pub enum Line {
    Section(u32),
    Row(u32),
}
```

### `Link`

`kosmos::Link` · `crates/kosmos/src/components/link.rs`

`Link::new("guida", "Apri la guida").href("https://…")` apre l'indirizzo nel browser; `.on_click(..)` al posto dell'indirizzo per una rotta interna. Il testo è nel corpo del contesto (`.small()` per le note).

```rust
pub struct Link {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
    // Indirizzo aperto con `App::open_url` se non c'è `on_click`.
    pub fn href(mut self, url: impl Into<SharedString>) -> Self {
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
    // Ruolo `small` invece del corpo: note, didascalie.
    pub fn small(mut self) -> Self {
    pub fn disabled(mut self, d: bool) -> Self {
```

### `ListRow`

`kosmos::ListRow` · `crates/kosmos/src/components/list_row.rs`

Riga di un elenco: slot iniziale (icona, `IconTile`, `Avatar`), titolo con dettaglio e slot finale (`Pill`, bottone). Cliccabile con hover; `selected` la tinge d'accento. Per elenco + dettaglio con ricerca e frecce c'è `MasterDetail`.

```rust
pub struct ListRow {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
    pub fn detail(mut self, d: impl Into<SharedString>) -> Self {
    pub fn leading(mut self, el: impl IntoElement) -> Self {
    pub fn trailing(mut self, el: impl IntoElement) -> Self {
    // Elemento sotto titolo e dettaglio, a tutta larghezza della colonna di testo (una `ProgressBar` sottile, una riga di `Pill`).
    pub fn below(mut self, el: impl IntoElement) -> Self {
    // Riga sotto `below`: testo a sinistra e stato a destra (in mono), come «pagina 23 di 36 / circa 2 min».
    pub fn meta(mut self, left: impl Into<SharedString>, right: impl Into<SharedString>) -> Self {
    // Tono dello stato a destra di `meta` (errore, avviso); senza, `fg2`.
    pub fn meta_tone(mut self, t: Tone) -> Self {
    // Tessera data nello slot iniziale: giorno grande e mese piccolo (`"12"`, `"nov"`); se c'è anche `leading` vince quello.
    pub fn date_tile(mut self, day: impl Into<SharedString>, month: impl Into<SharedString>) -> Self {
    // Icona nello slot iniziale (`fg2`, `err` con `danger`); se c'è anche `leading` vince quello.
    pub fn icon(mut self, i: impl Into<IconSource>) -> Self {
    // Valore a destra del titolo (`fg2`), prima dello slot finale.
    pub fn value(mut self, v: impl Into<SharedString>) -> Self {
    // Freccia a destra che dice «si apre» (non compare se la riga è negata).
    pub fn chevron(mut self, c: bool) -> Self {
    // Azione distruttiva: icona e titolo `err`, niente freccia.
    pub fn danger(mut self) -> Self {
    // Riga negata ma visibile: spenta, con il motivo al posto del dettaglio, senza hover né clic.
    pub fn disabled(mut self, reason: impl Into<SharedString>) -> Self {
    // Riga di sola lettura: niente hover, puntatore, clic né freccia.
    pub fn read_only(mut self) -> Self {
    // Il dettaglio è l'esito fallito di un'azione: colore `err`.
    pub fn detail_error(mut self) -> Self {
    pub fn selected(mut self, s: bool) -> Self {
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
```

### `Markdown`

`kosmos::Markdown` · `crates/kosmos/src/components/markdown.rs`

`Markdown::new("nota", testo)`; i link si aprono nel browser, `.on_link(..)` per le rotte interne. Il testo si seleziona e si copia come i paragrafi di [`crate::Text`].

```rust
pub struct Markdown {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, source: impl Into<SharedString>) -> Self {
    // Gestore dei clic sui link (riceve l'indirizzo) al posto dell'apertura nel browser.
    pub fn on_link(mut self, f: impl Fn(&SharedString, &ClickEvent, &mut Window, &mut App) + Send + Sync + 'static) -> Self {
    // Formule in linea `$x^2$`: il motore di impaginazione lo porta l'app (`draw`), Markdown le riconosce e le mette
    pub fn inline_math(mut self, draw: impl Fn(&str, &InlineRenderContext, &mut Window, &mut App) -> Option<InlineElement> + Send + Sync + 'static) -> Self {
```

### `markdown_style`

`kosmos::markdown_style` · `crates/kosmos/src/components/markdown.rs`

Lo stile del `TextView` dai token del tema corrente.

```rust
pub fn markdown_style(window: &Window, cx: &App) -> TextViewStyle {
```

### `MarkedText`

`kosmos::MarkedText` · `crates/kosmos/src/components/highlight.rs`

Testo con le parti trovate (intervalli di byte, come negli snippet di FTS) in grassetto e colore d'accento. Eredita colore e corpo del contenitore.

```rust
pub struct MarkedText {
}  // campi non pub omessi
    pub fn new(text: impl Into<SharedString>, marks: &[(u32, u32)]) -> Self {
```

### `MessageAction`

`kosmos::MessageAction` · `crates/kosmos/src/components/message_actions.rs`

Un bottone-icona della barra di un messaggio (copia, pollice, rigenera…): `active` lo mostra premuto, per i toggle.

```rust
pub struct MessageAction {
}  // campi non pub omessi
    // `label`: nome accessibile e suggerimento (come [`IconButton::new`]).
    pub fn new(id: impl Into<ElementId>, icon: impl Into<IconSource>, label: impl Into<SharedString>) -> Self {
    // Suggerimento diverso dall'etichetta.
    pub fn tooltip(mut self, t: impl Into<SharedString>) -> Self {
    // Stato di un toggle (pollice dato, nota salvata): lo possiede la vista.
    pub fn active(mut self, a: bool) -> Self {
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
```

### `MessageActions`

`kosmos::MessageActions` · `crates/kosmos/src/components/message_actions.rs`

Barra azioni sotto un messaggio: filetto in alto, elementi iniziali liberi (di norma `Button`: ogni `lead` si aggiunge e la riga va a capo se non stanno; un `lead` unico che contiene più bottoni non può essere spezzato), i bottoni-icona e, a destra, un elemento finale libero (testo `fg3`, es. «ieri»).

```rust
pub struct MessageActions {
}  // campi non pub omessi
    pub fn new() -> Self {
    pub fn lead(mut self, el: impl IntoElement) -> Self {
    pub fn action(mut self, a: MessageAction) -> Self {
    pub fn trail(mut self, el: impl IntoElement) -> Self {
    // Filetto in alto (default sì).
    pub fn divider(mut self, d: bool) -> Self {
```

### `Modifiers`

`kosmos::components::tree::Modifiers` · `crates/kosmos/src/components/tree/select.rs`

```rust
pub struct Modifiers {
    pub shift: bool,
    pub ctrl: bool,
}  // campi non pub omessi
```

### `MoveDown`

`kosmos::MoveDown` · `crates/kosmos/src/components/reorder.rs`

Sposta la riga a fuoco di un posto in giù.

```rust
actions!(…, [MoveDown])  // azione gpui
```

### `MoveLeft`

`kosmos::MoveLeft` · `crates/kosmos/src/components/board.rs`

Sposta la carta a fuoco nella colonna a sinistra.

```rust
actions!(…, [MoveLeft])  // azione gpui
```

### `MoveRight`

`kosmos::MoveRight` · `crates/kosmos/src/components/board.rs`

Sposta la carta a fuoco nella colonna a destra.

```rust
actions!(…, [MoveRight])  // azione gpui
```

### `MoveUp`

`kosmos::MoveUp` · `crates/kosmos/src/components/reorder.rs`

Sposta la riga a fuoco di un posto in su.

```rust
actions!(…, [MoveUp])  // azione gpui
```

### `NavItem`

`kosmos::NavItem` · `crates/kosmos/src/components/nav.rs`

Voce della rail: attiva = `surface` con icona in accento; badge opzionale a destra. L'etichetta sta su una riga e si tronca con «…» (icona e badge restano dove sono); il tooltip con l'etichetta intera compare solo se troncata. Troncatura stimata, non misurata sul layout: la larghezza utile è quella di `Shape::rail_w` meno i padding della [`Rail`] (anche quello della sua zona che scorre), il rientro della voce, icona, distanza e badge; l'etichetta è misurata col text system (corpo `body`, peso MEDIUM). Fuori da una `Rail` della larghezza del tema la stima può sbagliare di poco: in dubbio (stima entro il margine) il tooltip c'è.

```rust
pub struct NavItem {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, name: impl Into<IconSource>, label: impl Into<SharedString>) -> Self {
    // Modo a sole icone (per la `Rail` compatta): icona centrata, etichetta (con il badge) come tooltip, badge come puntino.
    pub fn compact(mut self, c: bool) -> Self {
    pub fn active(mut self, a: bool) -> Self {
    pub fn badge(mut self, b: impl Into<SharedString>) -> Self {
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
```

### `next_hole`

`kosmos::next_hole` · `crates/kosmos/src/components/symbol_keyboard/model.rs`

Il buco seguente dopo `from`: la prima coppia vuota `()` `[]` `{}` strettamente a destra, altrimenti la fine. Offset in byte; le parentesi sono ASCII, quindi ogni posizione trovata è un confine di carattere.

```rust
pub fn next_hole(text: &str, from: usize) -> usize {
```

### `normalize_tag` (`normalize`)

`kosmos::normalize_tag` · `crates/kosmos/src/components/tag_logic.rs`

Tag in forma canonica, senza il `#` davanti: minuscolo, spazi → `-`, solo lettere, cifre, `-`, `_` e `/` (i livelli di `fisica/cinematica`). Vuoto dopo la pulizia → `None`.

```rust
pub fn normalize(raw: &str) -> Option<String> {
```

### `NumberInput`

`kosmos::NumberInput` · `crates/kosmos/src/components/number_input.rs`

Campo numerico con «−» e «+»: frecce ↑/↓ e bottoni cambiano di `step`, si può anche digitare (virgola o punto). Senza entità: il valore sta nella vista, che lo passa a ogni render e lo riaggiorna in `on_change` (una chiamata per cambio, già dentro `min..=max` e arrotondato). Il testo digitato si riscrive nel formato del campo all'uscita.

```rust
pub struct NumberInput {
}  // campi non pub omessi
    // `value` è un `f64` o un `Option<f64>`: `None` lascia il campo vuoto (nessun valore ancora), con `on_clear` per
    pub fn new(id: impl Into<SharedString>, value: impl Into<Option<f64>>) -> Self {
    pub fn range(mut self, min: f64, max: f64) -> Self {
    pub fn step(mut self, step: f64) -> Self {
    // Cifre decimali mostrate e conservate (default 0).
    pub fn decimals(mut self, d: usize) -> Self {
    // Unità a destra del valore, in `fg3`.
    pub fn unit(mut self, u: impl Into<SharedString>) -> Self {
    pub fn disabled(mut self, d: bool) -> Self {
    // Nome accessibile del campo (ciò che dice l'etichetta accanto).
    pub fn label(mut self, l: impl Into<SharedString>) -> Self {
    pub fn invalid(mut self, i: bool) -> Self {
    pub fn on_change(mut self, f: impl Fn(f64, &mut Window, &mut App) + 'static) -> Self {
    // Chiamata una volta quando il testo diventa vuoto (l'app torna a «nessun valore»).
    pub fn on_clear(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
```

### `ObjectGroup`

`kosmos::ObjectGroup` · `crates/kosmos/src/components/object_list/list.rs`

Gruppo con intestazione (es. «Punti notevoli»), richiudibile; di norma contiene righe `read_only`.

```rust
pub struct ObjectGroup {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
    pub fn icon(mut self, i: IconName) -> Self {
    pub fn collapsed(mut self, c: bool) -> Self {
    pub fn row(mut self, r: ObjectRow) -> Self {
    pub fn rows(mut self, rs: impl IntoIterator<Item = ObjectRow>) -> Self {
    // Clic sull'intestazione: l'app inverte `collapsed`.
    pub fn on_toggle(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
```

### `ObjectList`

`kosmos::ObjectList` · `crates/kosmos/src/components/object_list/list.rs`

Elenco scorrevole di righe e gruppi, con in fondo la riga «aggiungi» se c'è `on_add`.

```rust
pub struct ObjectList {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>) -> Self {
    pub fn row(mut self, r: ObjectRow) -> Self {
    pub fn rows(mut self, rs: impl IntoIterator<Item = ObjectRow>) -> Self {
    pub fn group(mut self, g: ObjectGroup) -> Self {
    // Riga «aggiungi» in fondo; il testo di default è `Labels::object_list.add`.
    pub fn on_add(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
    pub fn add_label(mut self, t: impl Into<SharedString>) -> Self {
```

### `ObjectRow`

`kosmos::ObjectRow` · `crates/kosmos/src/components/object_list/row.rs`

Riga d'oggetto: pastiglia colore-visibilità, slot di testo, valore, errore, slider e menu.

```rust
pub struct ObjectRow {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>) -> Self {
    // Colore della pastiglia: indice nella palette `series` dell'app.
    pub fn series(mut self, i: usize) -> Self {
    // Stato completo in un colpo (di norma calcolato dall'app); i setter sotto ne cambiano un campo.
    pub fn state(mut self, s: RowState) -> Self {
    pub fn hidden(mut self, h: bool) -> Self {
    pub fn selected(mut self, s: bool) -> Self {
    // Il pulsante «⋯» sempre visibile, non solo al passaggio e sulla riga selezionata (default `false`).
    pub fn actions_always(mut self, a: bool) -> Self {
    // Riga costruita da altre righe: barra del colore a sinistra e fondo `raised`.
    pub fn dependent(mut self, d: bool) -> Self {
    // Errore: il messaggio sta in `message`, al posto del menu c'è «annulla» (`on_dismiss`).
    pub fn error(mut self, message: impl Into<SharedString>) -> Self {
    // Non definita (si legge ma non ha valore): contorno tratteggiato; `message` spiega perché.
    pub fn undefined(mut self, message: impl Into<SharedString>) -> Self {
    // Riga compatta di sola lettura (per un `ObjectGroup`): una riga sola, senza menu né slider.
    pub fn read_only(mut self) -> Self {
    // Comando che ha prodotto l'oggetto, in un chip mono sopra lo slot.
    pub fn command(mut self, c: impl Into<SharedString>) -> Self {
    // **Slot** del testo modificabile: qualunque elemento dell'app (oggi un `Field`, domani un campo matematico).
    pub fn content(mut self, el: impl IntoElement) -> Self {
    // Nota sotto lo slot (es. «derivabile su ℝ»).
    pub fn note(mut self, n: impl Into<SharedString>) -> Self {
    // Spunta verde con un'etichetta (es. «esatto»).
    pub fn exact(mut self, label: impl Into<SharedString>) -> Self {
    // Valore in mono (es. «≈ 1,23»).
    pub fn value(mut self, v: impl Into<SharedString>) -> Self {
    // Azione di correzione sotto un errore (es. «Correggi in sin(x²)»).
    pub fn fix(mut self, label: impl Into<SharedString>, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
    // Slider in riga: estremi come testo, slider (di norma un `ControlledSlider`) e un'azione opzionale (anima).
    pub fn slider(mut self, min: impl Into<SharedString>, max: impl Into<SharedString>, slider: impl IntoElement, action: Option<IconButton>) -> Self {
    // Voci del menu «⋯» (colore, tratteggio, togli…): le decide l'app.
    pub fn menu(mut self, entries: Vec<MenuEntry>) -> Self {
    // Azione a destra di una riga di sola lettura (es. un'icona informativa).
    pub fn action(mut self, a: IconButton) -> Self {
    // Clic sulla pastiglia: l'app inverte `hidden` (vedi `RowState::hidden_after_toggle`).
    pub fn on_toggle(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
    pub fn on_select(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
    // «Annulla» di una riga in errore.
    pub fn on_dismiss(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
```

### `OnClick`

`kosmos::OnClick` · `crates/kosmos/src/components/mod.rs`

Gestore di clic comune a bottoni, voci e interruttori.

```rust
pub type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
```

### `OutputList`

`kosmos::OutputList` · `crates/kosmos/src/components/output_list.rs`

Elenco di uscite generate (quiz, riassunti, note…) con un'intestazione `titolo · nota`.

```rust
pub struct OutputList {
}  // campi non pub omessi
    pub fn new(title: impl Into<SharedString>) -> Self {
    // Nota a destra dell'intestazione (es. «da 3 fonti»).
    pub fn note(mut self, n: impl Into<SharedString>) -> Self {
    pub fn row(mut self, r: OutputRow) -> Self {
    pub fn rows(mut self, rs: impl IntoIterator<Item = OutputRow>) -> Self {
```

### `OutputRow`

`kosmos::OutputRow` · `crates/kosmos/src/components/output_list.rs`

Riga di una `OutputList`: icona del tipo, titolo, sottotitolo/data, un `Pill` opzionale (es. «7/10») e un'azione.

```rust
pub struct OutputRow {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, icon: impl Into<IconSource>, title: impl Into<SharedString>) -> Self {
    pub fn subtitle(mut self, s: impl Into<SharedString>) -> Self {
    // Colore `series(i)` della tessera del tipo.
    pub fn series(mut self, i: usize) -> Self {
    pub fn badge(mut self, b: Pill) -> Self {
    // Azione della riga (di norma un `IconButton` «⋯» o «apri»); il suo clic non apre la riga.
    pub fn action(mut self, a: IconButton) -> Self {
    // Clic sulla riga.
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
```

### `OverlayCard`

`kosmos::OverlayCard` · `crates/kosmos/src/components/overlay_card.rs`

Superficie di ciò che galleggia sopra la pagina (HoverCard, Popover, tooltip): livello `float`, bordo, filo di luce in alto dove il tema lo ha, ombra `Elevation::Float`. Il raggio è quello del livello; lo spazio interno è `r_md` (concentrico: contenuto annidato = raggio meno questo margine).

```rust
pub struct OverlayCard {
}  // campi non pub omessi
    pub fn new() -> Self {
    // Versione piccola, per una riga di testo (il tooltip).
    pub fn compact(mut self) -> Self {
```

### `page_slots`

`kosmos::page_slots` · `crates/kosmos/src/components/pagination.rs`

Le pagine (da 0) mostrate: prima, ultima e la corrente con un vicino per lato; i salti diventano `Gap`. Con poche pagine le mostra tutte.

```rust
pub fn page_slots(page: usize, total: usize) -> Vec<PageSlot> {
```

### `PageSlot`

`kosmos::PageSlot` · `crates/kosmos/src/components/pagination.rs`

Cosa si disegna in una posizione della riga di pagine.

```rust
pub enum PageSlot {
    Page(usize),
    Gap,
}
```

### `Pagination`

`kosmos::Pagination` · `crates/kosmos/src/components/pagination.rs`

Navigazione fra pagine di dati: precedente, numeri (con salti «…») e successiva. Frecce ←/→, Home e Fine cambiano pagina da qualunque controllo del gruppo; agli estremi i bottoni sono spenti.

```rust
pub struct Pagination {
}  // campi non pub omessi
    // `page` è l'indice (da 0) della pagina corrente, `total` il numero di pagine.
    pub fn new(id: impl Into<SharedString>, page: usize, total: usize) -> Self {
    // Chiamata con l'indice (da 0) della pagina scelta, mai con la corrente.
    pub fn on_change(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
```

### `Picture`

`kosmos::Picture` · `crates/kosmos/src/components/media.rs`

Immagine da un percorso, un indirizzo o dati in memoria, con il segnaposto mentre arriva (un `Spinner` su fondo neutro) e lo stato d'errore se non si carica (icona ed etichetta di `Labels::media`). `alt` è obbligatorio: è il testo accessibile e il nodo dell'ispettore. Di default riempie la larghezza, alta 3,5 righe di lista, ritagliata (`cover`).

```rust
pub struct Picture {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, source: impl Into<ImageSource>, alt: impl Into<SharedString>) -> Self {
    // Larghezza naturale: un massimo, che si restringe se il contenitore è più stretto (con `aspect_ratio` l'altezza segue).
    pub fn w(mut self, w: Pixels) -> Self {
    pub fn h(mut self, h: Pixels) -> Self {
    // Mostra l'immagine intera (con margini) invece di ritagliarla.
    pub fn contain(mut self) -> Self {
    // Riquadro col rapporto larghezza / altezza dell'immagine: larghezza piena del contenitore (o `.w`), altezza
    pub fn aspect_ratio(mut self, ratio: f32) -> Self {
    // Riempie il contenitore (larghezza e altezza piene, `cover`; `.contain()` resta valido). Il contenitore deve avere un'altezza.
    pub fn fill(mut self) -> Self {
    // Figlio posizionato in assoluto sopra il riquadro dell'immagine (stesso riquadro, coordinate relative, a
    pub fn overlay(mut self, child: impl IntoElement) -> Self {
    // Sostituisce icona ed etichetta dello stato d'errore; il riquadro e il nodo accessibile (`alt`) restano.
    pub fn fallback(mut self, f: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
```

### `Pill`

`kosmos::Pill` · `crates/kosmos/src/components/badge.rs`

Etichetta compatta (badge) con fondo tenue del colore del tono.

```rust
pub struct Pill {
}  // campi non pub omessi
    pub fn new(label: impl Into<SharedString>) -> Self {
    pub fn tone(mut self, t: Tone) -> Self {
    // Colora la pill con la tinta `series(i)` (materie, categorie); prevale sul tono.
    pub fn series(mut self, i: usize) -> Self {
    // Pallino pieno della tinta `series(i)` prima del testo, la pill resta del suo tono (legende a chip «● Analisi 1 68»).
    pub fn dot(mut self, series: usize) -> Self {
    pub fn icon(mut self, name: impl Into<IconSource>) -> Self {
    // Testo in mono (livelli, codici).
    pub fn mono(mut self, m: bool) -> Self {
    // Dà alla pill uno stato proprio; richiesto da `on_click`.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
    // Pill cliccabile (filtri, etichette attivabili); senza `.id(..)` il clic non è collegato.
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
```

### `press_level`

`kosmos::press_level` · `crates/kosmos/src/components/motion.rs`

Livello di pressione (0-1) dell'elemento `id`: sale e scende in `motion.fast`, come `hover_level`. GPUI non ha trasformazioni di scala per i `div` (solo per le icone SVG): la pressione si legge nel colore o nell'opacità, non in una scala 0,98. Restituisce il livello e `set(premuto)` da agganciare a mouse-down, mouse-up e mouse-up-out.

```rust
pub fn press_level(id: &ElementId, window: &mut Window, cx: &mut App) -> (f32, impl Fn(bool, &mut Window, &mut App) + Clone + 'static + use<>) {
```

### `PREVIEW_W`

`kosmos::PREVIEW_W` · `crates/kosmos/src/components/preview_card.rs`

Larghezza della scheda d'anteprima.

```rust
pub const PREVIEW_W: f32 = 348.;
```

### `PreviewCard`

`kosmos::PreviewCard` · `crates/kosmos/src/components/preview_card.rs`

Contenuto della scheda d'anteprima al passaggio (un oggetto del vault, una voce del grafo): intestazione con tessera del tipo, titolo e sottotitolo (percorso, tipo), poi una miniatura data dall'app (grafico, formula, disegnata dal motore), un estratto di testo e le azioni. Va dentro una [`crate::HoverCard`], che la mette sulla `OverlayCard` e gestisce ritardo e chiusura.

```rust
pub struct PreviewCard {
}  // campi non pub omessi
    pub fn new(title: impl Into<SharedString>) -> Self {
    // Tipo e percorso sotto il titolo.
    pub fn subtitle(mut self, s: impl Into<SharedString>) -> Self {
    // Icona del tipo, nella tessera a sinistra del titolo; `series` ne sceglie il colore.
    pub fn icon(mut self, i: impl Into<IconSource>, series: usize) -> Self {
    // Elemento a destra dell'intestazione (un anello di padronanza, un `Pill`).
    pub fn trailing(mut self, el: impl IntoElement) -> Self {
    // Miniatura (84 px d'altezza) disegnata dall'app: grafico, formula, scena.
    pub fn thumb(mut self, el: impl IntoElement) -> Self {
    // Estratto di testo, al più tre righe (taglialo prima con [`excerpt`]).
    pub fn excerpt(mut self, t: impl Into<SharedString>) -> Self {
    // Azione in fondo alla scheda (bottoni piccoli, in fila).
    pub fn action(mut self, b: Button) -> Self {
```

### `ProgressBar`

`kosmos::ProgressBar` · `crates/kosmos/src/components/progress.rs`

Barra di avanzamento; `None` = non misurabile (traccia vuota, non uno zero finto).

```rust
pub struct ProgressBar {
}  // campi non pub omessi
    // `fraction` in 0..1.
    pub fn new(fraction: Option<f32>) -> Self {
    pub fn tone(mut self, t: Tone) -> Self {
    // Colore pieno al posto di quello del tono (una serie della palette, es. la categoria).
    pub fn color(mut self, c: Hsla) -> Self {
    // Con un id la larghezza scorre al nuovo valore in `motion.base`; senza resta statica.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
```

### `ProgressRing`

`kosmos::ProgressRing` · `crates/kosmos/src/components/progress.rs`

Anello con la percentuale al centro, disegnato con `canvas`.

```rust
pub struct ProgressRing {
}  // campi non pub omessi
    // `fraction` 0-1 come `ProgressBar::new` (fuori intervallo e NaN si limitano a 0..1).
    pub fn new(fraction: f32) -> Self {
    // Come `new`, ma `None` è il valore non misurato: traccia attenuata (`fg3`) e «—» al centro, mai uno zero finto.
    pub fn maybe(fraction: Option<f32>) -> Self {
    pub fn size(mut self, s: Pixels) -> Self {
    // Diametro da una taglia di token ([`TileSize`], come `IconTile::size`): raggiungibile dal solo prelude, senza `px`.
    pub fn tile_size(self, s: TileSize) -> Self {
    pub fn tone(mut self, t: Tone) -> Self {
    // Colore pieno al posto di quello del tono (una serie della palette, es. la categoria).
    pub fn color(mut self, c: Hsla) -> Self {
    pub fn label(mut self, l: bool) -> Self {
```

### `QrCode`

`kosmos::QrCode` · `crates/kosmos/src/components/qr_code.rs`

Codice QR già calcolato (`cells[riga][colonna]`, vero = modulo scuro; lo genera l'app con la libreria che preferisce) su fondo chiaro con la zona di rispetto di 4 moduli. Moduli scuri sempre su bianco, anche nel tema scuro: altrimenti il lettore non lo legge. Si disegna un riquadro per tratto di moduli contigui, non uno per modulo.

```rust
pub struct QrCode {
}  // campi non pub omessi
    pub fn new(cells: Vec<Vec<bool>>) -> Self {
    // Lato di un modulo (`s1` di partenza).
    pub fn module(mut self, side: Pixels) -> Self {
    // Per ogni riga i tratti di moduli scuri contigui `(inizio, lunghezza)`.
    pub fn runs(cells: &[Vec<bool>]) -> Vec<Vec<(usize, usize)>> {
```

### `RadioGroup`

`kosmos::RadioGroup` · `crates/kosmos/src/components/radio.rs`

Gruppo di opzioni mutuamente esclusive: un cerchio col punto in `primary` sulla scelta, bordo `line_strong` sulle altre. Lo stato lo possiede la vista (`selected` a ogni render, `on_change` lo aggiorna). Le frecce spostano la scelta all'opzione vicina (in cerchio, saltando le spente) e il fuoco la segue; clic o Invio su un'opzione la sceglie.

```rust
pub struct RadioGroup {
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, options: impl IntoIterator<Item = impl Into<SharedString>>, selected: Option<usize>) -> Self {
    // Opzioni in riga (default: in colonna).
    pub fn horizontal(mut self, h: bool) -> Self {
    pub fn disabled(mut self, d: bool) -> Self {
    // Opzione non scegliibile (la sua etichetta resta annunciata).
    pub fn disabled_at(mut self, i: usize) -> Self {
    // Chiamata con l'indice (da 0) dell'opzione scelta, mai con quella già scelta.
    pub fn on_change(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
```

### `Rail`

`kosmos::Rail` · `crates/kosmos/src/components/nav.rs`

Colonna laterale di larghezza `shape.rail_w` (`shape.rail_w_compact` col modo [`Rail::compact`]) che contiene le `NavItem`.

```rust
pub struct Rail {
}  // campi non pub omessi
    pub fn new() -> Self {
    // Piede fisso in fondo (un solo elemento: più cose, mettile in uno `Stack`; una seconda chiamata sostituisce la prima).
    pub fn footer(mut self, f: impl IntoElement) -> Self {
    // Modo a sole icone: larghezza `Shape::rail_w_compact`; le `NavItem` vanno costruite con `.compact(true)` e i figli
    pub fn compact(mut self, c: bool) -> Self {
```

### `range`

`kosmos::components::tree::range` · `crates/kosmos/src/components/tree/select.rs`

Voci fra due righe visibili, estremi inclusi, in ordine di riga (`from` e `to` in qualunque ordine, fuori intervallo = ritagliati).

```rust
pub fn range(rows: &[Row], from: usize, to: usize) -> Vec<u32> {
```

### `RangeBar`

`kosmos::RangeBar` · `crates/kosmos/src/components/range_bar.rs`

Barra a intervallo con punto: su una scala `min..max` mostra un intervallo (valore ± incertezza, o `low..high`) come fascia e il valore come punto, con etichette opzionali agli estremi. Senza intervallo resta il solo punto; senza valore, la traccia vuota (non misurato).

```rust
pub struct RangeBar {
}  // campi non pub omessi
    pub fn new(min: f32, max: f32) -> Self {
    pub fn value(mut self, v: f32) -> Self {
    // Come `value`, con `None` = non misurato.
    pub fn maybe_value(mut self, v: Option<f32>) -> Self {
    // Fascia da `low` a `high` (tagliata ai bordi della scala).
    pub fn interval(mut self, low: f32, high: f32) -> Self {
    // Fascia `value ± uncertainty`; senza valore non c'è fascia.
    pub fn uncertainty(mut self, u: f32) -> Self {
    pub fn tone(mut self, t: Tone) -> Self {
    // Etichette sotto la traccia, a sinistra e a destra (es. «15 min» e «90 min»).
    pub fn ends(mut self, left: impl Into<SharedString>, right: impl Into<SharedString>) -> Self {
```

### `RatingOption`

`kosmos::RatingOption` · `crates/kosmos/src/components/rating_row.rs`

Una scelta della riga: etichetta in colore del tono e sottotitolo `fg3` sotto.

```rust
pub struct RatingOption {
}  // campi non pub omessi
    pub fn new(label: impl Into<SharedString>, hint: impl Into<SharedString>, tone: Tone) -> Self {
```

### `RatingRow`

`kosmos::RatingRow` · `crates/kosmos/src/components/rating_row.rs`

Riga di pulsanti pari larghezza a due righe (etichetta colorata + sottotitolo), per scegliere un voto o una difficoltà. Con `.enabled(false)` è attenuata e non risponde. `Button` ha solo un'etichetta: per questo non si compone.  ```ignore RatingRow::new("voti", [RatingOption::new("Bene", "1 g", Tone::Ok)]).enabled(girata).on_pick(|i, _, _| ..) ```

```rust
pub struct RatingRow {
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, options: impl IntoIterator<Item = RatingOption>) -> Self {
    pub fn enabled(mut self, e: bool) -> Self {
    pub fn on_pick(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
```

### `RegionHighlight`

`kosmos::RegionHighlight` · `crates/kosmos/src/components/highlight.rs`

Rettangolo evidenziato sopra un'immagine (la regione citata di una fonte): coordinate normalizzate 0..1 con origine in alto a sinistra, da mettere in un contenitore `relative()` che ha la stessa forma dell'immagine.

```rust
pub struct RegionHighlight {
}  // campi non pub omessi
    pub fn new(x0: f32, y0: f32, x1: f32, y1: f32) -> Self {
```

### `ReorderList`

`kosmos::ReorderList` · `crates/kosmos/src/components/reorder.rs`

Lista riordinabile. Le righe hanno l'altezza di `Shape::control_h_lg` (o `row_height`); la maniglia è a sinistra, la riga intera si trascina. `on_reorder(da, a)`: la riga `da` va al posto `a` (gli indici sono quelli prima dello spostamento).  ```ignore ReorderList::new("ordine").rows(voci.iter().map(|v| ReorderRow::new(v.id.clone(), v.nome.clone(), v.nome.clone()))) .on_reorder(cx.listener(|this, &(da, a), _, cx| { let v = this.voci.remove(da); this.voci.insert(a, v); cx.notify(); })) ```

```rust
pub struct ReorderList {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>) -> Self {
    pub fn rows(mut self, rows: impl IntoIterator<Item = ReorderRow>) -> Self {
    // Altezza di ogni riga (tutte uguali), se diversa da `Shape::control_h_lg`.
    pub fn row_height(mut self, h: Pixels) -> Self {
    pub fn on_reorder(mut self, f: impl Fn(&(usize, usize), &mut Window, &mut App) + 'static) -> Self {
```

### `ReorderRow`

`kosmos::ReorderRow` · `crates/kosmos/src/components/reorder.rs`

Riga di una [`ReorderList`]: chiave stabile (segue la riga quando cambia posto), nome accessibile e contenuto.

```rust
pub struct ReorderRow {
}  // campi non pub omessi
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>, content: impl IntoElement) -> Self {
```

### `Row`

`kosmos::components::tree::Row` · `crates/kosmos/src/components/tree/flat.rs`

Riga visibile. Con il filtro attivo `open` è «mostra i figli che corrispondono».

```rust
pub struct Row {
    pub item: u32,
    pub depth: u16,
    pub open: bool,
    pub last: bool,
    pub branch: bool,
}  // campi non pub omessi
```

### `row_id`

`kosmos::row_id` · `crates/kosmos/src/components/row_id.rs`

Id della riga `i` di una lista: `Button::new(row_id("voce", i), ..)` al posto di `(id, i as u64)` o `(id, 0usize)`, dove il tipo dell'indice va scritto a mano (un letterale `0` è `i32` e non compila).

```rust
pub fn row_id(base: impl Into<SharedString>, i: usize) -> ElementId {
```

### `RowEdge`

`kosmos::RowEdge` · `crates/kosmos/src/components/object_list/state.rs`

Barra colorata di 3 px sul bordo sinistro.

```rust
pub enum RowEdge {
    None,
    /// Colore della riga (oggetto che dipende da altri).
    Series,
    Err,
    Warn,
}
```

### `RowMarker`

`kosmos::RowMarker` · `crates/kosmos/src/components/object_list/state.rs`

Forma della pastiglia a sinistra.

```rust
pub enum RowMarker {
    /// Visibile: disco pieno del colore della riga.
    Filled,
    /// Nascosto: solo il bordo.
    Hollow,
    /// Non definita: bordo tratteggiato neutro.
    Dashed,
    /// Errore: triangolo d'avviso al posto del disco.
    Alert,
}
```

### `RowOutline`

`kosmos::RowOutline` · `crates/kosmos/src/components/object_list/state.rs`

Contorno della riga.

```rust
pub enum RowOutline {
    Line,
    Accent,
    Err,
    /// Tratteggiato, tono d'avviso.
    UndefinedDashed,
}
```

### `RowState`

`kosmos::RowState` · `crates/kosmos/src/components/object_list/state.rs`

Tutto ciò che decide l'aspetto di una riga oltre ai suoi testi.

```rust
pub struct RowState {
    pub status: RowStatus,
    pub hidden: bool,
    pub selected: bool,
    pub dependent: bool,
    pub read_only: bool,
    pub actions_always: bool,
}  // campi non pub omessi
    pub fn marker(&self) -> RowMarker {
    // Il clic sulla pastiglia mostra o nasconde: non ha senso su errore o non definita.
    pub fn toggles(&self) -> bool {
    // Nuovo valore di `hidden` dopo un clic sulla pastiglia (invariato se non commuta).
    pub fn hidden_after_toggle(&self) -> bool {
    pub fn edge(&self) -> RowEdge {
    pub fn outline(&self) -> RowOutline {
    // I bottoni di azione compaiono al passaggio, sulla riga selezionata e sempre in errore (dov'è l'«annulla»).
    pub fn actions_visible(&self, hovered: bool) -> bool {
```

### `RowStatus`

`kosmos::RowStatus` · `crates/kosmos/src/components/object_list/state.rs`

Esito della riga: normale, errore (il testo non si legge) o non definita (si legge ma non ha valore).

```rust
pub enum RowStatus {
    #[default]
    Normal,
    Error,
    Undefined,
}
```

### `ScrollArea`

`kosmos::ScrollArea` · `crates/kosmos/src/components/scroll_area.rs`

```rust
pub struct ScrollArea {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>) -> Self {
    // Un handle dell'app (per scorrere da codice, o leggerne l'offset); senza, lo tiene l'area.
    pub fn handle(mut self, h: &ScrollHandle) -> Self {
    // Colore del livello sotto l'area, verso cui sfuma il velo.
    pub fn over(mut self, level: VeilLevel) -> Self {
    // Raggio degli angoli del contenitore (già al netto del bordo): il velo li segue invece di sporgere dalla card.
    pub fn corners(mut self, radius: Pixels) -> Self {
    // Intestazione ferma sopra lo scorrimento (tabelle, sezioni di lista): non scorre con il contenuto.
    pub fn sticky_header(mut self, h: impl IntoElement) -> Self {
```

### `SearchableVec`

`kosmos::SearchableVec`, ri-esportato da `gpui_kit::component::searchable_list::SearchableVec`.

### `SectionHeader`

`kosmos::SectionHeader` · `crates/kosmos/src/components/section_header.rs`

Eyebrow maiuscolo, titolo e un'azione a destra.

```rust
pub struct SectionHeader {
}  // campi non pub omessi
    pub fn new(title: impl Into<SharedString>) -> Self {
    pub fn eyebrow(mut self, e: impl Into<SharedString>) -> Self {
    pub fn action(mut self, a: impl IntoElement) -> Self {
    // Di serie: dalla v1.2.2 ogni azione resta sulla riga del titolo se ci sta com'è (base = il suo contenuto) e solo allora
    pub fn compact_action(self) -> Self {
```

### `SectionLabel`

`kosmos::SectionLabel` · `crates/kosmos/src/components/section_header.rs`

Occhiello maiuscolo (semibold `fg3`) da solo: etichetta di una sezione o di un gruppo di righe.

```rust
pub struct SectionLabel {
}  // campi non pub omessi
    pub fn new(text: impl Into<SharedString>) -> Self {
```

### `Segmented`

`kosmos::Segmented` · `crates/kosmos/src/components/segmented.rs`

Gruppo di scelte: la scelta attiva sta su `surface` con l'ombra delle card.

```rust
pub struct Segmented {
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, options: impl IntoIterator<Item = impl Into<SharedString>>, selected: usize) -> Self {
    // Le opzioni vanno a capo quando non stanno in riga (più di ~5 scelte, o spazio stretto); il gruppo prende la
    pub fn wrap(mut self, wrap: bool) -> Self {
    pub fn on_select(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
```

### `Select`

`kosmos::Select`, ri-esportato da `gpui_kit::component::select::Select`.

### `select`

`kosmos::select` · `crates/kosmos/src/components/select.rs`

Menu a tendina con ricerca (tastiera, popover e colori vengono dal tema mappato in `component_colors`). Negato = `enabled(false)`: il motivo lo dice il campo che lo contiene.

```rust
pub fn select<D>(state: &Entity<SelectState<D>>, placeholder: impl Into<SharedString>, enabled: bool) -> Select<D>
where
    D: SearchableListDelegate + 'static,
    <D::Item as SearchableListItem>::Value: PartialEq + Clone,
{
```

### `select_state`

`kosmos::select_state` · `crates/kosmos/src/components/select.rs`

Stato di un menu a tendina di sole etichette (valore = etichetta), con la voce `selected` già scelta. Lo possiede la vista; la scelta arriva come `SelectEvent::Confirm(Some(etichetta))` da `cx.subscribe_in`.

```rust
pub fn select_state<T: Into<SharedString>>(
    options: impl IntoIterator<Item = T>,
    selected: Option<usize>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<SelectState<SearchableVec<SharedString>>> {
```

### `SelectEvent`

`kosmos::SelectEvent`, ri-esportato da `gpui_kit::component::select::SelectEvent`.

### `Selection`

`kosmos::components::tree::Selection` · `crates/kosmos/src/components/tree/select.rs`

Selezione per indice di voce, con l'àncora dell'intervallo (per voce, non per riga: regge un filtro che cambia).

```rust
pub struct Selection {
    pub items: Vec<u32>,
    pub anchor: Option<u32>,
}  // campi non pub omessi
    pub fn contains(&self, item: u32) -> bool {
    // Clic sulla riga `row`. Maiusc: intervallo dall'àncora (se l'àncora non è visibile, solo la riga); l'àncora resta.
    pub fn click(&mut self, rows: &[Row], row: usize, m: Modifiers) -> bool {
    // Toglie le voci non più visibili (dopo un filtro o un collasso).
    pub fn retain_visible(&mut self, rows: &[Row]) {
```

### `SelectState`

`kosmos::SelectState`, ri-esportato da `gpui_kit::component::select::SelectState`.

### `set_forced`

`kosmos::components::interact::set_forced` · `crates/kosmos/src/components/interact/force.rs`

Stato imposto a tutti i controlli del nucleo (`None` = nessuno).

```rust
pub fn set_forced(state: Option<ForcedState>) {
```

### `set_keyboard_target`

`kosmos::set_keyboard_target` · `crates/kosmos/src/components/keyboard_dock/target.rs`

Fa di un campo a una riga il bersaglio della tastiera della finestra (l'ultimo chiamato vince). `Field`, `ParamInspector` lo fanno da soli quando il campo prende il focus; un campo fatto in casa lo chiama dal suo `render`.

```rust
pub fn set_keyboard_target(state: &Entity<InputState>, window: &Window, cx: &mut App) {
```

### `set_keyboard_target_area`

`kosmos::set_keyboard_target_area` · `crates/kosmos/src/components/keyboard_dock/target.rs`

Come [`set_keyboard_target`] per un campo multilinea (`TextArea`, `Composer`).

```rust
pub fn set_keyboard_target_area(state: &Entity<TextareaState>, window: &Window, cx: &mut App) {
```

### `set_keyboard_target_math`

`kosmos::set_keyboard_target_math` · `crates/kosmos/src/components/keyboard_dock/target.rs`

Come [`set_keyboard_target`] per un campo formula (`MathField`): i tasti strutturati (frazione, radice…) vanno al suo `Doc`.

```rust
pub fn set_keyboard_target_math(state: &Entity<MathFieldState>, window: &Window, cx: &mut App) {
```

### `SettingGroup`

`kosmos::SettingGroup` · `crates/kosmos/src/components/setting_line.rs`

Card con titolo (e sottotitolo) che raccoglie `SettingLine` con il filetto fra una riga e l'altra.

```rust
pub struct SettingGroup {
}  // campi non pub omessi
    pub fn new(title: impl Into<SharedString>) -> Self {
    pub fn subtitle(mut self, s: impl Into<SharedString>) -> Self {
    // Il sottotitolo sta a destra del titolo, sulla stessa riga (se non ci stanno insieme, scende sotto); di serie segue il titolo.
    pub fn subtitle_end(mut self) -> Self {
    // Id dell'elemento (per scorrere fino al gruppo con uno `ScrollHandle`/`SectionNav`).
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
    pub fn line(mut self, l: SettingLine) -> Self {
    pub fn lines(mut self, ls: impl IntoIterator<Item = SettingLine>) -> Self {
```

### `SettingLine`

`kosmos::SettingLine` · `crates/kosmos/src/components/setting_line.rs`

Riga di impostazione senza stato proprio: etichetta e descrizione a sinistra, un controllo qualsiasi a destra. Il separatore sottile in cima lo mette `.divider(true)` (lo fa da solo [`SettingGroup`] per le righe dopo la prima). Per un modulo con stato (valori, eventi) vedi `SettingsForm`; qui il controllo e il suo stato sono dell'app.

```rust
pub struct SettingLine {
}  // campi non pub omessi
    pub fn new(label: impl Into<SharedString>) -> Self {
    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
    // Elemento accanto all'etichetta (es. il pulsante ⓘ di `info_button`).
    pub fn label_extra(mut self, el: impl IntoElement) -> Self {
    // Il controllo a destra: interruttore, `Segmented`, campo, pulsante, un gruppo di chip…
    pub fn control(mut self, el: impl IntoElement) -> Self {
    // Controllo sotto l'etichetta, a tutta larghezza.
    pub fn stacked(mut self, on: bool) -> Self {
    // Impila il controllo quando la finestra è più stretta di `min`.
    pub fn stack_below(mut self, min: Pixels) -> Self {
    // Filetto `line` sopra la riga.
    pub fn divider(mut self, on: bool) -> Self {
```

### `Skeleton`

`kosmos::Skeleton` · `crates/kosmos/src/components/states.rs`

Segnaposto che pulsa (se il tema lo vuole: `Motion::shimmer` non nullo) mentre il contenuto arriva (fermo con il movimento ridotto).

```rust
pub struct Skeleton {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>) -> Self {
    pub fn w(mut self, w: Pixels) -> Self {
    pub fn h(mut self, h: Pixels) -> Self {
```

### `SkeletonRows`

`kosmos::SkeletonRows` · `crates/kosmos/src/components/states.rs`

`n` righe alte `row_h` con riquadro d'entità e due barre, come una riga di tabella: lo scheletro di un elenco che arriva.

```rust
pub struct SkeletonRows {
}  // campi non pub omessi
    pub fn new(n: usize) -> Self {
```

### `Slider`

`kosmos::Slider` · `crates/kosmos/src/components/slider.rs`

Slider sopra `SliderState` di gpui-component: parte piena in accento, traccia `press`, cursore chiaro con anello d'accento (come l'anteprima). Ridisegnato qui perché il componente originale deriva traccia e cursore da un solo colore. Sta nel nucleo d'interazione (P-20): fermata di Tab (frecce, Pagina su/giù, Inizio/Fine di gpui-base), anello di focus, hover e pressione sul cursore, nodo dell'ispettore.

```rust
pub struct Slider {
}  // campi non pub omessi
    pub fn new(state: &Entity<SliderState>) -> Self {
    // Id scelto dall'app, stabile fra un avvio e l'altro (prove, ispettore); senza, deriva dall'entità dello stato.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
    // Nome accessibile (non visibile). Dentro un `LabeledField` non serve.
    pub fn label(mut self, l: impl Into<SharedString>) -> Self {
    pub fn disabled(mut self, d: bool) -> Self {
```

### `SliderEvent`

`kosmos::SliderEvent`, ri-esportato da `gpui_kit::component::slider::SliderEvent`.

### `SliderState`

`kosmos::SliderState`, ri-esportato da `gpui_kit::component::slider::SliderState`.

### `Spinner`

`kosmos::Spinner` · `crates/kosmos/src/components/spinner.rs`

Indicatore di attesa senza fine: un anello che gira di un giro ogni `Motion::spin`. Con il movimento ridotto del sistema resta fermo (fotogramma unico di GPUI). Colore e misura dai token (`fg2` e `Shape::icon`) o scelti con [`Spinner::color`] e [`Spinner::size`]. Dentro un `Button` si usa [`Button::loading`](super::Button::loading).

```rust
pub struct Spinner {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>) -> Self {
    pub fn size(mut self, size: Pixels) -> Self {
    pub fn color(mut self, color: Hsla) -> Self {
```

### `split_tags` (`split_input`)

`kosmos::split_tags` · `crates/kosmos/src/components/tag_logic.rs`

Divide il testo scritto alle virgole: i segmenti già chiusi diventano tag (normalizzati, senza vuoti), l'ultimo resta da scrivere. Vale anche per un incolla «a, b, c».

```rust
pub fn split_input(text: &str) -> (Vec<String>, String) {
```

### `spring`

`kosmos::spring` · `crates/kosmos/src/components/motion_math.rs`

Molla normalizzata: posizione (0 → 1) al tempo normalizzato `t` (0-1). `bounce` 0 = smorzamento critico (mai oltre 1); `bounce` > 0 = sotto-smorzata (ζ = 1 − 2·bounce, minimo 0,2): sorpassa 1 e si posa. A `t ≥ 1` vale esattamente 1.

```rust
pub fn spring(t: f32, bounce: f32) -> f32 {
```

### `stacks_below`

`kosmos::stacks_below` · `crates/kosmos/src/components/setting_line.rs`

`true` se una riga con `available` di larghezza deve impilare il controllo sotto l'etichetta (sotto `min`).

```rust
pub fn stacks_below(available: Pixels, min: Pixels) -> bool {
```

### `Stage`

`kosmos::Stage` · `crates/kosmos/src/components/stages.rs`

Tappa: codice mono («L2»), titolo, riepilogo e componenti; il nodo dice dove si è: pieno = tappa corrente (misurata), spuntato = raggiunta, vuoto = non raggiunta, trattino = non misurata (mai «non raggiunta»).

```rust
pub struct Stage {
}  // campi non pub omessi
    pub fn new(code: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
    // Ciò che la tappa aggiunge.
    pub fn summary(mut self, s: impl Into<SharedString>) -> Self {
    // La macchina è arrivata qui (`Some(true)`), no (`Some(false)`) o il livello non è misurato (`None`, default).
    pub fn reached(mut self, r: Option<bool>) -> Self {
    // Tappa in cui ci si trova: nodo d'accento e marcatore «misurato».
    pub fn current(mut self, on: bool) -> Self {
    // Tappa voluta: marcatore «voluto».
    pub fn desired(mut self, on: bool) -> Self {
    // Tappa scelta dall'utente: fondo tenue e filo d'accento.
    pub fn chosen(mut self, on: bool) -> Self {
    pub fn component(mut self, c: StageComponent) -> Self {
    // Perché la tappa non ha componenti.
    pub fn note(mut self, n: impl Into<SharedString>) -> Self {
```

### `StageComponent`

`kosmos::StageComponent` · `crates/kosmos/src/components/stages.rs`

Componente di tappa; la parola dice lo stato senza il colore.

```rust
pub struct StageComponent {
}  // campi non pub omessi
    // `Tone::Unknown` = non letto (pallino spento).
    pub fn new(label: impl Into<SharedString>, tone: Tone, word: impl Into<SharedString>) -> Self {
```

### `Stages`

`kosmos::Stages` · `crates/kosmos/src/components/stages.rs`

Tappe su guida verticale (i livelli L0-L4 di un host): la guida fra due tappe è accesa solo se entrambe sono raggiunte. Con `on_select` ogni tappa è un controllo (clic, Invio) che chiama con l'indice.

```rust
pub struct Stages {
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, stages: impl IntoIterator<Item = Stage>) -> Self {
    pub fn on_select(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
```

### `Stagger`

`kosmos::Stagger` · `crates/kosmos/src/components/enter.rs`

Ingresso a cascata: dissolvenza e spostamento di `Motion::enter_dy` dall'alto, con ritardo `indice · Motion::stagger` (fermo a `STAGGER_MAX`), solo al primo montaggio. Con il movimento ridotto compare subito; a ingresso finito non chiede più fotogrammi. `id` è il nome del gruppo (unico nella pagina), l'indice distingue gli elementi.  ```ignore Stagger::new("kpi", i).child(MetricTile::new(..)) ```

```rust
pub struct Stagger {
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, index: usize) -> Self {
```

### `stagger_delay`

`kosmos::stagger_delay` · `crates/kosmos/src/components/motion_math.rs`

Ritardo dell'elemento `index` in una cascata: `index · step`, fermo all'indice `STAGGER_MAX`.

```rust
pub fn stagger_delay(index: usize, step: Duration) -> Duration {
```

### `Stat`

`kosmos::Stat` · `crates/kosmos/src/components/stat.rs`

Numero grande con didascalia sotto: una statistica nell'intestazione di una card («12 | giorni di fila»).

```rust
pub struct Stat {
}  // campi non pub omessi
    pub fn new(value: impl Into<SharedString>, caption: impl Into<SharedString>) -> Self {
```

### `StatRow`

`kosmos::StatRow` · `crates/kosmos/src/components/stat.rs`

Riga di [`Stat`] distanziate (22 px), che va a capo solo se non ci stanno: da usare come `.action(..)` di una sezione.

```rust
pub struct StatRow {
}  // campi non pub omessi
    pub fn new() -> Self {
    pub fn stat(mut self, s: Stat) -> Self {
```

### `StatusDot`

`kosmos::StatusDot` · `crates/kosmos/src/components/badge.rs`

Pallino di stato con etichetta.

```rust
pub struct StatusDot {
}  // campi non pub omessi
    pub fn new(label: impl Into<SharedString>, tone: Tone) -> Self {
```

### `Stepper`

`kosmos::Stepper` · `crates/kosmos/src/components/stepper.rs`

Passi di una procedura (wizard) in riga: fatti (spunta), corrente e da fare. I passi fatti si riaprono con clic o Invio; quelli successivi sono spenti. Frecce ←/→ chiedono il passo vicino a quello corrente.

```rust
pub struct Stepper {
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, steps: impl IntoIterator<Item = impl Into<SharedString>>, current: usize) -> Self {
    // Chiamata con l'indice (da 0) del passo richiesto, mai col corrente.
    pub fn on_select(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
```

### `Subhead`

`kosmos::Subhead` · `crates/kosmos/src/components/subhead.rs`

Sottotitolo di sezione dentro una card o un pannello: una scala sotto [`SectionHeader`](crate::SectionHeader), semibold in `fg2`, su una riga che si tronca con «…». Accetta gli stili di layout di `div` (`.flex_1()`, `.mb_2()`).

```rust
pub struct Subhead {
}  // campi non pub omessi
    pub fn new(text: impl Into<SharedString>) -> Self {
```

### `Switch`

`kosmos::Switch` · `crates/kosmos/src/components/switch.rs`

Interruttore (alto `Controls::switch_h`, largo `switch_h + s3_5`, pollice `switch_h − 2·bar`): acceso = `primary`, spento = `press`.

```rust
pub struct Switch {
}  // campi non pub omessi
    // `label` è il nome accessibile dell'interruttore (lo legge l'ispettore e un lettore di schermo), non disegnato:
    pub fn new(id: impl Into<ElementId>, on: bool, label: impl Into<SharedString>) -> Self {
    pub fn enabled(mut self, e: bool) -> Self {
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
```

### `SymbolKeyboard`

`kosmos::SymbolKeyboard` · `crates/kosmos/src/components/symbol_keyboard/view.rs`

Tastiera a schede. Il clic su un tasto emette `KeyAction` (con l'inserimento già calcolato) e non ruba il focus al campo: `prevent_default` nel mouse down.

```rust
pub struct SymbolKeyboard {
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, tabs: impl IntoIterator<Item = KeyTab>, selected: usize) -> Self {
    // Mostra o no il tasto primario «Invio» (un campo che non si invia non lo vuole).
    pub fn submit(mut self, submit: bool) -> Self {
    pub fn on_key(mut self, f: impl Fn(&KeyAction, &mut Window, &mut App) + 'static) -> Self {
    // La scheda attiva la tiene l'app, come per `Segmented`.
    pub fn on_select(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
```

### `tag_menu` (`menu`)

`kosmos::tag_menu` · `crates/kosmos/src/components/tag_logic.rs`

Menu per il testo `typed`: fino a `limit` tag noti non ancora applicati (prima i prefissi, poi i più corti), e in fondo «crea» se il testo non coincide con un tag esistente o già applicato. Testo vuoto → nessun menu.

```rust
pub fn menu(typed: &str, known: &[SharedString], current: &[SharedString], limit: usize) -> Vec<MenuItem> {
```

### `TagEvent`

`kosmos::TagEvent` · `crates/kosmos/src/components/tag_field.rs`

Cosa è cambiato nei tag: l'app salva e ridà i tag con [`TagField::set_tags`].

```rust
pub enum TagEvent {
    Added(SharedString),
    Removed(SharedString),
}
```

### `TagField`

`kosmos::TagField` · `crates/kosmos/src/components/tag_field.rs`

Campo dei tag: chip dei tag applicati (con ×) e un campo di testo. Invio o virgola chiudono il tag (Invio sceglie la voce evidenziata del menu), Backspace a campo vuoto toglie l'ultimo, ↑/↓ scorrono il menu di completamento costruito con i tag noti (`set_known`), Esc svuota. Il testo normalizzato è in `tag_logic::normalize`: minuscolo, senza `#`, livelli con `/`. Entità con stato: `cx.new(|cx| TagField::new(window, cx))`, `cx.subscribe(.., |_, _, e: &TagEvent, _| ..)`.

```rust
pub struct TagField {
}  // campi non pub omessi
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
    // Tag applicati (stato dell'app).
    pub fn set_tags(&mut self, tags: impl IntoIterator<Item = impl Into<SharedString>>, cx: &mut Context<Self>) {
    // Tutti i tag che l'app conosce, per il completamento.
    pub fn set_known(&mut self, known: impl IntoIterator<Item = impl Into<SharedString>>, cx: &mut Context<Self>) {
    pub fn tags(&self) -> &[SharedString] {
```

### `TagMenuItem` (`MenuItem`)

`kosmos::TagMenuItem` · `crates/kosmos/src/components/tag_logic.rs`

Voce del menu di completamento.

```rust
pub enum MenuItem {
    /// Tag già noto all'app.
    Known(SharedString),
    /// Crea il tag scritto, nuovo.
    Create(SharedString),
}
    pub fn tag(&self) -> &SharedString {
```

### `Template`

`kosmos::Template` · `crates/kosmos/src/components/symbol_keyboard/model.rs`

Un template di testo: il testo senza segnaposto e dove va il cursore (il primo buco, o la fine).

```rust
pub struct Template {
    pub text: SharedString,
    pub cursor: usize,
}  // campi non pub omessi
    pub fn parse(src: &str) -> Self {
```

### `Text`

`kosmos::Text` · `crates/kosmos/src/components/text.rs`

Testo con una variante tipografica del tema. Accetta gli stili di layout di `div` (`.mb_2()`, `.flex_1()`). `Text::h2("Titolo")`, `Text::caption("12 min").ink(Ink::Fg3)`, `Text::numeric("87%")`. I paragrafi si selezionano e copiano ([`TextVariant::selectable`]), i titoli vanno a capo bilanciati ([`TextVariant::balanced`]); `.lines(n)` tronca a `n` righe con l'ellissi.

```rust
pub struct Text {
}  // campi non pub omessi
    // Con una variante esplicita. Il solo testo si scrive col costruttore del ruolo: `Text::hero`, `display`, `h1`, `h2`, `h3`,
    pub fn new(variant: TextVariant, text: impl Into<SharedString>) -> Self {
    // Testo che eredita dal genitore taglia, interlinea e colore (una riga di lista, una cella, un'etichetta dentro un
    pub fn inherit(text: impl Into<SharedString>) -> Self {
    // Peso al posto di quello del ruolo (o ereditato).
    pub fn weight(mut self, w: Weight) -> Self {
    // Solo la taglia del gradino della scala (senza interlinea né peso): per un testo che eredita il resto
    pub fn role_size(mut self, r: TypeRole) -> Self {
    // Selezione e copia al posto del default della variante (`false` in un'etichetta che si trascina).
    pub fn selectable(mut self, on: bool) -> Self {
    // A capo bilanciato al posto del default della variante.
    pub fn balance(mut self, on: bool) -> Self {
    // Al più `n` righe, l'ultima con l'ellissi.
    pub fn lines(mut self, n: usize) -> Self {
    // Interlinea come rapporto sulla dimensione (`1.3`) al posto di quella del ruolo: per allinearsi a pixel a un testo già composto con l'interlinea di default.
    pub fn leading(mut self, ratio: f32) -> Self {
    // Id del testo selezionabile. Di default viene dal punto di chiamata e dal testo: serve solo se lo stesso testo
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
    // Tono del testo al posto di quello predefinito della variante.
    pub fn ink(mut self, i: Ink) -> Self {
    // Colore di stato (`ok`, `warn`, `err`…) al posto del tono: per un numero che ha un significato (scarto, scadenza).
    pub fn tone(mut self, t: Tone) -> Self {
```

### `TextArea`

`kosmos::TextArea` · `crates/kosmos/src/components/text_area.rs`

Campo di testo multilinea con altezza, raggio e bordo del tema, sopra il `Textarea` di gpui-component (come `Field` per una riga). Lo stato lo possiede la vista: `cx.new(|cx| TextareaState::new(window, cx).placeholder("..").default_value(".."))`.

```rust
pub struct TextArea {
}  // campi non pub omessi
    pub fn new(state: &Entity<TextareaState>) -> Self {
    // Altezza del campo; default quattro righe di controllo. Oltre, il testo scorre dentro il campo.
    pub fn height(mut self, h: Pixels) -> Self {
    // Prende l'altezza del contenitore (che deve averne una definita, es. `flex_1` con `min_h`) invece di quella fissa.
    pub fn fill(mut self) -> Self {
    // Nome accessibile (non visibile); dentro un `LabeledField` non serve.
    pub fn label(mut self, l: impl Into<SharedString>) -> Self {
    // Testo in mono (formule, codice).
    pub fn mono(mut self, m: bool) -> Self {
    // Cresce con le righe, senza altezza propria: il tetto lo dà lo stato (`TextareaState::auto_grow(min, max)`).
    pub fn grow(mut self) -> Self {
    // Opt-in alla tastiera a schermo (`KeyboardDock`): con il focus il campo diventa il bersaglio dei tasti.
    pub fn math_keyboard(mut self, on: bool) -> Self {
    // Contenuto non valido: bordo `err`.
    pub fn invalid(mut self, invalid: bool) -> Self {
```

### `TextareaState`

`kosmos::TextareaState`, ri-esportato da `gpui_kit::component::input::TextareaState`.

### `TextEdit`

`kosmos::TextEdit` · `crates/kosmos/src/components/symbol_keyboard/model.rs`

Testo e cursore dopo un tasto.

```rust
pub struct TextEdit {
    pub text: String,
    pub cursor: usize,
}  // campi non pub omessi
```

### `TextPurpose`

`kosmos::TextPurpose` · `crates/kosmos/src/components/text_purpose.rs`

A cosa serve un campo di testo: la tastiera a schermo (o un altro metodo di scrittura) sceglie i tasti, e su un segreto non mostra l'anteprima né impara. Su Wayland arriva al compositore con la feature `text-content` (`patches/README.md`).

```rust
pub enum TextPurpose {
    #[default]
    Text,
    /// Numero, anche con segno e decimali.
    Number,
    Email,
    Url,
    /// Password. Un campo mascherato lo è già da sé.
    Password,
    /// Segreto di sole cifre.
    Pin,
}
```

### `TextTone`

`kosmos::TextTone` · `crates/kosmos/src/components/text_tone.rs`

Tono del testo dai token, senza colori nelle schermate: `div().text_dim(cx).child("nota")`. Implementato per ogni elemento con stili (`div`, `Stateful<Div>`, ...).

```rust
pub trait TextTone: Styled + Sized {
```

### `TextVariant`

`kosmos::TextVariant` · `crates/kosmos/src/components/text.rs`

Variante tipografica di [`Text`].

```rust
pub enum TextVariant {
    Hero,
    Display,
    /// Ruolo `heading`.
    H1,
    /// Ruolo `title`.
    H2,
    /// `lead` semibold.
    H3,
    Lead,
    Body,
    BodyStrong,
    /// Ruolo `small`.
    Caption,
    /// Ruolo `caption` (fra `eyebrow` e `small`), `fg2`: metadati fitti.
    Detail,
    /// Ruolo `body_compact` (fra `small` e `body`).
    BodyCompact,
    /// Ruolo `eyebrow`, maiuscolo, `fg3`.
    Overline,
    /// Corpo con cifre tabulari.
    Numeric,
    /// `small` nel font monospazio.
    Code,
    /// Ruolo `micro` (mono 11 px, athena 11), `fg2`.
    Micro,
    /// Ruolo `nano` (mono 10 px, athena 10,5), `fg2`.
    Nano,
}
    // Paragrafi e valori: selezionabili e copiabili di default (Ctrl C dalla radice `gpui_kit::base::Root`).
    pub fn selectable(self) -> bool {
    // Livello del titolo per l'accessibilità (`H1` = 1, `H2` = 2, `H3` = 3); le altre varianti non sono titoli.
    pub fn heading_level(self) -> Option<u8> {
    // Titoli: a capo bilanciato di default (righe quasi pari invece di una parola orfana).
    pub fn balanced(self) -> bool {
    pub fn spec(self) -> VariantSpec {
```

### `ThemeToggle`

`kosmos::ThemeToggle` · `crates/kosmos/src/components/theme_toggle.rs`

Interruttore chiaro/scuro: pulsante icona (sole nel tema chiaro, luna nello scuro) con il suggerimento dell'azione. Lo stato del tema resta dell'app: `on_click` la avvisa e lei chiama `install` col tema opposto. Va bene in `AppShell::action`.

```rust
pub struct ThemeToggle {
}  // campi non pub omessi
    // `dark`: il tema attuale è lo scuro.
    pub fn new(dark: bool) -> Self {
    pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
```

### `TileSize`

`kosmos::TileSize` · `crates/kosmos/src/components/icon_tile.rs`

Taglia di un [`IconTile`]: lato, raggio (dal tema) e icona fissati dal linguaggio visivo.

```rust
pub enum TileSize {
    /// 24 px: inline in breadcrumb, chip di citazione, intestazioni di blocchi secondari, righe compatte.
    Xs,
    /// 32 px: accanto all'etichetta di una `MetricTile`, voci della palette dei comandi.
    Sm,
    /// 40 px (predefinita): righe di `ListRow`, card degli strumenti, intestazione di un banco di lavoro.
    #[default]
    Md,
    /// 52 px: card di categoria, stati vuoto ed errore.
    Lg,
}
    // Lato del riquadro.
    pub fn side(self) -> Pixels {
    // Lato dell'icona.
    pub fn icon(self) -> Pixels {
```

### `Tone`

`kosmos::Tone` · `crates/kosmos/src/components/badge.rs`

Significato di un colore. `Unknown` è il valore non misurato: `fg3`, mai un colore di stato.

```rust
pub enum Tone {
    Neutral,
    Accent,
    Highlight,
    Ok,
    Warn,
    Err,
    Info,
    Unknown,
}
    pub fn color(self, p: &Palette) -> Hsla {
```

### `tool_active_group` (`active_group`)

`kosmos::tool_active_group` · `crates/kosmos/src/components/tool_bar/logic.rs`

Indice del gruppo che contiene lo strumento attivo (`groups` = gli id degli strumenti di ogni gruppo).

```rust
pub fn active_group(groups: &[Vec<&str>], active: Option<&str>) -> Option<usize> {
```

### `tool_representative` (`representative`)

`kosmos::tool_representative` · `crates/kosmos/src/components/tool_bar/logic.rs`

Indice dello strumento che rappresenta un gruppo: quello attivo se è del gruppo, poi l'ultimo scelto dall'app (`remembered`), poi il primo. `None` solo per un gruppo vuoto.

```rust
pub fn representative(ids: &[&str], active: Option<&str>, remembered: Option<&str>) -> Option<usize> {
```

### `ToolBar`

`kosmos::ToolBar` · `crates/kosmos/src/components/tool_bar/mod.rs`

```rust
pub struct ToolBar {
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>) -> Self {
    pub fn group(mut self, group: ToolGroup) -> Self {
    pub fn groups(mut self, groups: impl IntoIterator<Item = ToolGroup>) -> Self {
    // Lo strumento attivo (id di un `ToolButton`): uno solo per barra, lo tiene l'app.
    pub fn active(mut self, id: Option<impl Into<SharedString>>) -> Self {
    // Larghezza che la barra può occupare: oltre, le etichette spariscono e poi i gruppi vanno nel menu «altro».
    pub fn max_width(mut self, w: Pixels) -> Self {
    // Scelta di uno strumento (clic sul pulsante, o voce delle tendine e del menu «altro»).
    pub fn on_select(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
```

### `ToolButton`

`kosmos::ToolButton` · `crates/kosmos/src/components/tool_bar/mod.rs`

Uno strumento: icona, etichetta (nel tooltip e nel menu), scorciatoia e descrizione breve del menu.

```rust
pub struct ToolButton {
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, icon: impl Into<IconSource>, label: impl Into<SharedString>) -> Self {
    // Tasto mostrato nel tooltip e nel menu (testo, es. «Z» o «Ctrl+Z»).
    pub fn shortcut(mut self, keys: impl Into<SharedString>) -> Self {
    // Riga di spiegazione sotto l'etichetta, nel menu della famiglia.
    pub fn hint(mut self, text: impl Into<SharedString>) -> Self {
```

### `ToolFit` (`Fit`)

`kosmos::ToolFit` · `crates/kosmos/src/components/tool_bar/logic.rs`

```rust
pub struct Fit {
    pub labels: LabelMode,
    pub visible: Vec<bool>,
}  // campi non pub omessi
    pub fn has_overflow(&self) -> bool {
```

### `ToolGroup`

`kosmos::ToolGroup` · `crates/kosmos/src/components/tool_bar/mod.rs`

Una famiglia: il pulsante mostra l'etichetta del gruppo e l'icona dello strumento che lo rappresenta; con più di uno strumento ha la freccia che apre gli altri.

```rust
pub struct ToolGroup {
}  // campi non pub omessi
    pub fn new(label: impl Into<SharedString>) -> Self {
    pub fn tool(mut self, tool: ToolButton) -> Self {
    pub fn tools(mut self, tools: impl IntoIterator<Item = ToolButton>) -> Self {
    // Strumento che rappresenta la famiglia quando nessuno dei suoi è attivo (l'ultimo usato, tenuto dall'app).
    pub fn remembered(mut self, id: impl Into<SharedString>) -> Self {
```

### `ToolLabelMode` (`LabelMode`)

`kosmos::ToolLabelMode` · `crates/kosmos/src/components/tool_bar/logic.rs`

Quante etichette si mostrano.

```rust
pub enum LabelMode {
    All,
    /// Solo quella del gruppo attivo: le altre sono a sola icona (con il tooltip).
    ActiveOnly,
}
```

### `ToolMeasure` (`Measure`)

`kosmos::ToolMeasure` · `crates/kosmos/src/components/tool_bar/logic.rs`

Cosa serve a misurare un gruppo.

```rust
pub struct Measure {
    pub label_chars: usize,
    pub split: bool,
}  // campi non pub omessi
```

### `ToolMetrics` (`Metrics`)

`kosmos::ToolMetrics` · `crates/kosmos/src/components/tool_bar/logic.rs`

Misure dei gruppi, ricavate dai token del tema: la barra le stima senza misurare il testo, e restano allineate a ciò che `render` disegna solo se vengono dagli stessi token.

```rust
pub struct Metrics {
    pub gap: f32,
    pub icon_w: f32,
    pub more_w: f32,
    pub char_w: f32,
    pub label_pad: f32,
    pub drop_w: f32,
}  // campi non pub omessi
    // Le misure che `render` usa: pulsanti di `control_h_sm`, pillola di `control_h`, spazi di `Space`.
    pub fn from_tokens(sp: &Space, s: &Shape, controls: &Controls, small: Pixels) -> Self {
```

### `tooltip`

`kosmos::tooltip` · `crates/kosmos/src/components/tooltip.rs`

Costruttore da passare a `.tooltip(...)` di un elemento con id.

```rust
pub fn tooltip(text: impl Into<SharedString>, shortcut: Option<&str>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
```

### `TourCard`

`kosmos::TourCard` · `crates/kosmos/src/components/tour_card.rs`

La scheda di una guida a passi: titolo della guida, «passo n di N» con puntini, titolo e testo del passo, elemento indicato della schermata, Indietro / Chiudi / Avanti (Fine all'ultimo passo, testi di `TourLabels`). Non decide niente: i passi e il loro avanzamento sono della vista. `overlay(true)` la dà larga e con ombra (da mettere sopra un velo); senza, è un blocco dentro un dialog. Indietro compare solo se c'è `on_back`.

```rust
pub struct TourCard {
}  // campi non pub omessi
    // `guide` = nome della guida; `title` e `text` = il passo corrente. Di partenza passo 1 di 1.
    pub fn new(id: impl Into<SharedString>, guide: impl Into<SharedString>, title: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
    // Passo corrente (da 1) e numero dei passi.
    pub fn step(mut self, position: usize, total: usize) -> Self {
    // «Nella schermata»: l'elemento che il passo indica, con la sua icona.
    pub fn highlight(mut self, name: impl Into<IconSource>, label: impl Into<SharedString>) -> Self {
    // Riga di contesto (a chi serve la guida), mostrata solo al primo passo.
    pub fn intro(mut self, text: impl Into<SharedString>) -> Self {
    // Avviso in tono `warn` sotto il testo.
    pub fn notice(mut self, text: impl Into<SharedString>) -> Self {
    // Testi dei pulsanti e dell'intestazione; senza, quelli di `Labels::tour`.
    pub fn labels(mut self, labels: TourLabels) -> Self {
    pub fn overlay(mut self, overlay: bool) -> Self {
    pub fn on_back(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
    pub fn on_next(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
    pub fn on_close(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
```

### `TreeEvent`

`kosmos::TreeEvent` · `crates/kosmos/src/components/tree/item.rs`

Eventi emessi dall'albero: lo stato lo cambia l'app, mai il componente (la rinomina non cambia l'etichetta finché l'app non conferma).

```rust
pub enum TreeEvent {
    Open(SharedString),
    Select(Vec<SharedString>),
    Toggle { id: SharedString, open: bool },
    Rename { id: SharedString, name: SharedString },
    /// `into` e `before` esclusivi: `into` = in coda ai figli, `before` = prima di quella voce;
    /// entrambi `None` = in coda alle radici.
    Move { ids: Vec<SharedString>, into: Option<SharedString>, before: Option<SharedString> },
    Context { id: SharedString, at: Point<Pixels> },
    CreateIn { parent: Option<SharedString> },
}
```

### `TreeItem`

`kosmos::TreeItem` · `crates/kosmos/src/components/tree/item.rs`

Voce dell'albero. `parent: None` = radice; l'ordine del vettore è l'ordine dei fratelli. Un genitore che non esiste nel vettore rende la voce una radice.

```rust
pub struct TreeItem {
    pub id: SharedString,
    pub parent: Option<SharedString>,
    pub label: SharedString,
    pub icon: Option<IconSource>,
    pub tone: Option<Tone>,
    pub badge: Option<SharedString>,
    pub hint: Option<SharedString>,
    pub expandable: bool,
    pub draggable: bool,
    pub droppable: bool,
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
    pub fn parent(mut self, p: impl Into<SharedString>) -> Self {
    pub fn icon(mut self, i: impl Into<IconSource>) -> Self {
    pub fn tone(mut self, t: Tone) -> Self {
    pub fn badge(mut self, b: impl Into<SharedString>) -> Self {
    pub fn hint(mut self, h: impl Into<SharedString>) -> Self {
    pub fn expandable(mut self, e: bool) -> Self {
    pub fn draggable(mut self, d: bool) -> Self {
    pub fn droppable(mut self, d: bool) -> Self {
```

### `TreeItemGeom`

`kosmos::components::tree::TreeItemGeom` · `crates/kosmos/src/components/tree/flat.rs`

Voce vista dalla geometria. `parent` è l'indice nel vettore (non valido o `None` = radice).

```rust
pub struct TreeItemGeom<'a> {
    pub parent: Option<u32>,
    pub label: &'a str,
    pub expandable: bool,
    pub droppable: bool,
}  // campi non pub omessi
```

### `TreeSection`

`kosmos::TreeSection` · `crates/kosmos/src/components/tree/section.rs`

Intestazione di un gruppo di radici. La sezione comincia alla radice `first` e dura fino alla `first` della successiva (ordine del vettore delle voci): con un filtro l'intestazione sta sulla prima radice ancora visibile del gruppo, e senza radici visibili sparisce. Le sezioni si danno nell'ordine delle voci.

```rust
pub struct TreeSection {
    pub id: SharedString,
    pub label: SharedString,
    pub first: SharedString,
    pub tone: Option<Tone>,
    pub count: Option<SharedString>,
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, first: impl Into<SharedString>) -> Self {
    pub fn tone(mut self, t: Tone) -> Self {
    pub fn count(mut self, c: impl Into<SharedString>) -> Self {
```

### `TreeView`

`kosmos::TreeView` · `crates/kosmos/src/components/tree/view.rs`

Albero a righe di altezza fissa, virtualizzato. Si crea con `cx.new(|_| TreeView::new("id").items(..))`, si ascolta con `cx.subscribe` ([`TreeEvent`]) e si aggiorna con `set_items`. Apertura e selezione le tiene lui (per id, sopravvivono a `set_items`) e le notifica; l'etichetta e la posizione delle voci le cambia solo l'app.

```rust
pub struct TreeView {
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>) -> Self {
    pub fn items(mut self, items: Vec<TreeItem>) -> Self {
    // Id delle voci aperte.
    pub fn expanded(mut self, ids: impl IntoIterator<Item = SharedString>) -> Self {
    pub fn selected(mut self, ids: impl IntoIterator<Item = SharedString>) -> Self {
    pub fn filter(mut self, text: impl Into<SharedString>) -> Self {
    pub fn sections(mut self, sections: Vec<TreeSection>) -> Self {
    // Nuove voci: apertura e selezione restano per id (le voci sparite escono dalla selezione).
    pub fn set_items(&mut self, items: Vec<TreeItem>, cx: &mut Context<Self>) {
    pub fn set_filter(&mut self, text: &str, cx: &mut Context<Self>) {
    pub fn set_sections(&mut self, sections: Vec<TreeSection>, cx: &mut Context<Self>) {
    // Id delle voci selezionate, in ordine di selezione.
    pub fn selected_ids(&self) -> Vec<SharedString> {
    // Apre gli antenati di `id`, lo seleziona e lo porta in vista. Notifica `Toggle` per ogni antenato aperto e
    pub fn reveal(&mut self, id: &str, cx: &mut Context<Self>) {
```

### `Tween`

`kosmos::Tween` · `crates/kosmos/src/components/motion.rs`

Valore che raggiunge `target` in `dur`, partendo da dove si trovava al momento del cambio.

```rust
pub struct Tween {
}  // campi non pub omessi
    pub fn at(value: f32) -> Self {
    pub fn value(&self, dur: Duration, easing: Easing) -> f32 {
    pub fn running(&self, dur: Duration) -> bool {
    // Cambia meta ripartendo dal valore attuale; nulla se la meta è la stessa.
    pub fn go(&mut self, target: f32, dur: Duration, easing: Easing) {
```

### `TypeStyled`

`kosmos::TypeStyled` · `crates/kosmos/src/components/text.rs`

Un ruolo della scala applicato a un elemento: dimensione, interlinea relativa e peso dal tema. `div().role(TypeRole::Body, cx)`; il peso e il colore si possono sovrascrivere dopo.

```rust
pub trait TypeStyled: Styled + Sized {
```

### `use_example_visible`

`kosmos::use_example_visible` · `crates/kosmos/src/components/field_info.rs`

«Usa l'esempio» si offre solo se c'è un esempio e il campo non lo contiene già.

```rust
pub fn use_example_visible(value: &str, example: Option<&str>) -> bool {
```

### `VariantSpec`

`kosmos::VariantSpec` · `crates/kosmos/src/components/text.rs`

Come una variante si traduce in ruolo, peso, tono e font.

```rust
pub struct VariantSpec {
    pub role: TypeRole,
    pub weight: Option<FontWeight>,
    pub ink: Ink,
    pub mono: bool,
    pub tabular: bool,
    pub upper: bool,
}  // campi non pub omessi
```

### `veil_edges`

`kosmos::veil_edges` · `crates/kosmos/src/components/scroll_area.rs`

Da quali lati c'è altro contenuto: `(sopra, sotto)`. Sotto mezzo pixel di scarto non conta (arrotondamenti).

```rust
pub fn veil_edges(offset_y: Pixels, max_y: Pixels) -> (bool, bool) {
```

### `VeilLevel`

`kosmos::VeilLevel` · `crates/kosmos/src/components/scroll_area.rs`

Livello dello sfondo su cui poggia l'area: il velo sfuma verso questo colore.

```rust
pub enum VeilLevel {
    /// Il fondo della finestra, su cui poggiano le colonne di una bacheca.
    Desk,
    #[default]
    Bg,
    Surface,
    Raised,
}
```

### `visible_note`

`kosmos::visible_note` · `crates/kosmos/src/components/field_info.rs`

Un campo mostra l'errore, con precedenza, e solo se manca l'errore il suggerimento.

```rust
pub fn visible_note(has_error: bool, hint: Option<&str>) -> Option<&str> {
```

### `Weight`

`kosmos::Weight` · `crates/kosmos/src/components/text.rs`

Peso di `Text::inherit`.

```rust
pub enum Weight {
    Medium,
    Semibold,
}
    pub fn font_weight(self) -> FontWeight {
```
