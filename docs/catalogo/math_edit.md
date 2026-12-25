# Kosmos · math_edit

Generato da `scripts/catalogo.py`: non modificarlo a mano. 24 simboli; indice in [INDICE.md](INDICE.md).

### `AutoCommand`

`kosmos::math_edit::AutoCommand` · `crates/kosmos/src/math_edit/edit.rs`

Parola che, appena digitata per intero, diventa un inserimento (`sqrt` → radice, `pi` → π, `sum` → Σ).

```rust
pub struct AutoCommand {
    pub word: &'static str,
    pub insert: Insert,
}  // campi non pub omessi
```

### `Cursor`

`kosmos::math_edit::Cursor` · `crates/kosmos/src/math_edit/cursor.rs`

Posizione: percorso di (indice del nodo, indice della casella) dalla radice, poi indice nella riga di arrivo.

```rust
pub struct Cursor {
    pub path: Vec<(usize, usize)>,
    pub index: usize,
}  // campi non pub omessi
```

### `Doc`

`kosmos::math_edit::Doc` · `crates/kosmos/src/math_edit/edit.rs`

```rust
pub struct Doc {
}  // campi non pub omessi
    // La riga viene rimessa in forma: caselle nel numero giusto, niente caratteri di controllo, annidamento limitato.
    pub fn from_row(mut row: Row) -> Self {
    pub fn row(&self) -> &Row {
    pub fn cursor(&self) -> &Cursor {
    // Per le prove e per chi riapre un documento con il cursore altrove.
    pub fn set_cursor(&mut self, cursor: Cursor) {
    pub fn undo(&mut self) -> bool {
    pub fn redo(&mut self) -> bool {
    pub fn move_cursor(&mut self, m: Motion, extend_selection: bool) {
    pub fn select_all(&mut self) {
    pub fn selection(&self) -> Option<Row> {
    pub fn replace_selection(&mut self, mut row: Row) {
    // Una sagoma che supererebbe il tetto di annidamento non si inserisce.
    pub fn insert(&mut self, what: Insert) {
    // Digitazione: applica le regole del §3. `auto` sono i comandi automatici della sintassi.
    pub fn type_char(&mut self, c: char, auto: &[AutoCommand]) {
```

### `FUNCTION_NAMES`

`kosmos::math_edit::FUNCTION_NAMES` · `crates/kosmos/src/math_edit/model.rs`

Nomi di funzione in tondo (anche macro LaTeX): una fila di lettere che coincide con uno di essi non è un prodotto di variabili.

```rust
pub const FUNCTION_NAMES: &[&str] = &[
    "sin", "cos", "tan", "cot", "sec", "csc", "arcsin", "arccos", "arctan", "sinh", "cosh", "tanh", "coth", "log",
    "ln", "exp", "lim", "min", "max", "det", "gcd", "arg", "deg", "dim", "ker", "sup", "inf",
];
```

### `GlyphStyle`

`kosmos::math_edit::GlyphStyle` · `crates/kosmos/src/math_edit/layout.rs`

Ruolo tipografico di un carattere: lo assegna il layout.

```rust
pub enum GlyphStyle {
    /// Lettera isolata: corsivo.
    Variable,
    Digit,
    BinaryOp,
    Relation,
    /// Nome di funzione noto (`sin`, `lim`…): tondo.
    Function,
    /// Punteggiatura, parentesi, simboli e glifi grandi.
    Symbol,
}
```

### `Insert`

`kosmos::math_edit::Insert` · `crates/kosmos/src/math_edit/edit.rs`

```rust
pub enum Insert {
    Text(SharedString),
    Shape { kind: ShapeKind, wrap: Wrap },
}
```

### `ItemBox`

`kosmos::math_edit::ItemBox` · `crates/kosmos/src/math_edit/layout.rs`

Un nodo di una riga: il suo rettangolo e, se è un carattere, ciò che va disegnato.

```rust
pub struct ItemBox {
    pub rect: Rect,
    pub glyph: Option<(char, GlyphStyle)>,
}  // campi non pub omessi
```

### `Layout`

`kosmos::math_edit::Layout` · `crates/kosmos/src/math_edit/layout.rs`

```rust
pub struct Layout {
}  // campi non pub omessi
    pub fn rows(&self) -> &[RowBox] {
    pub fn size(&self) -> (f32, f32) {
    pub fn baseline(&self) -> f32 {
    // Filetto del cursore: largo zero, alto quanto la riga che lo contiene.
    pub fn caret(&self, c: &Cursor) -> Rect {
    // Rettangolo di una casella (il percorso vuoto è la riga radice).
    pub fn slot_rect(&self, path: &[(usize, usize)]) -> Rect {
    // Rettangolo del nodo `index` della riga `row_path`: per una sagoma, l'intero ingombro.
    pub fn item_rect(&self, row_path: &[(usize, usize)], index: usize) -> Option<Rect> {
    // Posizione più vicina: la riga più profonda che contiene il punto (o la radice), poi il cursore più vicino in x.
    pub fn hit(&self, x: f32, y: f32) -> Cursor {
```

### `layout`

`kosmos::math_edit::layout` · `crates/kosmos/src/math_edit/layout.rs`

```rust
pub fn layout(row: &Row, base_size: f32, m: &dyn Measure) -> Layout {
```

### `MathField`

`kosmos::math_edit::MathField` · `crates/kosmos/src/math_edit/field_view.rs`

```rust
pub struct MathField {
}  // campi non pub omessi
    pub fn new(state: &Entity<MathFieldState>) -> Self {
    // Contenuto non valido: bordo `err`.
    pub fn invalid(mut self, invalid: bool) -> Self {
    // Non modificabile: opacità ridotta, senza fuoco né cursore.
    pub fn disabled(mut self, disabled: bool) -> Self {
    pub fn width(mut self, w: Pixels) -> Self {
    // Larghezza piena in una colonna (`flex_col`), come `Field::full_width`.
    pub fn full_width(mut self) -> Self {
    // Unità di misura in coda al campo, come `Field::unit`.
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
    // Esempio nel testo della sintassi: finché il contenuto è diverso compare «Usa l'esempio», che lo scrive (`set_text`).
    pub fn example(mut self, example: impl Into<SharedString>) -> Self {
    // Chiamata dopo «Usa l'esempio» (il `set_text` non emette `Changed`): l'app applica il nuovo contenuto.
    pub fn on_use_example(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    // Opt-in alla tastiera a schermo (`KeyboardDock`): con il fuoco il campo diventa il bersaglio dei tasti.
    pub fn math_keyboard(mut self, on: bool) -> Self {
```

### `MathFieldEvent`

`kosmos::math_edit::MathFieldEvent` · `crates/kosmos/src/math_edit/field.rs`

Cosa il campo comunica a chi lo possiede.

```rust
pub enum MathFieldEvent {
    /// Il contenuto è cambiato (digitazione, tastiera a schermo, annulla, incolla…), non per `set_text`.
    Changed,
    /// Invio.
    Submit,
    /// Esc.
    Cancel,
    /// Il campo ha perso il fuoco.
    Blur,
}
```

### `MathFieldState`

`kosmos::math_edit::MathFieldState` · `crates/kosmos/src/math_edit/field.rs`

```rust
pub struct MathFieldState {
}  // campi non pub omessi
    pub fn new(syntax: Rc<dyn MathSyntax>, window: &mut Window, cx: &mut Context<Self>) -> Self {
    // Segnaposto attenuato, come `InputState::placeholder`: si vede finché il documento è vuoto, anche col fuoco.
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
    // Il segnaposto da disegnare ora: c'è e il documento è vuoto.
    pub fn placeholder_shown(&self) -> Option<&SharedString> {
    pub fn syntax(&self) -> &Rc<dyn MathSyntax> {
    pub fn doc(&self) -> &Doc {
    // Il contenuto nel testo della sintassi (`MathSyntax::to_text`).
    pub fn text(&self) -> String {
    pub fn is_empty(&self) -> bool {
    // Sostituisce il contenuto da codice (`MathSyntax::from_text`), senza evento `Changed` e azzerando annulla/ripeti.
    pub fn set_text(&mut self, text: &str, cx: &mut Context<Self>) {
    // Posizione del cursore al prossimo buco (come Tab): per riempire una formula da codice dopo `type_text`.
    pub fn next_slot(&mut self, cx: &mut Context<Self>) {
    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
    pub fn is_focused(&self, window: &Window) -> bool {
    // Un carattere digitato, con le regole del §3.
    pub fn type_text(&mut self, text: &str, cx: &mut Context<Self>) {
    // Un inserimento strutturato (tasto della tastiera a schermo). `false` se la sintassi non ammette la sagoma.
    pub fn insert(&mut self, what: Insert, cx: &mut Context<Self>) -> bool {
    // Un tasto della tastiera a schermo: l'inserimento strutturato se la sintassi lo ammette, altrimenti il testo del tasto
    pub fn press(&mut self, key: &KeyAction, cx: &mut Context<Self>) -> bool {
```

### `MathSyntax`

`kosmos::math_edit::MathSyntax` · `crates/kosmos/src/math_edit/edit.rs`

La semantica, data dall'app.

```rust
pub trait MathSyntax {
```

### `Measure`

`kosmos::math_edit::Measure` · `crates/kosmos/src/math_edit/layout.rs`

```rust
pub trait Measure {
```

### `Motion`

`kosmos::math_edit::Motion` · `crates/kosmos/src/math_edit/cursor.rs`

```rust
pub enum Motion {
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    NextSlot,
    PrevSlot,
}
```

### `Node`

`kosmos::math_edit::Node` · `crates/kosmos/src/math_edit/model.rs`

```rust
pub enum Node {
    Char(char),
    Shape(Shape),
}
```

### `PlainSyntax`

`kosmos::math_edit::PlainSyntax` · `crates/kosmos/src/math_edit/plain.rs`

```rust
pub struct PlainSyntax;
```

### `Rect`

`kosmos::math_edit::Rect` · `crates/kosmos/src/math_edit/layout.rs`

```rust
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}  // campi non pub omessi
    pub fn right(&self) -> f32 {
    pub fn bottom(&self) -> f32 {
    pub fn center(&self) -> (f32, f32) {
    // Bordi compresi, con una tolleranza per gli arrotondamenti delle somme in virgola mobile.
    pub fn contains(&self, x: f32, y: f32) -> bool {
```

### `Row`

`kosmos::math_edit::Row` · `crates/kosmos/src/math_edit/model.rs`

```rust
pub struct Row(pub Vec<Node>);
    pub fn text(s: &str) -> Self {
    // La riga raggiunta da un percorso di (nodo, casella); `None` se il percorso non esiste.
    pub fn at(&self, path: &[(usize, usize)]) -> Option<&Row> {
    pub fn at_mut(&mut self, path: &[(usize, usize)]) -> Option<&mut Row> {
    // Per ogni nodo: fa parte di una fila di lettere che è un nome di funzione noto.
    pub fn function_runs(&self) -> Vec<bool> {
```

### `RowBox`

`kosmos::math_edit::RowBox` · `crates/kosmos/src/math_edit/layout.rs`

Una riga (radice o casella): rettangolo, linea di base, dimensione del testo, x di ogni posizione del cursore (una in più dei nodi) e rettangolo di ogni nodo.

```rust
pub struct RowBox {
    pub path: Vec<(usize, usize)>,
    pub rect: Rect,
    pub baseline: f32,
    pub size: f32,
    pub carets: Vec<f32>,
    pub items: Vec<ItemBox>,
}  // campi non pub omessi
```

### `Shape`

`kosmos::math_edit::Shape` · `crates/kosmos/src/math_edit/model.rs`

```rust
pub struct Shape {
    pub kind: ShapeKind,
    pub slots: Vec<Row>,
}  // campi non pub omessi
    pub fn new(kind: ShapeKind) -> Self {
    // Tutte le caselle vuote: la sagoma si può togliere senza perdere nulla.
    pub fn is_blank(&self) -> bool {
```

### `ShapeKind`

`kosmos::math_edit::ShapeKind` · `crates/kosmos/src/math_edit/model.rs`

```rust
pub enum ShapeKind {
    /// Caselle: [numeratore, denominatore].
    Frac,
    /// [radicando] o, con indice, [indice, radicando].
    Root { indexed: bool },
    /// [contenuto]; si attaccano al nodo che precede.
    Sup,
    Sub,
    /// [contenuto]; `( )`, `[ ]`, `| |`.
    Fence { open: char, close: char },
    /// Caselle per righe. Inserita vuota è quadrata (`cols` × `cols`).
    Grid { cols: usize },
    /// Operatore grande: [sotto, sopra, corpo] più, se `binder`, [variabile]. Senza `differential` la variabile si
    /// legge nel limite inferiore («variabile = sotto»); con `differential` si disegna «d variabile» in coda al corpo.
    Big { glyph: char, binder: bool, differential: bool },
    /// [sotto, corpo]: «lim» con l'argomento sotto.
    Under { label: SharedString },
}
    pub fn slot_count(&self) -> usize {
    // Casella che riceve la selezione o il termine a sinistra: radicando, numeratore, corpo.
    pub fn content_slot(&self) -> usize {
```

### `to_latex`

`kosmos::math_edit::to_latex` · `crates/kosmos/src/math_edit/latex.rs`

```rust
pub fn to_latex(row: &Row) -> String {
```

### `Wrap`

`kosmos::math_edit::Wrap` · `crates/kosmos/src/math_edit/edit.rs`

Cosa finisce nella prima casella: niente, la selezione, o il termine a sinistra del cursore.

```rust
pub enum Wrap {
    None,
    Selection,
    LeftTerm,
}
```
