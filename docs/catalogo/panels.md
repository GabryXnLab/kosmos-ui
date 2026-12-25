# Kosmos · panels

Generato da `scripts/catalogo.py`: non modificarlo a mano. 33 simboli; indice in [INDICE.md](INDICE.md).

### `Align`

`kosmos::Align`, ri-esportato da `gpui_kit::base::Align`.

### `clamp_pixels`

`kosmos::clamp_pixels` · `crates/kosmos/src/panels/split.rs`

Dimensione in px del pannello a misura fissa: dentro `[min, max]` e senza schiacciare l'altro sotto il suo minimo. Se non c'è spazio per i due minimi vince il minimo dell'altro. `total` zero (o NaN) è il contenitore non ancora misurato; negativo è spazio finito.

```rust
pub fn clamp_pixels(px: f32, total: f32, min: f32, max: f32, min_other: f32) -> f32 {
```

### `clamp_position`

`kosmos::clamp_position` · `crates/kosmos/src/panels/floating.rs`

Tiene il pannello dentro la finestra (angolo in alto a sinistra, coordinate di finestra). Se il pannello è più grande della finestra vince il bordo sinistro/alto: la barra del titolo resta raggiungibile.

```rust
pub fn clamp_position(pos: Point<Pixels>, panel_size: Size<Pixels>, window_size: Size<Pixels>) -> Point<Pixels> {
```

### `clamp_split`

`kosmos::clamp_split` · `crates/kosmos/src/panels/split.rs`

Rapporto del primo pannello rispettando i minimi in px di entrambi. Se non c'è spazio per i due minimi si dividono in proporzione, così la maniglia non esce mai dal contenitore.

```rust
pub fn clamp_split(ratio: f32, total: f32, min_a: f32, min_b: f32) -> f32 {
```

### `COMPACT_BELOW`

`kosmos::COMPACT_BELOW` · `crates/kosmos/src/panels/section_nav.rs`

Larghezza della finestra sotto la quale la navigazione diventa chip che vanno a capo.

```rust
pub const COMPACT_BELOW: f32 = 760.;
```

### `context_menu`

`kosmos::context_menu` · `crates/kosmos/src/panels/menu.rs`

Menu contestuale (clic destro) su qualunque elemento con id; si apre al punto del clic, con uscita animata.

```rust
pub fn context_menu<E: InteractiveElement + ParentElement + Styled + IntoElement + 'static>(
    mut element: E,
    build: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
) -> impl IntoElement {
```

### `detach_to_window`

`kosmos::detach_to_window` · `crates/kosmos/src/panels/detached.rs`

Apre `view` in una finestra di sistema propria. `on_close` parte quando l'utente la chiude: lì il chiamante rimette il contenuto dove stava (un'entità non si disegna in due finestre insieme, quindi il posto d'origine resta vuoto finché la finestra esiste). La finestra si apre in modo asincrono: l'esito arriva dal `Task`, che va atteso o staccato con `detach()`: lasciarlo cadere annulla l'apertura.

```rust
pub fn detach_to_window(
    view: AnyView,
    title: impl Into<SharedString>,
    size: Size<Pixels>,
    on_close: impl Fn(&mut App) + 'static,
    cx: &mut App,
) -> Task<gpui_kit::Result<AnyWindowHandle>> {
```

### `DetachedRoot`

`kosmos::DetachedRoot` · `crates/kosmos/src/panels/detached.rs`

Radice della finestra di sistema di un pannello staccato: fondo e font del tema, il contenuto riempie.

```rust
pub struct DetachedRoot {
}  // campi non pub omessi
```

### `FloatingPanel`

`kosmos::FloatingPanel` · `crates/kosmos/src/panels/floating.rs`

Pannello flottante: titolo, trascinabile dalla barra, «stacca» in finestra propria, chiudi. Si disegna sopra a tutto in coordinate di finestra; il chiamante lo tiene in un campo della sua vista e lo rende con `.child(entity.clone())`.

```rust
pub struct FloatingPanel {
}  // campi non pub omessi
    pub fn new(title: impl Into<SharedString>, content: impl Into<AnyView>, pos: Point<Pixels>, size: Size<Pixels>) -> Self {
    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    pub fn is_open(&self) -> bool {
    pub fn set_open(&mut self, open: bool, cx: &mut Context<Self>) {
    pub fn position(&self) -> Point<Pixels> {
```

### `HoverCard`

`kosmos::HoverCard` · `crates/kosmos/src/panels/hover_card.rs`

Scheda che compare dopo una sosta del puntatore sull'innesco (700 ms) e resta finché il puntatore è sull'innesco o sulla scheda (poi 300 ms di tolleranza): per spiegare senza chiedere un clic (icona ⓘ, anteprima di un riferimento). Attese dai token `Motion::hover_open/hover_close`; Esc la chiude; non ruba il focus. Se dal lato scelto non c'è spazio si ribalta. Contenuto ricco, cliccabile e selezionabile. `HoverCard::new(id, trigger, |w, cx| contenuto)` `.placement(Placement::Top) .align(Align::Center)`.

```rust
pub struct HoverCard {
}  // campi non pub omessi
    pub fn new<E: IntoElement>(id: impl Into<ElementId>, trigger: impl IntoElement, content: impl Fn(&mut Window, &mut App) -> E + 'static) -> Self {
    pub fn placement(mut self, placement: Placement) -> Self {
    pub fn align(mut self, align: Align) -> Self {
```

### `menu_button`

`kosmos::menu_button` · `crates/kosmos/src/panels/menu.rs`

Bottone che apre un menu sotto di sé; si chiude con clic fuori, Esc o scegliendo una voce.

```rust
pub fn menu_button(
    id: impl Into<ElementId>,
    label: impl Into<MenuLabel>,
    build: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
) -> impl IntoElement {
```

### `menu_button_open`

`kosmos::menu_button_open` · `crates/kosmos/src/panels/menu.rs`

Come `menu_button`, con lo stato iniziale a scelta (`true`: parte aperto, per catture e collaudi).

```rust
pub fn menu_button_open(
    id: impl Into<ElementId>,
    label: impl Into<MenuLabel>,
    open: bool,
    build: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
) -> impl IntoElement {
```

### `menu_dropdown`

`kosmos::menu_dropdown` · `crates/kosmos/src/panels/menu.rs`

Come `menu_button` ma con un innesco dell'app (`MenuTrigger::bare`) e l'ancoraggio scelto (Riftgate: `TopRight`); `name` è il nome accessibile dell'innesco.

```rust
pub fn menu_dropdown(
    mut trigger: Stateful<Div>,
    name: impl Into<SharedString>,
    anchor: Anchor,
    build: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
) -> impl IntoElement {
```

### `menu_from_entries`

`kosmos::menu_from_entries` · `crates/kosmos/src/panels/menu_entries.rs`

Costruttore per `menu_button`, `menu_dropdown` e `context_menu` da un elenco di voci (già ordinate qui).

```rust
pub fn menu_from_entries(entries: Vec<MenuEntry>) -> impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static {
```

### `menu_item`

`kosmos::menu_item` · `crates/kosmos/src/panels/menu.rs`

Voce di menu con icona e scorciatoia (testo, es. «Ctrl C») opzionali.

```rust
pub fn menu_item(
    label: impl Into<SharedString>,
    icon_name: Option<IconName>,
    shortcut: Option<&'static str>,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> PopupMenuItem {
```

### `menu_item_danger`

`kosmos::menu_item_danger` · `crates/kosmos/src/panels/menu.rs`

Voce distruttiva (elimina, rimuovi): colore d'errore.

```rust
pub fn menu_item_danger(
    label: impl Into<SharedString>,
    icon_name: Option<IconName>,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> PopupMenuItem {
```

### `menu_separator`

`kosmos::menu_separator` · `crates/kosmos/src/panels/menu.rs`

```rust
pub fn menu_separator() -> PopupMenuItem {
```

### `MenuBuilder`

`kosmos::MenuBuilder` · `crates/kosmos/src/panels/menu.rs`

Costruttore delle voci di un menu: `|menu, _, _| menu.item(menu_item(…)).item(menu_separator())`.

```rust
pub type MenuBuilder = dyn Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static;
```

### `MenuEntry`

`kosmos::MenuEntry` · `crates/kosmos/src/panels/menu_entries.rs`

```rust
pub enum MenuEntry {
    Item(MenuItemSpec),
    Separator,
}
```

### `MenuItemSpec`

`kosmos::MenuItemSpec` · `crates/kosmos/src/panels/menu_entries.rs`

Una voce di menu descritta come dato: serve a comporre i menu da elenchi (tasto destro e «…» della stessa riga condividono le voci) e a lasciare a [`ordered_entries`] l'ordine delle voci distruttive.

```rust
pub struct MenuItemSpec {
}  // campi non pub omessi
    pub fn new(label: impl Into<SharedString>) -> Self {
    pub fn icon(mut self, name: impl Into<IconSource>) -> Self {
    pub fn shortcut(mut self, s: impl Into<SharedString>) -> Self {
    // Voce distruttiva: colore d'errore e posto in fondo, dopo un separatore.
    pub fn danger(mut self) -> Self {
    // Negata: resta visibile, spenta, e al posto della scorciatoia dice perché.
    pub fn disabled(mut self, reason: impl Into<SharedString>) -> Self {
    pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    pub fn label(&self) -> &str {
    pub fn is_danger(&self) -> bool {
    // Il motivo per cui la voce è negata (`None` = abilitata).
    pub fn disabled_reason(&self) -> Option<&str> {
    pub fn has_action(&self) -> bool {
```

### `MenuLabel`

`kosmos::MenuLabel` · `crates/kosmos/src/panels/menu.rs`

Contenuto del bottone che apre un menu: solo icona oppure etichetta con freccia.

```rust
pub enum MenuLabel {
    Icon(IconName),
    /// Solo icona, con il nome accessibile (lo legge l'ispettore e un lettore di schermo): da preferire a `Icon`.
    IconNamed(IconName, SharedString),
    Text(SharedString),
}
```

### `MenuTrigger`

`kosmos::MenuTrigger` · `crates/kosmos/src/panels/menu.rs`

Innesco di un menu: un `Control` del nucleo (focus, ruolo, Invio e Spazio), senza stile proprio da parte dell'app.

```rust
pub struct MenuTrigger {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>, label: impl Into<MenuLabel>) -> Self {
    // Un innesco già composto dall'app (un suo pulsante): resta com'è, Kosmos non ne disegna l'aspetto.
    pub fn bare(mut base: Stateful<Div>) -> Self {
    // Nome accessibile di un innesco `bare`.
    pub fn named(mut self, name: impl Into<SharedString>) -> Self {
```

### `ordered_entries`

`kosmos::ordered_entries` · `crates/kosmos/src/panels/menu_entries.rs`

Le voci distruttive vanno per ultime, dopo un separatore: lo garantisce questa funzione, non chi compone il menu. Separatori finali o doppi spariscono; l'ordine relativo delle altre voci si conserva.

```rust
pub fn ordered_entries(entries: Vec<MenuEntry>) -> Vec<MenuEntry> {
```

### `Placement`

`kosmos::Placement`, ri-esportato da `gpui_kit::base::Placement`.

### `Popover`

`kosmos::Popover` · `crates/kosmos/src/panels/popover.rs`

Contenuto ancorato a un elemento, aperto da un clic sull'innesco. Si chiude con clic fuori o Esc; il focus passa al contenuto (Tab resta dentro) e torna dov'era alla chiusura. Se dal lato scelto non c'è spazio si ribalta. `Popover::new(id).trigger(el).content(|w, cx| el).placement(Placement::Bottom)` `.align(Align::End)`; `.content_closable(|close, w, cx| ..)` per un contenuto che si chiude da solo; `.open_initially(true)` parte aperto.

```rust
pub struct Popover {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>) -> Self {
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
    pub fn content<E: IntoElement>(mut self, content: impl Fn(&mut Window, &mut App) -> E + 'static) -> Self {
    pub fn content_closable<E: IntoElement>(mut self, content: impl Fn(&PopoverClose, &mut Window, &mut App) -> E + 'static) -> Self {
    pub fn placement(mut self, placement: Placement) -> Self {
    // Allineamento lungo il bordo dell'innesco (sopra e sotto; ai lati il contenuto è centrato).
    pub fn align(mut self, align: Align) -> Self {
    // Stato iniziale aperto (collaudi e catture).
    pub fn open_initially(mut self, open: bool) -> Self {
    pub fn on_open_change(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
```

### `PopoverClose`

`kosmos::PopoverClose` · `crates/kosmos/src/panels/popover.rs`

Chiude il popover da dentro il suo contenuto (bottone «Applica»).

```rust
pub struct PopoverClose(Entity<PopoverState>);
    pub fn close(&self, window: &mut Window, cx: &mut App) {
```

### `PopupMenu`

`kosmos::PopupMenu`, ri-esportato da `gpui_kit::component::menu::PopupMenu`.

### `PopupMenuItem`

`kosmos::PopupMenuItem`, ri-esportato da `gpui_kit::component::menu::PopupMenuItem`.

### `SectionItem`

`kosmos::SectionItem` · `crates/kosmos/src/panels/section_nav.rs`

Una voce di [`SectionNav`]: `id` è ciò che l'app riceve alla selezione (di solito l'id della sezione a cui scorrere).

```rust
pub struct SectionItem {
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
    pub fn icon(mut self, i: impl Into<IconSource>) -> Self {
    // Contatore a destra (es. «3»).
    pub fn count(mut self, c: impl Into<SharedString>) -> Self {
```

### `SectionNav`

`kosmos::SectionNav` · `crates/kosmos/src/panels/section_nav.rs`

Navigazione di sezioni ad ancora: elenco verticale in una card (icona opzionale, etichetta, contatore) con la voce attiva evidenziata; sotto `compact_below` (default [`COMPACT_BELOW`]) chip che vanno a capo.

```rust
pub struct SectionNav {
}  // campi non pub omessi
    // La prima voce è l'attiva.
    pub fn new(id: impl Into<SharedString>, items: impl IntoIterator<Item = SectionItem>) -> Self {
    pub fn compact_below(mut self, w: Pixels) -> Self {
    // Imposta la voce attiva dall'esterno (non emette l'evento). `false`, senza cambiare nulla, se l'id non esiste.
    pub fn set_active(&mut self, id: &str, cx: &mut Context<Self>) -> bool {
    pub fn active_id(&self) -> Option<&SharedString> {
    // Aggiorna il contatore di una voce (`None` lo toglie).
    pub fn set_count(&mut self, id: &str, count: Option<SharedString>, cx: &mut Context<Self>) {
```

### `SectionSelected`

`kosmos::SectionSelected` · `crates/kosmos/src/panels/section_nav.rs`

Evento: l'utente ha scelto la voce `id`. La navigazione non scorre da sola: lo fa l'app, che poi può richiamare [`SectionNav::set_active`] man mano che lo scorrimento attraversa le sezioni.

```rust
pub struct SectionSelected {
    pub id: SharedString,
}  // campi non pub omessi
```

### `Split`

`kosmos::Split` · `crates/kosmos/src/panels/split.rs`

Due pannelli separati da una maniglia sottile; per più di due si annidano gli `Split`. Lo stato (rapporto) vive nella finestra sotto `id`: l'id deve essere stabile.

```rust
pub struct Split {
}  // campi non pub omessi
    // Pannelli affiancati (maniglia verticale).
    pub fn horizontal(id: impl Into<ElementId>) -> Self {
    // Pannelli sovrapposti (maniglia orizzontale).
    pub fn vertical(id: impl Into<ElementId>) -> Self {
    // Rapporto iniziale del primo pannello (0..1).
    pub fn ratio(mut self, r: f32) -> Self {
    // Dimensioni minime in px del primo e del secondo pannello.
    pub fn min(mut self, a: f32, b: f32) -> Self {
    // Modalità a pixel: il primo pannello ha larghezza (altezza) fissa `px` e il secondo prende il resto.
    pub fn first_px(mut self, px: f32) -> Self {
    // Come `first_px`, ma a misura fissa è il secondo pannello (pannello laterale a destra o in basso).
    pub fn second_px(mut self, px: f32) -> Self {
    // Massimo in px del pannello a misura fissa (modalità a pixel).
    pub fn max(mut self, px: f32) -> Self {
    // Chiamato al rilascio della maniglia con la nuova misura in px del pannello fisso: qui si salva.
    pub fn on_resize_end(mut self, f: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
    // Come `on_resize_end` ma per la modalità a rapporto: al rilascio della maniglia riceve il nuovo rapporto (0..1).
    pub fn on_ratio_end(mut self, f: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
    pub fn first(mut self, el: impl IntoElement) -> Self {
    pub fn second(mut self, el: impl IntoElement) -> Self {
```

### `Tabs`

`kosmos::Tabs` · `crates/kosmos/src/panels/tabs.rs`

Schede con sottolineatura d'accento sulla attiva; `.closable(..)` le rende schede-documento con la «x».

```rust
pub struct Tabs {
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, labels: impl IntoIterator<Item = impl Into<SharedString>>, selected: usize) -> Self {
    pub fn on_select(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
    pub fn closable(mut self, on_close: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
```
