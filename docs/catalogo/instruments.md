# Kosmos · instruments

Generato da `scripts/catalogo.py`: non modificarlo a mano. 25 simboli; indice in [INDICE.md](INDICE.md).

### `Console`

`kosmos::Console` · `crates/kosmos/src/instruments/console.rs`

```rust
pub struct Console {
}  // campi non pub omessi
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
    pub fn with_max_lines(max_lines: usize, window: &mut Window, cx: &mut Context<Self>) -> Self {
    // Il prompt davanti all'ingresso e alle righe digitate (default `>>`).
    pub fn prompt(mut self, prompt: impl Into<SharedString>) -> Self {
    // Aggiunge una riga in uscita (la risposta dell'app a un `Submit`) e scorre in fondo.
    pub fn push(&mut self, line: Line, cx: &mut Context<Self>) {
    pub fn clear(&mut self, cx: &mut Context<Self>) {
    pub fn len(&self) -> usize {
    pub fn is_empty(&self) -> bool {
    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
```

### `ConsoleEvent`

`kosmos::ConsoleEvent` · `crates/kosmos/src/instruments/console.rs`

```rust
pub enum ConsoleEvent {
    Submit(String),
}
```

### `DEFAULT_MAX_LINES`

`kosmos::DEFAULT_MAX_LINES` · `crates/kosmos/src/instruments/console.rs`

Righe conservate di default: le più vecchie si scartano.

```rust
pub const DEFAULT_MAX_LINES: usize = 1000;
```

### `format_param`

`kosmos::format_param` · `crates/kosmos/src/instruments/numeric.rs`

Testo di un valore: con un passo, tante cifre quante ne ha il passo; senza, al più 6 decimali senza zeri in coda, e notazione scientifica per ordini di grandezza estremi.

```rust
pub fn format_param(value: f64, step: Option<f64>) -> String {
```

### `format_time`

`kosmos::format_time` · `crates/kosmos/src/instruments/transport.rs`

«t = 1,25 s»: due decimali nel separatore di `Labels.decimal` e il simbolo di `TransportLabels::time_symbol`; tempo non finito = «—»; l'unità è omessa se vuota.

```rust
pub fn format_time(t: f64, unit: &str, l: &Labels) -> String {
```

### `fraction_time`

`kosmos::fraction_time` · `crates/kosmos/src/instruments/transport.rs`

Tempo per una posizione del cursore, con clamp a `0..=duration`.

```rust
pub fn fraction_time(fraction: f32, duration: f64) -> f64 {
```

### `from_slider`

`kosmos::from_slider` · `crates/kosmos/src/instruments/numeric.rs`

Valore per una posizione dello slider; inversa di [`to_slider`].

```rust
pub fn from_slider(t: f64, min: f64, max: f64, scale: Scale) -> f64 {
```

### `History`

`kosmos::History` · `crates/kosmos/src/instruments/history.rs`

Righe inviate, più recente in coda; il cursore `None` sta sulla bozza in corso.

```rust
pub struct History {
}  // campi non pub omessi
    pub fn new(cap: usize) -> Self {
    // Registra una riga inviata: le vuote e la ripetizione della precedente non contano. Riporta il cursore alla bozza.
    pub fn push(&mut self, line: &str) {
    // Freccia su: la riga precedente (la prima volta salva `current` come bozza). Al bordo resta sulla più vecchia.
    pub fn older(&mut self, current: &str) -> Option<&str> {
    // Freccia giù: la riga successiva; oltre l'ultima torna la bozza. Sulla bozza non fa nulla.
    pub fn newer(&mut self) -> Option<&str> {
```

### `Line`

`kosmos::Line` · `crates/kosmos/src/instruments/console.rs`

```rust
pub enum Line {
    Input(SharedString),
    Output(SharedString),
    Error(SharedString),
    Info(SharedString),
}
    pub fn output(t: impl Into<SharedString>) -> Self {
    pub fn error(t: impl Into<SharedString>) -> Self {
    pub fn info(t: impl Into<SharedString>) -> Self {
```

### `Param`

`kosmos::Param` · `crates/kosmos/src/instruments/param.rs`

```rust
pub struct Param {
    pub id: SharedString,
    pub label: SharedString,
    pub unit: Option<SharedString>,
    pub min: f64,
    pub max: f64,
    pub step: Option<f64>,
    pub scale: Scale,
    pub value: f64,
    pub description: Option<SharedString>,
    pub info: Option<FieldInfo>,
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, min: f64, max: f64, value: f64) -> Self {
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
    pub fn step(mut self, step: f64) -> Self {
    // Numero intero: passo 1 (il campo non mostra decimali).
    pub fn integer(self) -> Self {
    // Descrizione sotto il cursore; va a capo dentro la colonna.
    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
    // Icona ⓘ accanto all'etichetta con la scheda (descrizione, unità, dominio, esempio).
    pub fn info(mut self, info: FieldInfo) -> Self {
    pub fn log(mut self) -> Self {
```

### `ParamEvent`

`kosmos::ParamEvent` · `crates/kosmos/src/instruments/param.rs`

```rust
pub enum ParamEvent {
    /// Cambio di una riga numerica.
    Changed { id: SharedString, value: f64 },
    /// Cambio di una riga di testo, scelta o bool (le numeriche emettono `Changed`).
    Value { id: SharedString, value: ParamValue },
}
```

### `ParamInspector`

`kosmos::ParamInspector` · `crates/kosmos/src/instruments/inspector.rs`

```rust
pub struct ParamInspector {
}  // campi non pub omessi
    pub fn new() -> Self {
    // Opt-in alla tastiera a schermo (`KeyboardDock`) dei campi di testo dei parametri, numerici e di testo: con il focus il
    pub fn math_keyboard(&mut self, on: bool, cx: &mut Context<Self>) {
    // Sintassi dei parametri `ParamSpec::math`, da impostare prima di aggiungere i gruppi: senza, il campo scrive testo semplice.
    pub fn math_syntax(&mut self, syntax: Rc<dyn MathSyntax>) {
    // `true` se non c'è nemmeno un parametro: il `Workbench` allora non riserva la colonna dell'ispettore.
    pub fn is_empty(&self) -> bool {
    // Aggiunge un gruppo con titolo (titolo vuoto = senza intestazione né ripristino: la colonna è una card di soli campi); i cambi delle sue righe escono dall'ispettore (`Changed` per i numeri, `Value` per il resto).
    pub fn add_group<P: Into<ParamSpec>>(&mut self, title: impl Into<SharedString>, params: Vec<P>, window: &mut Window, cx: &mut Context<Self>) {
    // Sostituisce le righe del gruppo con quel titolo (gli altri gruppi e l'ordine restano); se non esiste lo aggiunge in fondo.
    pub fn replace_group<P: Into<ParamSpec>>(&mut self, title: impl Into<SharedString>, params: Vec<P>, window: &mut Window, cx: &mut Context<Self>) {
    // Toglie il gruppo con quel titolo; `false` se non esiste.
    pub fn remove_group(&mut self, title: &str, cx: &mut Context<Self>) -> bool {
    // Imposta un parametro numerico da codice per `id` (senza eventi); `false` se non esiste o non è numerico.
    pub fn set_value(&mut self, id: &str, value: f64, window: &mut Window, cx: &mut Context<Self>) -> bool {
    // Imposta un parametro di qualunque tipo da codice (senza eventi) e ridisegna la riga: cursore, campo, scelta o
    pub fn set(&mut self, id: &str, value: ParamValue, window: &mut Window, cx: &mut Context<Self>) -> bool {
    // Valore numerico di `id` (`None` se non esiste o non è un cursore).
    pub fn value(&self, id: &str, cx: &App) -> Option<f64> {
    // Valore di `id` di qualunque tipo.
    pub fn get(&self, id: &str, cx: &App) -> Option<ParamValue> {
    // Tutti i valori, nell'ordine in cui le righe sono state aggiunte.
    pub fn values(&self, cx: &App) -> Vec<(SharedString, ParamValue)> {
    // Mostra (o toglie, con `None`) il messaggio d'errore sotto il campo `id` e il suo bordo rosso; si toglie anche alla prima
    pub fn set_error(&mut self, id: &str, error: Option<SharedString>, cx: &mut Context<Self>) -> bool {
    // Etichetta e valore di ogni campo compilato, nell'ordine delle righe: testi e scelte vuoti e interruttori spenti si
    pub fn summary(&self, cx: &App) -> Vec<(SharedString, SharedString)> {
    // `true` se almeno un campo mostra un errore (`set_error`).
    pub fn has_errors(&self, cx: &App) -> bool {
    // Id dei parametri obbligatori ancora vuoti.
    pub fn missing(&self, cx: &App) -> Vec<SharedString> {
```

### `ParamRow`

`kosmos::ParamRow` · `crates/kosmos/src/instruments/param.rs`

```rust
pub struct ParamRow {
}  // campi non pub omessi
    pub fn new(mut param: Param, window: &mut Window, cx: &mut Context<Self>) -> Self {
    pub fn id(&self) -> &SharedString {
    pub fn label(&self) -> &SharedString {
    pub fn value(&self) -> f64 {
    // Imposta il valore da codice (agganciato al passo e all'intervallo): non emette eventi.
    pub fn set_value(&mut self, value: f64, window: &mut Window, cx: &mut Context<Self>) {
    // Torna al valore iniziale; emette `Changed` solo se è diverso.
    pub fn reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
```

### `ParamSpec`

`kosmos::ParamSpec` · `crates/kosmos/src/instruments/spec.rs`

Un parametro di qualunque tipo. I numerici si creano con [`Param`] (che converte da solo); gli altri con [`ParamSpec::text`], [`ParamSpec::choice`], [`ParamSpec::bool`].

```rust
pub struct ParamSpec {
}  // campi non pub omessi
    // Campo di testo a una riga (default vuoto).
    pub fn text(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
    // Scelta fra `options`: sono segmenti fino a 3 opzioni, un menu a tendina oltre. Senza `.default(..)` nessuna è scelta.
    pub fn choice(id: impl Into<SharedString>, label: impl Into<SharedString>, options: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
    // Scelta a menu a tendina con le opzioni raggruppate sotto un titolo (nell'ordine dato, gruppi vuoti scartati): il valore
    pub fn choice_grouped<G, O>(id: impl Into<SharedString>, label: impl Into<SharedString>, groups: impl IntoIterator<Item = (G, O)>) -> Self
    where
        G: Into<SharedString>,
        O: IntoIterator,
        O::Item: Into<SharedString>,
    {
    // Formula modificata con un campo strutturato (`MathField`); il valore è il testo della sintassi dell'ispettore
    pub fn math(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
    // Interruttore (a una sola opzione, con l'etichetta accanto).
    pub fn bool(id: impl Into<SharedString>, label: impl Into<SharedString>, default: bool) -> Self {
    // Descrizione sotto la riga; va a capo dentro la colonna.
    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
    // Obbligatorio: testo vuoto o scelta mancante sono segnalati da [`ParamSpec::is_missing`] e dal bordo d'errore.
    pub fn required(mut self) -> Self {
    // Valore iniziale: testo per le righe di testo, l'opzione (per testo) per le scelte, `bool` per gli interruttori,
    pub fn default(mut self, v: impl Into<ParamValue>) -> Self {
    // Segnaposto di una riga di testo.
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
    // Font monospazio (espressioni, formule) per una riga di testo.
    pub fn mono(mut self) -> Self {
    // Icona ⓘ accanto all'etichetta con la scheda (descrizione, unità, dominio, esempio); vale per le righe di testo.
    pub fn info(mut self, info: FieldInfo) -> Self {
    // Esempio: finché il campo non lo contiene compare «Usa l'esempio» dentro il campo, che lo scrive con un clic
    pub fn example(mut self, example: impl Into<SharedString>) -> Self {
    // Unità di misura a destra, dentro il campo (righe di testo).
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
    // Chip «facoltativo» accanto all'etichetta (righe di testo).
    pub fn optional(mut self) -> Self {
    // Errore iniziale sotto il campo, con il bordo rosso; poi lo gestisce `ParamInspector::set_error`.
    pub fn invalid(mut self, message: impl Into<SharedString>) -> Self {
    pub fn id(&self) -> &SharedString {
    // Valore iniziale della riga (per i numerici, già agganciato a passo e intervallo).
    pub fn default_value(&self) -> ParamValue {
    // `true` se la riga è obbligatoria e `value` è vuoto (testo di soli spazi, scelta mancante). I numeri e i bool hanno sempre un valore.
    pub fn is_missing(&self, value: &ParamValue) -> bool {
```

### `ParamValue`

`kosmos::ParamValue` · `crates/kosmos/src/instruments/spec.rs`

Valore di un parametro, uguale per ogni tipo di riga.

```rust
pub enum ParamValue {
    Number(f64),
    Text(SharedString),
    /// L'opzione scelta (vuota se nessuna).
    Choice(SharedString),
    Bool(bool),
}
    pub fn as_f64(&self) -> Option<f64> {
    // Testo di una riga di testo o di scelta.
    pub fn as_str(&self) -> Option<&str> {
    pub fn as_bool(&self) -> Option<bool> {
```

### `parse_number`

`kosmos::parse_number` · `crates/kosmos/src/instruments/numeric.rs`

Legge un numero scritto a mano: virgola o punto decimale, spazi ignorati, segno, `1e-3` e un prefisso SI finale (`k M m µ u n`). Testo vuoto, non numerico o non finito = `None`.

```rust
pub fn parse_number(text: &str) -> Option<f64> {
```

### `Scale`

`kosmos::Scale` · `crates/kosmos/src/instruments/numeric.rs`

Come il valore percorre lo slider.

```rust
pub enum Scale {
    #[default]
    Linear,
    Log,
}
```

### `snap`

`kosmos::snap` · `crates/kosmos/src/instruments/numeric.rs`

Porta `value` nell'intervallo e, con un passo, al suo multiplo più vicino a partire da `min`.

```rust
pub fn snap(value: f64, min: f64, max: f64, step: Option<f64>) -> f64 {
```

### `speed_index`

`kosmos::speed_index` · `crates/kosmos/src/instruments/transport.rs`

Indice del segmento attivo fra le velocità offerte: la più vicina (in scala logaritmica) a quella data; velocità non valida = la prima ≥ 1 (o l'ultima).

```rust
pub fn speed_index(speed: f32, speeds: &[f32]) -> usize {
```

### `speed_label`

`kosmos::speed_label` · `crates/kosmos/src/instruments/transport.rs`

«0,25×», «1×»: la velocità col separatore decimale corrente.

```rust
pub fn speed_label(speed: f32, l: &Labels) -> String {
```

### `SPEEDS`

`kosmos::SPEEDS` · `crates/kosmos/src/instruments/transport.rs`

Velocità offerte dai segmenti.

```rust
pub const SPEEDS: [f32; 4] = [0.25, 0.5, 1., 2.];
```

### `time_fraction`

`kosmos::time_fraction` · `crates/kosmos/src/instruments/transport.rs`

Posizione del cursore (0..=1) per un tempo; durata nulla o non finita = 0.

```rust
pub fn time_fraction(t: f64, duration: f64) -> f32 {
```

### `to_slider`

`kosmos::to_slider` · `crates/kosmos/src/instruments/numeric.rs`

Posizione dello slider (0..=1) per un valore.

```rust
pub fn to_slider(value: f64, min: f64, max: f64, scale: Scale) -> f32 {
```

### `Transport`

`kosmos::Transport` · `crates/kosmos/src/instruments/transport.rs`

```rust
pub struct Transport {
}  // campi non pub omessi
    pub fn new(id: impl Into<ElementId>) -> Self {
    // In riproduzione: il pulsante mostra «Pausa», altrimenti «Riproduci».
    pub fn playing(mut self, playing: bool) -> Self {
    pub fn time(mut self, t: f64) -> Self {
    // Con una durata compare il cursore di posizione trascinabile; senza, solo il tempo.
    pub fn duration(mut self, d: Option<f64>) -> Self {
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
    // Con `Some` compaiono i segmenti di velocità (di default 0,25× 0,5× 1× 2×) con quello più vicino attivo.
    pub fn speed(mut self, speed: Option<f32>) -> Self {
    // Velocità offerte dai segmenti (default [`SPEEDS`]); positive, in ordine crescente.
    pub fn speeds(mut self, speeds: &[f32]) -> Self {
    pub fn on_toggle(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    // Passo indietro (−1) o avanti (+1); i due pulsanti compaiono solo se impostato.
    pub fn on_step(mut self, f: impl Fn(i8, &mut Window, &mut App) + 'static) -> Self {
    pub fn on_reset(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    // Trascinamento del cursore, con il tempo già limitato a `0..=durata`.
    pub fn on_seek(mut self, f: impl Fn(f64, &mut Window, &mut App) + 'static) -> Self {
    pub fn on_speed(mut self, f: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
```

### `ValueRow`

`kosmos::ValueRow` · `crates/kosmos/src/instruments/value_row.rs`

```rust
pub struct ValueRow {
}  // campi non pub omessi
    pub fn id(&self) -> &SharedString {
    pub fn label(&self) -> &SharedString {
    pub fn value(&self) -> &ParamValue {
    // Errore da mostrare sotto il campo (con il bordo rosso), o `None` per toglierlo; lo toglie anche la prima modifica dell'utente.
    pub fn set_error(&mut self, error: Option<SharedString>, cx: &mut Context<Self>) {
    pub fn has_error(&self) -> bool {
    pub fn is_missing(&self) -> bool {
    // Imposta il valore da codice: aggiorna il controllo, non emette eventi. `false` se il tipo non combacia con la riga.
    pub fn set(&mut self, v: ParamValue, window: &mut Window, cx: &mut Context<Self>) -> bool {
    // Torna al valore iniziale; emette l'evento solo se è diverso.
    pub fn reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
```
