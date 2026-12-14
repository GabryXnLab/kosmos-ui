# Kosmos · overlays

Generato da `scripts/catalogo.py`: non modificarlo a mano. 31 simboli; indice in [INDICE.md](INDICE.md).

### `bind_keys`

`kosmos::overlays::bind_keys` · `crates/kosmos/src/overlays/palette.rs`

Registra `ctrl-k`. Da chiamare una volta, dopo `install`.

```rust
pub fn bind_keys(cx: &mut App) {
```

### `close_dialog`

`kosmos::overlays::close_dialog` · `crates/kosmos/src/overlays/dialog.rs`

```rust
pub fn close_dialog(window: &mut Window, cx: &mut App) {
```

### `close_fullscreen`

`kosmos::overlays::close_fullscreen` · `crates/kosmos/src/overlays/fullscreen.rs`

Chiude lo strato da codice, senza passare dal gestore della richiesta di chiusura.

```rust
pub fn close_fullscreen(window: &mut Window, cx: &mut App) {
```

### `close_sheet`

`kosmos::overlays::close_sheet` · `crates/kosmos/src/overlays/sheet.rs`

```rust
pub fn close_sheet(window: &mut Window, cx: &mut App) {
```

### `Command`

`kosmos::overlays::Command` · `crates/kosmos/src/overlays/palette.rs`

Voce della palette. `id` è ciò che riceve il gestore.

```rust
pub struct Command {
    pub id: SharedString,
    pub label: SharedString,
    pub group: SharedString,
    pub icon: Option<IconName>,
    pub shortcut: Option<SharedString>,
    pub keywords: Vec<SharedString>,
    pub disabled: bool,
}  // campi non pub omessi
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, group: impl Into<SharedString>) -> Self {
    pub fn icon(mut self, name: IconName) -> Self {
    pub fn shortcut(mut self, s: impl Into<SharedString>) -> Self {
    // Visibile in `fg3` ma non eseguibile.
    pub fn disabled(mut self, disabled: bool) -> Self {
    pub fn keywords<S: Into<SharedString>>(mut self, k: impl IntoIterator<Item = S>) -> Self {
```

### `CommandPalette`

`kosmos::overlays::CommandPalette` · `crates/kosmos/src/overlays/palette.rs`

La palette (Ctrl K): campo di ricerca, elenco raggruppato, frecce, Invio, Esc.

```rust
pub struct CommandPalette {
}  // campi non pub omessi
```

### `Confirm`

`kosmos::overlays::Confirm` · `crates/kosmos/src/overlays/confirm_dialog.rs`

Conferma con titolo, spiegazione e, sotto, l'elenco di ciò che l'azione comporta (quanti dati spariscono, cosa non si può annullare). Per il sì/no semplice basta [`super::confirm`].

```rust
pub struct Confirm {
}  // campi non pub omessi
    pub fn new(title: impl Into<SharedString>) -> Self {
    pub fn detail(mut self, d: impl Into<SharedString>) -> Self {
    pub fn consequences(mut self, c: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
    // Intestazione delle conseguenze, solo con lo stile `Bulleted` del preset.
    pub fn heading(mut self, h: impl Into<SharedString>) -> Self {
    pub fn confirm_label(mut self, l: impl Into<SharedString>) -> Self {
    pub fn cancel_label(mut self, l: impl Into<SharedString>) -> Self {
    // Azione distruttiva: bottone di conferma `Danger` e conseguenze in tinta d'errore.
    pub fn danger(mut self) -> Self {
```

### `confirm`

`kosmos::overlays::confirm` · `crates/kosmos/src/overlays/dialog.rs`

Conferma sì/no. `danger` colora il bottone di conferma come azione distruttiva.

```rust
pub fn confirm(
    window: &mut Window,
    cx: &mut App,
    title: impl Into<SharedString>,
    detail: impl Into<SharedString>,
    confirm_label: impl Into<SharedString>,
    danger: bool,
    on_confirm: impl Fn(&mut Window, &mut App) + 'static,
) {
```

### `Dialog`

`kosmos::overlays::Dialog` · `crates/kosmos/src/overlays/dialog.rs`

Contenuto di un dialog modale: titolo, dettaglio, corpo libero e azioni. Il corpo scorre quando supera la finestra (titolo e azioni restano fermi). Esc o clic sullo scrim lo chiudono.

```rust
pub struct Dialog {
}  // campi non pub omessi
    pub fn new(title: impl Into<SharedString>) -> Self {
    pub fn detail(mut self, d: impl Into<SharedString>) -> Self {
    pub fn body(mut self, el: impl IntoElement) -> Self {
    // Larghezza di questo dialog al posto di `Controls::dialog_w` (corpi con un elenco da leggere).
    pub fn width(mut self, w: Pixels) -> Self {
    // Chiamato quando il dialog si chiude senza passare da un bottone (Esc, clic sullo scrim); non parte dai bottoni.
    pub fn on_dismiss(mut self, f: impl Fn(&mut App) + 'static) -> Self {
    pub fn actions(mut self, a: impl IntoIterator<Item = DialogAction>) -> Self {
```

### `DialogAction`

`kosmos::overlays::DialogAction` · `crates/kosmos/src/overlays/dialog.rs`

Bottone del piede del dialog: esegue il gestore e chiude il dialog.

```rust
pub struct DialogAction {
}  // campi non pub omessi
    pub fn new(label: impl Into<SharedString>) -> Self {
    pub fn primary(mut self) -> Self {
    // Bottone senza bordo (di solito «Annulla»).
    pub fn ghost(mut self) -> Self {
    pub fn danger(mut self) -> Self {
    pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
    // Il bottone chiude (ed esegue `on_click`) solo se `f` restituisce `true`: con `false` il dialog resta aperto, di solito
    pub fn check(mut self, f: impl Fn(&mut Window, &mut App) -> bool + 'static) -> Self {
```

### `DialogCard`

`kosmos::overlays::DialogCard` · `crates/kosmos/src/overlays/dialog_card.rs`

Il corpo di un dialog (titolo, dettaglio, corpo, bottoni) disegnabile anche in linea dentro una vista, senza overlay: una domanda o un esito che riguarda solo quella vista. Con `.icon(..)` il tono dice a colpo d'occhio di che si tratta. `open_dialog` usa lo stesso contenuto dentro la finestra modale.

```rust
pub struct DialogCard {
}  // campi non pub omessi
    pub fn new(title: impl Into<SharedString>) -> Self {
    pub fn detail(mut self, d: impl Into<SharedString>) -> Self {
    // Icona accanto al titolo, colorata dal tono.
    pub fn icon(mut self, i: impl Into<IconSource>, tone: Tone) -> Self {
    pub fn body(mut self, el: impl IntoElement) -> Self {
    // Bottoni in fondo, allineati a destra (di solito `Button`).
    pub fn actions(mut self, a: impl IntoIterator<Item = impl IntoElement>) -> Self {
    // Larghezza al posto di `Controls::dialog_w`.
    pub fn width(mut self, w: Pixels) -> Self {
```

### `filter`

`kosmos::overlays::filter` · `crates/kosmos/src/overlays/fuzzy.rs`

Indici dei comandi che corrispondono, raggruppati per `group` nell'ordine di prima comparsa e, dentro il gruppo, dal punteggio più alto (a parità, l'ordine originale).

```rust
pub fn filter(commands: &[Command], query: &str) -> Vec<usize> {
```

### `Fullscreen`

`kosmos::overlays::Fullscreen` · `crates/kosmos/src/overlays/fullscreen.rs`

Contenuto di uno strato a tutto schermo e il suo gestore della richiesta di chiusura.

```rust
pub struct Fullscreen {
}  // campi non pub omessi
    pub fn new(view: impl Into<AnyView>) -> Self {
    // Richiamato quando l'utente chiede di chiudere (Esc, o [`request_close_fullscreen`]); `true` chiude, `false`
    pub fn on_close_request(mut self, f: impl Fn(&mut Window, &mut App) -> bool + 'static) -> Self {
```

### `fuzzy_score`

`kosmos::overlays::fuzzy_score` · `crates/kosmos/src/overlays/fuzzy.rs`

Punteggio di `query` come sottosequenza di `text` (maiuscole e accenti ignorati); `None` se non lo è. Premia l'inizio del testo, l'inizio di una parola e i caratteri consecutivi; penalizza i salti.

```rust
pub fn fuzzy_score(query: &str, text: &str) -> Option<u32> {
```

### `match_marks`

`kosmos::overlays::match_marks` · `crates/kosmos/src/overlays/fuzzy.rs`

Intervalli di byte di `text` da evidenziare per `query`: ogni parola come sottostringa contigua (la prima occorrenza); con `subsequence` e senza una sottostringa intera, i caratteri della sottosequenza di `fuzzy_score`.

```rust
pub fn match_marks(query: &str, text: &str, subsequence: bool) -> Vec<(u32, u32)> {
```

### `on_open_palette`

`kosmos::overlays::on_open_palette` · `crates/kosmos/src/overlays/palette.rs`

Collega `ctrl-k` alla palette della finestra attiva; `commands` si rilegge a ogni apertura.

```rust
pub fn on_open_palette(
    cx: &mut App,
    commands: impl Fn(&App) -> Vec<Command> + 'static,
    on_run: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
) {
```

### `on_palette_query`

`kosmos::overlays::on_palette_query` · `crates/kosmos/src/overlays/palette.rs`

Registra i comandi che dipendono da ciò che l'utente scrive (es. «Cerca «testo»»). `provider` si richiama a ogni modifica della query, non vuota; le voci compaiono in testa, nell'ordine dato e senza filtro sfocato, e passano allo stesso gestore `run` delle statiche. Vale per ogni palette aperta dopo la registrazione.

```rust
pub fn on_palette_query(cx: &mut App, provider: impl Fn(&str, &App) -> Vec<Command> + 'static) {
```

### `open_confirm`

`kosmos::overlays::open_confirm` · `crates/kosmos/src/overlays/confirm_dialog.rs`

Apre la conferma; `on_confirm` parte solo con il bottone di conferma (Annulla, Esc e scrim chiudono e basta).

```rust
pub fn open_confirm(window: &mut Window, cx: &mut App, spec: Confirm, on_confirm: impl Fn(&mut Window, &mut App) + 'static) {
```

### `open_dialog`

`kosmos::overlays::open_dialog` · `crates/kosmos/src/overlays/dialog.rs`

Apre un dialog; `build` si richiama a ogni disegno, quindi può leggere stato vivo.

```rust
pub fn open_dialog(window: &mut Window, cx: &mut App, build: impl Fn(&mut Window, &mut App) -> Dialog + 'static) {
```

### `open_fullscreen`

`kosmos::overlays::open_fullscreen` · `crates/kosmos/src/overlays/fullscreen.rs`

Apre lo strato nella finestra (serve `overlays::root`). Uno solo alla volta: se ce n'è già uno aperto la chiamata è ignorata (uno strato già in uscita viene invece sostituito). Il focus va allo strato (il contenuto sposta il proprio dove serve) e alla chiusura torna a ciò che lo aveva prima. Esc chiede la chiusura, salvo che il contenuto fermi l'evento prima.

```rust
pub fn open_fullscreen(window: &mut Window, cx: &mut App, content: Fullscreen) {
```

### `open_palette`

`kosmos::overlays::open_palette` · `crates/kosmos/src/overlays/palette.rs`

Apre la palette nella finestra (serve `overlays::root`). `on_run` riceve l'`id` del comando scelto.

```rust
pub fn open_palette(window: &mut Window, cx: &mut App, commands: Vec<Command>, on_run: impl Fn(&SharedString, &mut Window, &mut App) + 'static) {
```

### `open_sheet`

`kosmos::overlays::open_sheet` · `crates/kosmos/src/overlays/sheet.rs`

Apre lo sheet da un lato (serve `overlays::root`); Esc, clic sullo scrim o la X lo chiudono. `build` si richiama a ogni disegno. Uno solo alla volta: se ce n'è già uno aperto la chiamata è ignorata.

```rust
pub fn open_sheet(window: &mut Window, cx: &mut App, side: Side, build: impl Fn(&mut Window, &mut App) -> Sheet + 'static) {
```

### `OpenPalette`

`kosmos::overlays::OpenPalette` · `crates/kosmos/src/overlays/palette.rs`

Ctrl K: apre la palette registrata con [`on_open_palette`].

```rust
actions!(…, [OpenPalette])  // azione gpui
```

### `OverlayRoot`

`kosmos::overlays::OverlayRoot` · `crates/kosmos/src/overlays/host.rs`

Vista radice del contenuto: disegna l'app e sopra, in pila, toast e palette.

```rust
pub struct OverlayRoot {
}  // campi non pub omessi
```

### `request_close_fullscreen`

`kosmos::overlays::request_close_fullscreen` · `crates/kosmos/src/overlays/fullscreen.rs`

Come Esc: interroga `on_close_request` e chiude solo se acconsente. Per il pulsante di chiusura del contenuto.

```rust
pub fn request_close_fullscreen(window: &mut Window, cx: &mut App) {
```

### `root`

`kosmos::overlays::root` · `crates/kosmos/src/overlays/host.rs`

Avvolge la vista dell'app. Da usare come contenuto di `open_window`, una volta per finestra.

```rust
pub fn root(view: impl Into<AnyView>, window: &mut Window, cx: &mut App) -> Entity<OverlayRoot> {
```

### `Sheet`

`kosmos::overlays::Sheet` · `crates/kosmos/src/overlays/sheet.rs`

Contenuto di uno sheet laterale: titolo fisso e corpo scorrevole.

```rust
pub struct Sheet {
}  // campi non pub omessi
    pub fn new(title: impl Into<SharedString>) -> Self {
    pub fn body(mut self, el: impl IntoElement) -> Self {
    // Larghezza; senza, 14 volte l'altezza dei controlli. Mai oltre 3/4 della finestra.
    pub fn width(mut self, w: Pixels) -> Self {
```

### `Side`

`kosmos::overlays::Side`, ri-esportato da `gpui_kit::component::Side`.

### `substring_score`

`kosmos::overlays::substring_score` · `crates/kosmos/src/overlays/fuzzy.rs`

Punteggio di una ricerca per **sottostringa contigua**: ogni parola di `query` deve comparire intera in `text` (maiuscole e accenti ignorati). Per i testi lunghi (descrizioni, esempi), dove una sottosequenza sparsa corrisponderebbe quasi a tutto. Query vuota = `Some(0)`.

```rust
pub fn substring_score(query: &str, text: &str) -> Option<u32> {
```

### `Toast`

`kosmos::overlays::Toast` · `crates/kosmos/src/overlays/toast.rs`

Notifica in pila in basso a destra. Scade da sola, tranne `Tone::Err`, che resta finché non si chiude.

```rust
pub struct Toast {
}  // campi non pub omessi
    pub fn new(title: impl Into<SharedString>) -> Self {
    pub fn detail(mut self, d: impl Into<SharedString>) -> Self {
    pub fn tone(mut self, t: Tone) -> Self {
    // Bottone nel toast; dopo il clic il toast si chiude.
    pub fn action(mut self, label: impl Into<SharedString>, on_click: impl Fn(&mut Window, &mut App) + 'static) -> Self {
```

### `toast`

`kosmos::overlays::toast` · `crates/kosmos/src/overlays/toast.rs`

Mostra un toast nella finestra (serve `overlays::root`).

```rust
pub fn toast(t: Toast, window: &mut Window, cx: &mut App) {
```
