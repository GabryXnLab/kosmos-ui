# Kosmos · inspect

Generato da `scripts/catalogo.py`: non modificarlo a mano. 10 simboli; indice in [INDICE.md](INDICE.md).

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

### `set_active`

`kosmos::inspect::set_active` · `crates/kosmos/src/inspect.rs`

```rust
pub fn set_active(on: bool) {
```

### `to_json`

`kosmos::inspect::to_json` · `crates/kosmos/src/inspect.rs`

Il registro in JSON: `{"viewport":{w,h},"min_target":px,"nodes":[{id,role,text,label,level,bounds:{x,y,w,h},visible, interactive,focusable,disabled,selected,busy,checked,focused,invalid}]}`; `min_target` = `Controls::min_target` del tema.

```rust
pub fn to_json(viewport: gpui_kit::Size<Pixels>, min_target: Pixels) -> String {
```
