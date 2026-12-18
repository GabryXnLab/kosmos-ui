# Kosmos · data

Generato da `scripts/catalogo.py`: non modificarlo a mano. 19 simboli; indice in [INDICE.md](INDICE.md).

### `Cell`

`kosmos::Cell` · `crates/kosmos/src/data/mod.rs`

Contenuto di una cella. `Number { value: None }` è il valore ignoto: «—» in `fg3`, mai zero.

```rust
pub enum Cell {
    Text(SharedString),
    Number { value: Option<f64>, unit: Option<SharedString> },
    Status(Tone, SharedString),
    Empty,
}
    pub fn text(s: impl Into<SharedString>) -> Self {
    pub fn number(value: f64) -> Self {
    pub fn unknown() -> Self {
```

### `Column`

`kosmos::Column` · `crates/kosmos/src/data/mod.rs`

Colonna di una [`DataTable`]: titolo, tipo, larghezza iniziale e allineamento.

```rust
pub struct Column {
    pub title: SharedString,
    pub kind: ColumnKind,
    pub width: Pixels,
    pub align: TextAlign,
    pub grow: bool,
    pub sortable: bool,
    pub min: Option<Pixels>,
    pub priority: u8,
}  // campi non pub omessi
    pub fn text(title: impl Into<SharedString>) -> Self {
    pub fn number(title: impl Into<SharedString>, decimals: usize) -> Self {
    pub fn status(title: impl Into<SharedString>) -> Self {
    // Larghezza in pixel o con la scala dei token: `.width(Extent::Units(30))` o `.width(Spacing::S12)`. La scala è
    pub fn width(mut self, width: impl Into<ColumnSize>) -> Self {
    pub fn grow(mut self) -> Self {
    pub fn sortable(mut self, sortable: bool) -> Self {
    // Larghezza minima: la colonna `grow` non si restringe oltre, prima si nascondono colonne per priorità.
    pub fn min(mut self, min: impl Into<ColumnSize>) -> Self {
    // Priorità di permanenza: le più basse si nascondono per prime quando l'elenco si stringe.
    pub fn priority(mut self, priority: u8) -> Self {
```

### `ColumnKind`

`kosmos::ColumnKind` · `crates/kosmos/src/data/mod.rs`

```rust
pub enum ColumnKind {
    Text,
    Number { decimals: usize },
    Status,
}
```

### `ColumnSize`

`kosmos::ColumnSize` · `crates/kosmos/src/data/mod.rs`

Misura di una colonna: pixel, oppure la scala dei token ([`Extent`], o un [`Spacing`] direttamente).

```rust
pub enum ColumnSize {
    Px(Pixels),
    Scale(Extent),
}
```

### `DataTable`

`kosmos::DataTable` · `crates/kosmos/src/data/table.rs`

Tabella virtualizzata: ordinamento al clic sull'intestazione, colonne ridimensionabili, selezione di riga, numeri a destra in font mono, righe alte `shape.row_h`. La permutazione si calcola una volta per clic.

```rust
pub struct DataTable {
}  // campi non pub omessi
    pub fn new(columns: Vec<Column>, source: impl TableSource, window: &mut Window, cx: &mut Context<Self>) -> Self {
    // Seleziona la riga `row` (indice della sorgente, come in [`DataTableEvent::Selected`], che viene emesso).
    pub fn select(&mut self, row: usize, cx: &mut Context<Self>) {
    // Sostituisce i dati (es. dopo un filtro) mantenendo l'ordinamento attivo.
    pub fn set_source(&mut self, source: impl TableSource, cx: &mut Context<Self>) {
    // Come [`set_source`](Self::set_source) ma tiene la selezione della tabella a righe per le chiavi
    pub fn set_source_keep_selection(&mut self, source: impl TableSource, cx: &mut Context<Self>) {
```

### `DataTableEvent`

`kosmos::DataTableEvent` · `crates/kosmos/src/data/table.rs`

Evento di [`DataTable`]: `Selected` porta la riga **originale** (indice della sorgente), non la posizione ordinata.

```rust
pub enum DataTableEvent {
    Selected(usize),
}
```

### `format_number`

`kosmos::format_number` · `crates/kosmos/src/data/format.rs`

[`format_number_in`] col punto decimale.

```rust
pub fn format_number(value: f64, decimals: usize, unit: Option<&str>) -> String {
```

### `format_number_in`

`kosmos::format_number_in` · `crates/kosmos/src/data/format.rs`

Formatta un numero per una cella. Separatore decimale `decimal` (`Labels.decimal`); notazione scientifica oltre 1e9 o sotto 1e-4 (valore diverso da zero); NaN e infiniti sono ignoti («—»); un risultato arrotondato a zero non porta segno.

```rust
pub fn format_number_in(value: f64, decimals: usize, unit: Option<&str>, decimal: char) -> String {
```

### `RowActions`

`kosmos::RowActions` · `crates/kosmos/src/data/rows.rs`

Azioni visibili solo sulla riga sotto il mouse.

```rust
pub type RowActions = Rc<dyn Fn(usize) -> Vec<AnyElement>>;
```

### `RowBackground`

`kosmos::RowBackground` · `crates/kosmos/src/data/rows.rs`

Lo spazio sotto le righe: un suo menu del tasto destro e, se serve, ciò che lo rende un bersaglio (per esempio di un trascinamento).

```rust
pub struct RowBackground {
}  // campi non pub omessi
    pub fn new(id: &'static str, menu: impl Fn() -> Vec<MenuEntry> + 'static) -> Self {
    pub fn decorate(mut self, f: impl Fn(Stateful<Div>) -> Stateful<Div> + 'static) -> Self {
```

### `RowOptions`

`kosmos::RowOptions` · `crates/kosmos/src/data/rows.rs`

Opzioni della tabella a righe interattive. Tutte facoltative; la selezione è multipla (Ctrl/Shift) salvo [`RowOptions::single_select`].

```rust
pub struct RowOptions {
}  // campi non pub omessi
    pub fn new() -> Self {
    // Doppio clic: l'azione primaria della riga (riceve la chiave).
    pub fn on_primary(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
    // Menu del tasto destro. Le voci si calcolano all'apertura, con la selezione di quel momento.
    pub fn menu(mut self, f: impl Fn(usize, &Selection) -> Vec<MenuEntry> + 'static) -> Self {
    // Elementi (di solito `IconButton`) mostrati a destra solo con il mouse sulla riga.
    pub fn actions(mut self, f: impl Fn(usize) -> Vec<AnyElement> + 'static) -> Self {
    // L'app aggiunge ciò che la tabella non sa (trascinamento, bersagli) a ogni riga.
    pub fn decorate(mut self, f: impl Fn(usize, Stateful<Div>) -> Stateful<Div> + 'static) -> Self {
    pub fn background(mut self, b: RowBackground) -> Self {
    // Una sola riga selezionata: Ctrl e Shift valgono come un clic semplice.
    pub fn single_select(mut self) -> Self {
    pub fn is_single(&self) -> bool {
```

### `Selection`

`kosmos::Selection` · `crates/kosmos/src/data/selection.rs`

Selezione per **chiave di riga** (non per posizione): ordinare o filtrare non la sposta. `order` nelle chiamate è l'elenco delle chiavi nell'ordine mostrato.

```rust
pub struct Selection {
}  // campi non pub omessi
    pub fn only(key: usize) -> Self {
    // Una selezione già fatta (ricostruita dopo una rilettura dell'elenco): `primary` è la riga attiva.
    pub fn of(keys: impl IntoIterator<Item = usize>, primary: Option<usize>) -> Self {
    // La stessa selezione ridotta alle chiavi di `alive`; ancora e riga attiva cadono se la loro chiave non c'è più.
    pub fn retain_keys(&self, alive: &BTreeSet<usize>) -> Self {
    pub fn contains(&self, key: usize) -> bool {
    pub fn len(&self) -> usize {
    pub fn is_empty(&self) -> bool {
    pub fn keys(&self) -> impl Iterator<Item = usize> + '_ {
    // La riga «attiva»: quella che mostra l'ispettore.
    pub fn primary(&self) -> Option<usize> {
    // Clic: semplice = solo questa riga; Ctrl = aggiunge o toglie; Shift = intervallo dall'ancora (con Ctrl si somma
    pub fn click(&mut self, key: usize, order: &[usize], ctrl: bool, shift: bool) {
```

### `SelectionChanged`

`kosmos::SelectionChanged` · `crates/kosmos/src/data/table.rs`

Cambia la selezione della tabella a righe ([`DataTable::rows`]); la selezione è in [`DataTable::selection`].

```rust
pub struct SelectionChanged;
```

### `sort_order`

`kosmos::sort_order` · `crates/kosmos/src/data/sort.rs`

Permutazione delle righe per la colonna `col`: `result[posizione] = riga originale`. Gli ignoti (numeri `None`/NaN, celle vuote) stanno sempre in fondo, in entrambi i versi; l'ordinamento è stabile e i testi si confrontano senza distinguere le maiuscole.

```rust
pub fn sort_order(source: &dyn TableSource, col: usize, ascending: bool) -> Vec<usize> {
```

### `StringRows`

`kosmos::StringRows` · `crates/kosmos/src/data/strings.rs`

Righe di testo: la riga più corta del numero di colonne dà celle vuote.

```rust
pub struct StringRows {
}  // campi non pub omessi
    pub fn new<T: Into<SharedString>>(rows: Vec<Vec<T>>) -> Self {
```

### `TableSource`

`kosmos::TableSource` · `crates/kosmos/src/data/mod.rs`

I dati di una tabella. Le righe sono indicizzate nell'ordine dell'app, non in quello visualizzato.

```rust
pub trait TableSource: 'static {
```

### `Variable`

`kosmos::Variable` · `crates/kosmos/src/data/variables.rs`

Una variabile dell'area di lavoro (stile MATLAB «Workspace»).

```rust
pub struct Variable {
    pub name: SharedString,
    pub value: Cell,
    pub kind: SharedString,
    pub shape: SharedString,
}  // campi non pub omessi
```

### `VariableSelected`

`kosmos::VariableSelected` · `crates/kosmos/src/data/variables.rs`

Variabile scelta: indice nell'elenco passato a [`VariablesPanel::new`] / [`VariablesPanel::set_variables`].

```rust
pub struct VariableSelected(pub usize);
```

### `VariablesPanel`

`kosmos::VariablesPanel` · `crates/kosmos/src/data/variables.rs`

Elenco nome / valore / tipo / dimensioni con filtro testuale: una [`DataTable`] già configurata.

```rust
pub struct VariablesPanel {
}  // campi non pub omessi
    pub fn new(variables: Vec<Variable>, window: &mut Window, cx: &mut Context<Self>) -> Self {
    pub fn set_variables(&mut self, variables: Vec<Variable>, cx: &mut Context<Self>) {
```
