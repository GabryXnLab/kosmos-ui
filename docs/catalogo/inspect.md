# Kosmos · inspect

Generato da `scripts/catalogo.py`: non modificarlo a mano. 21 simboli; indice in [INDICE.md](INDICE.md).

### `clear`

`kosmos::inspect::clear` · `crates/kosmos/src/inspect.rs`

Svuota il registro: i nodi successivi sono quelli del prossimo fotogramma.

```rust
pub fn clear() {
```

### `dump_on_env`

`kosmos::inspect::dump_on_env` · `crates/kosmos/src/inspect.rs`

Negli esempi: con `KOSMOS_DUMP_TREE=<file.json>` attiva l'ispettore e, a finestra ferma (1 s dopo l'apertura, le animazioni d'ingresso durano meno), scrive l'albero di un fotogramma intero nel file.

```rust
pub fn dump_on_env(window: &mut Window, cx: &mut App) {
```

### `Extent`

`kosmos::inspect::Extent` · `crates/kosmos/src/inspect/scroll.rs`

Da dove si legge quanto è grande il contenuto.

```rust
pub enum Extent {
    Handle(ScrollHandle),
    /// Pagine larghe quanto l'area, affiancate.
    Pages(usize),
    /// Altezza totale nota (liste virtuali a righe fisse).
    Height(Pixels),
    Unknown,
}
```

### `Inspect`

`kosmos::inspect::Inspect` · `crates/kosmos/src/inspect.rs`

Aggiunge a un elemento il suo nodo dell'albero; `f` gira solo se l'ispettore è attivo. Va chiamato dopo i bordi: un figlio assoluto parte dentro il bordo, e il canvas ne esce di quanto è largo per avere il rettangolo esterno.

```rust
pub trait Inspect: ParentElement + Styled + Sized {
```

### `is_active`

`kosmos::inspect::is_active` · `crates/kosmos/src/inspect.rs`

```rust
pub fn is_active() -> bool {
```

### `Node`

`kosmos::inspect::Node` · `crates/kosmos/src/inspect.rs`

Un nodo registrato nell'ultimo fotogramma: bounds in px logici, coordinate della finestra.

```rust
pub struct Node {
    pub probe: Probe,
    pub bounds: Bounds<Pixels>,
    pub visible: bool,
    pub truncated: Option<bool>,
    pub clipped: Option<bool>,
    pub scroll: Option<ScrollInfo>,
}  // campi non pub omessi
```

### `nodes`

`kosmos::inspect::nodes` · `crates/kosmos/src/inspect.rs`

I nodi dell'ultimo fotogramma, con i controlli a valore ([`Role::has_value`]) collegati al `Role::Field` più piccolo che li contiene: senza nome proprio ne prendono l'etichetta, e l'errore del campo li rende `invalid`.

```rust
pub fn nodes() -> Vec<Node> {
```

### `Probe`

`kosmos::inspect::Probe` · `crates/kosmos/src/inspect.rs`

Ciò che un componente dichiara di sé; i bounds li aggiunge il prepaint.

```rust
pub struct Probe {
    pub role: Role,
    pub id: Option<SharedString>,
    pub text: Option<SharedString>,
    pub focusable: bool,
    pub disabled: bool,
    pub selected: bool,
    pub busy: bool,
    pub checked: Option<bool>,
    pub focused: bool,
    pub interactive: bool,
    pub level: Option<u8>,
    pub label: Option<SharedString>,
    pub invalid: bool,
}  // campi non pub omessi
    pub fn new(role: Role) -> Self {
    pub fn id<'a>(mut self, id: impl Into<Option<&'a ElementId>>) -> Self {
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
    pub fn focusable(mut self, f: bool) -> Self {
    pub fn disabled(mut self, d: bool) -> Self {
    pub fn selected(mut self, s: bool) -> Self {
    pub fn busy(mut self, b: bool) -> Self {
    pub fn checked(mut self, c: bool) -> Self {
    pub fn focused(mut self, f: bool) -> Self {
    pub fn interactive(mut self, i: bool) -> Self {
    pub fn level(mut self, l: u8) -> Self {
    // Nome accessibile; vuoto = nessuno.
    pub fn label(mut self, l: impl Into<SharedString>) -> Self {
    pub fn invalid(mut self, i: bool) -> Self {
```

### `Role`

`kosmos::inspect::Role` · `crates/kosmos/src/inspect.rs`

Ruolo di un nodo, sul modello di ARIA.

```rust
pub enum Role {
    Button,
    Checkbox,
    Switch,
    Tab,
    Toggle,
    ListItem,
    Card,
    Pill,
    Slider,
    TextInput,
    Heading,
    Alert,
    Link,
    Radio,
    RadioGroup,
    Combobox,
    SpinButton,
    Image,
    DropZone,
    /// Elenco (le voci sono `ListItem`); testo = etichetta dell'elenco, se c'è.
    List,
    /// Tabella; testo = etichetta (di default il numero di righe da `Labels`).
    Table,
    /// Titolo di colonna di una tabella.
    ColumnHeader,
    /// Etichetta di un campo con il suo controllo dentro (`LabeledField`): il controllo ne riceve `label` e `invalid`.
    Field,
}
    // Il testo del nodo è il valore, non il nome: il nome viene dall'etichetta del campo (`Probe::label`).
    pub fn has_value(self) -> bool {
    pub fn as_str(self) -> &'static str {
```

### `scroll_area`

`kosmos::inspect::scroll_area` · `crates/kosmos/src/inspect/scroll.rs`

Dichiara `el` area di scorrimento. Spento l'ispettore restituisce `el` e basta.

```rust
pub fn scroll_area(el: impl IntoElement, id: impl Into<ElementId>, axis: ScrollAxis, extent: Extent) -> AnyElement {
```

### `ScrollAxis`

`kosmos::inspect::ScrollAxis` · `crates/kosmos/src/inspect/scroll.rs`

```rust
pub enum ScrollAxis {
    X,
    Y,
    Both,
}
    pub fn as_str(self) -> &'static str {
```

### `ScrollInfo`

`kosmos::inspect::ScrollInfo` · `crates/kosmos/src/inspect/scroll.rs`

L'area di scorrimento più vicina che contiene un nodo.

```rust
pub struct ScrollInfo {
    pub id: SharedString,
    pub axis: ScrollAxis,
    pub visible: Size<Pixels>,
    pub total: Option<Size<Pixels>>,
}  // campi non pub omessi
```

### `secret_area`

`kosmos::inspect::secret_area` · `crates/kosmos/src/inspect/secret.rs`

Dichiara `el` area segreta: nessun testo disegnato dentro esce da [`texts`](super::texts) né dal JSON, e i nodi non interattivi (titoli, avvisi) o a valore (campi) perdono `text`; i controlli tengono il loro nome. Serve dove l'app mostra da sé un PIN o una password (eco di un tastierino); `Field` mascherato o rivelabile lo fa da solo. Non copre ciò che gpui disegna più tardi (`deferred`: tendine, popover). Spento l'ispettore restituisce `el` e basta.

```rust
pub fn secret_area(el: impl IntoElement) -> AnyElement {
```

### `set_active`

`kosmos::inspect::set_active` · `crates/kosmos/src/inspect.rs`

```rust
pub fn set_active(on: bool) {
```

### `styled`

`kosmos::inspect::styled` · `crates/kosmos/src/inspect/text.rs`

Come [`text`] per un [`StyledText`] già composto (evidenziazioni): `original` è il suo testo.

```rust
pub fn styled(original: impl Into<SharedString>, inner: StyledText) -> AnyElement {
```

### `text`

`kosmos::inspect::text` · `crates/kosmos/src/inspect/text.rs`

Testo semplice da mettere in un contenitore che può tagliarlo (`truncate`, `line_clamp`, altezza fissa). Spento l'ispettore è la stringa stessa; acceso disegna uguale e registra se è troncato o ritagliato.

```rust
pub fn text(text: impl Into<SharedString>) -> AnyElement {
```

### `TextInfo`

`kosmos::inspect::TextInfo` · `crates/kosmos/src/inspect.rs`

Un testo misurato nell'ultimo fotogramma.

```rust
pub struct TextInfo {
    pub text: SharedString,
    pub bounds: Bounds<Pixels>,
    pub truncated: bool,
    pub clipped: bool,
    pub visible: bool,
    pub style: TextStyleInfo,
    pub scroll: Option<ScrollInfo>,
}  // campi non pub omessi
```

### `texts`

`kosmos::inspect::texts` · `crates/kosmos/src/inspect.rs`

I testi disegnati nell'ultimo fotogramma da [`text`] e [`styled`], tagliati o no, anche fuori da ogni nodo.

```rust
pub fn texts() -> Vec<TextInfo> {
```

### `TextStyleInfo`

`kosmos::inspect::TextStyleInfo` · `crates/kosmos/src/inspect/text.rs`

Lo stile con cui un testo è disposto: quello ereditato dagli antenati, senza le evidenziazioni di uno `StyledText`.

```rust
pub struct TextStyleInfo {
    pub family: SharedString,
    pub size: Pixels,
    pub line_height: Pixels,
    pub weight: f32,
    pub italic: bool,
    pub color: Rgba,
}  // campi non pub omessi
```

### `to_json`

`kosmos::inspect::to_json` · `crates/kosmos/src/inspect.rs`

Il registro in JSON: `{"viewport":{w,h},"min_target":px,"nodes":[{id,role,text,label,level,bounds:{x,y,w,h},visible, interactive,focusable,disabled,selected,busy,checked,focused,invalid,truncated,clipped,scroll:{id,axis,visible:{w,h}, total:{w,h}}}],"texts":[{text,bounds,truncated,clipped,scroll}],"all_texts":[{text,bounds,truncated,clipped,visible, style:{family,size,line_height,weight,italic,color},scroll}]}`; `texts` elenca solo i testi troncati o ritagliati, `all_texts` tutti quelli misurati, `min_target` = `Controls::min_target` del tema.

```rust
pub fn to_json(viewport: gpui_kit::Size<Pixels>, min_target: Pixels) -> String {
```

### `tracked`

`kosmos::inspect::tracked` · `crates/kosmos/src/inspect/scroll.rs`

[`scroll_area`] per un `div` che scorre senza un suo `ScrollHandle`: a ispettore acceso gliene dà uno (tenuto fra i fotogrammi) per leggere l'estensione.

```rust
pub fn tracked<E>(el: E, id: impl Into<ElementId>, axis: ScrollAxis) -> AnyElement
where
    E: StatefulInteractiveElement + IntoElement + 'static,
{
```
