# Kosmos · labels

Generato da `scripts/catalogo.py`: non modificarlo a mano. 25 simboli; indice in [INDICE.md](INDICE.md).

### `BoardLabels`

`kosmos::BoardLabels` · `crates/kosmos/src/labels.rs`

Bacheca a colonne.

```rust
    BoardLabels {
        empty: "Nessun elemento", "No items";
    }
```

### `ChartLabels`

`kosmos::ChartLabels` · `crates/kosmos/src/labels.rs`

Schede al passaggio e legende dei grafici.

```rust
    ChartLabels {
        value: "Valore", "Value";
        share: "Quota", "Share";
        total: "Totale", "Total";
        partial: "Parziale", "Partial";
        more: "più", "more";
        less: "meno", "less";
        /// Nome accessibile di un grafico senza etichetta dell'app; contiene `{series}` (i nomi delle serie).
        figure: "Grafico: {series}", "Chart: {series}";
        /// Nome accessibile di un grafico senza etichetta né serie con nome.
        figure_plain: "Grafico", "Chart";
        /// Nome accessibile di una tabella; contiene `{n}` (righe).
        table: "Tabella, {n} righe", "Table, {n} rows";
    }
```

### `CommonLabels`

`kosmos::CommonLabels` · `crates/kosmos/src/labels.rs`

Testi condivisi da più componenti.

```rust
    CommonLabels {
        close: "Chiudi", "Close";
        cancel: "Annulla", "Cancel";
        confirm: "Conferma", "Confirm";
        back: "Indietro", "Back";
        forward: "Avanti", "Forward";
        search: "Cerca", "Search";
        clear: "Svuota", "Clear";
        retry: "Riprova", "Retry";
        send: "Invia", "Send";
        stop: "Interrompi", "Stop";
        reset: "Ripristina", "Reset";
        settings: "Impostazioni", "Settings";
        no_results: "Nessun risultato", "No results";
        nothing_to_show: "Niente da mostrare", "Nothing to show";
        /// Contiene `{a}` e `{b}`: «3 di 12».
        count_of: "{a} di {b}", "{a} of {b}";
        /// `BudgetBar` senza tetto; contiene `{a}`: «120, senza tetto».
        no_limit: "{a}, senza tetto", "{a}, no limit";
    }
```

### `ConfirmLabels`

`kosmos::ConfirmLabels` · `crates/kosmos/src/labels.rs`

Default di `Confirm` e `open_confirm` (i setter per istanza vincono).

```rust
    ConfirmLabels {
        details: "Cosa succede:", "What happens:";
    }
```

### `DataViewLabels`

`kosmos::DataViewLabels` · `crates/kosmos/src/labels.rs`

```rust
    DataViewLabels {
        empty: "Nessun dato", "No data";
        no_results_hint: "Cambia la ricerca o togli un filtro.", "Change the search or remove a filter.";
    }
```

### `FieldLabels`

`kosmos::FieldLabels` · `crates/kosmos/src/labels.rs`

`Field` e `FieldInfo`.

```rust
    FieldLabels {
        use_example: "Usa l'esempio", "Use the example";
        optional: "facoltativo", "optional";
        unit: "Unità", "Unit";
        domain: "Dominio", "Domain";
        example: "Esempio", "Example";
        command: "Comando", "Command";
        reveal: "Mostra il testo", "Show text";
        conceal: "Nascondi il testo", "Hide text";
    }
```

### `fill`

`kosmos::labels::fill` · `crates/kosmos/src/labels.rs`

Riempie il segnaposto `{key}` di un modello: `fill(&l.timeline.show_more, "n", 3)`.

```rust
pub fn fill(template: &str, key: &str, value: impl std::fmt::Display) -> String {
```

### `InspectorLabels`

`kosmos::InspectorLabels` · `crates/kosmos/src/labels.rs`

`ParamInspector`, `ValueRow`, `Param`.

```rust
    InspectorLabels {
        choose: "Scegli…", "Choose…";
        /// Contiene `{min}` e `{max}`.
        not_a_number: "Non è un numero. Scrivi un valore da {min} a {max}.", "Not a number. Enter a value from {min} to {max}.";
    }
```

### `KeyboardLabels`

`kosmos::KeyboardLabels` · `crates/kosmos/src/labels.rs`

`SymbolKeyboard`: i tasti azione fissi (i simboli li dà l'app).

```rust
    KeyboardLabels {
        left: "Sposta il cursore a sinistra", "Move the cursor left";
        right: "Sposta il cursore a destra", "Move the cursor right";
        next: "Avanti", "Next";
        next_tip: "Passa al segnaposto successivo", "Go to the next placeholder";
        backspace: "Cancella", "Delete";
        submit: "Invio", "Enter";
        show: "Mostra la tastiera", "Show the keyboard";
        hide: "Nascondi la tastiera", "Hide the keyboard";
    }
```

### `Labels`

`kosmos::Labels` · `crates/kosmos/src/labels.rs`

Tutti i testi dei componenti e il formato dei numeri. Global di GPUI: se l'app non lo imposta vale l'italiano.

```rust
pub struct Labels {
    pub common: CommonLabels,
    pub shell: ShellLabels,
    pub keyboard: KeyboardLabels,
    pub touch_keyboard: TouchKeyboardLabels,
    pub notification: NotificationLabels,
    pub quick_toggle: QuickToggleLabels,
    pub master_detail: MasterDetailLabels,
    pub settings_form: SettingsFormLabels,
    pub settings_schema: SchemaLabels,
    pub board: BoardLabels,
    pub data_view: DataViewLabels,
    pub diff: DiffLabels,
    pub tool_grid: ToolGridLabels,
    pub tool_bar: ToolBarLabels,
    pub canvas_workspace: CanvasWorkspaceLabels,
    pub timeline: TimelineLabels,
    pub workbench: WorkbenchLabels,
    pub palette: PaletteLabels,
    pub panel: PanelLabels,
    pub field: FieldLabels,
    pub chat: ChatLabels,
    pub tags: TagLabels,
    pub navigation: NavigationLabels,
    pub touch: TouchLabels,
    pub input: InputLabels,
    pub media: MediaLabels,
    pub object_list: ObjectListLabels,
    pub chart: ChartLabels,
    pub inspector: InspectorLabels,
    pub transport: TransportLabels,
    pub variables: VariablesLabels,
    pub confirm: ConfirmLabels,
    pub calendar: CalLabels,
    pub tour: TourLabels,
    pub decimal: char,
}  // campi non pub omessi
    pub fn italian() -> Self {
    pub fn english() -> Self {
    // I testi correnti: quelli di [`set_labels`], altrimenti i default italiani (anche nei test senza `install`).
    pub fn get(cx: &App) -> &Labels {
    // Un numero già formattato con il punto (`format!("{v:.1}")`) nel separatore decimale corrente.
    pub fn decimal(&self, formatted: String) -> String {
```

### `MasterDetailLabels`

`kosmos::MasterDetailLabels` · `crates/kosmos/src/labels.rs`

```rust
    MasterDetailLabels {
        empty: "Nessun elemento", "No items";
        no_results_hint: "Prova con un'altra ricerca.", "Try another search.";
        select: "Seleziona un elemento", "Select an item";
        /// Nome accessibile di una cartella aperta; contiene `{title}` e `{n}` (voci contenute).
        folder_open: "{title}, aperta, elementi: {n}", "{title}, open, items: {n}";
        /// Come `folder_open`, per la cartella chiusa.
        folder_closed: "{title}, chiusa, elementi: {n}", "{title}, closed, items: {n}";
        list: "Elenco", "List";
    }
```

### `NotificationLabels`

`kosmos::NotificationLabels` · `crates/kosmos/src/labels.rs`

`touch::Notification`.

```rust
    NotificationLabels {
        expand: "Espandi la notifica", "Expand notification";
        collapse: "Comprimi la notifica", "Collapse notification";
        dismiss: "Ignora la notifica", "Dismiss notification";
        /// Contiene `{n}`.
        more: "Altre {n}", "{n} more";
    }
```

### `ObjectListLabels`

`kosmos::ObjectListLabels` · `crates/kosmos/src/labels.rs`

`ObjectRow` e `ObjectList`: tooltip dei bottoni e riga «aggiungi».

```rust
    ObjectListLabels {
        show: "Mostra", "Show";
        hide: "Nascondi", "Hide";
        more: "Altre azioni", "More actions";
        dismiss: "Annulla la modifica", "Discard the edit";
        add: "Aggiungi una riga", "Add a row";
    }
```

### `PaletteLabels`

`kosmos::PaletteLabels` · `crates/kosmos/src/labels.rs`

```rust
    PaletteLabels {
        placeholder: "Cerca un comando", "Search a command";
        empty: "Nessun comando corrisponde", "No matching command";
        hint_navigate: "naviga", "navigate";
        hint_run: "esegui", "run";
        hint_close: "chiudi", "close";
    }
```

### `PanelLabels`

`kosmos::PanelLabels` · `crates/kosmos/src/labels.rs`

```rust
    PanelLabels {
        detach: "Stacca in una finestra", "Detach into a window";
    }
```

### `QuickToggleLabels`

`kosmos::QuickToggleLabels` · `crates/kosmos/src/labels.rs`

`touch::QuickToggle`.

```rust
    QuickToggleLabels {
        on: "Acceso", "On";
        off: "Spento", "Off";
        unavailable: "Non disponibile", "Unavailable";
        /// Contiene `{name}`.
        details: "Dettagli di {name}", "{name} details";
    }
```

### `set_labels`

`kosmos::set_labels` · `crates/kosmos/src/labels.rs`

Sostituisce i testi dei componenti per tutto il processo. Da chiamare dopo `install`, prima di aprire la finestra; chiamata a caldo vale dal ridisegno successivo.

```rust
pub fn set_labels(labels: Labels, cx: &mut App) {
```

### `ShellLabels`

`kosmos::ShellLabels` · `crates/kosmos/src/labels.rs`

`AppShell`: scorciatoie mostrate accanto a ricerca e frecce.

```rust
    ShellLabels {
        palette_shortcut: "Ctrl K", "Ctrl K";
        back_shortcut: "Alt ←", "Alt ←";
        forward_shortcut: "Alt →", "Alt →";
        theme_to_light: "Passa al tema chiaro", "Switch to light theme";
        theme_to_dark: "Passa al tema scuro", "Switch to dark theme";
    }
```

### `TimelineLabels`

`kosmos::TimelineLabels` · `crates/kosmos/src/labels.rs`

```rust
    TimelineLabels {
        now: "Adesso", "Now";
        /// Stato vuoto quando nessun giorno ha voci.
        empty: "Niente in programma", "Nothing scheduled";
        show_more_one: "Mostra altro (1 giorno)", "Show more (1 day)";
        /// Contiene `{n}`.
        show_more: "Mostra altro ({n} giorni)", "Show more ({n} days)";
        /// Legenda delle corsie orarie: tratto, pallino pieno, pallino vuoto.
        lane_on: "Attivo", "Active";
        lane_start: "Inizio", "Start";
        lane_end: "Fine", "End";
    }
```

### `ToolGridLabels`

`kosmos::ToolGridLabels` · `crates/kosmos/src/labels.rs`

`ToolGrid` (launcher): lessico neutro, l'app mette il suo («strumento», «servizio», «modello»…).

```rust
    ToolGridLabels {
        search: "Cerca", "Search";
        all: "Tutti", "All";
        recent: "Recenti", "Recent";
        recent_hint: "usati negli ultimi giorni", "used in the last few days";
        favorites: "Preferiti", "Favorites";
        favorites_hint: "tocca la stella su una card per aggiungere", "tap the star on a card to add";
        results: "Risultati", "Results";
        favorites_empty: "Tocca una stella per aggiungere", "Tap a star to add";
        add_more: "Aggiungi un altro elemento", "Add another item";
        empty_category: "Nessun elemento in questa categoria", "No items in this category";
        /// Contiene `{q}`.
        no_results_for: "Nessun risultato per «{q}»", "No results for “{q}”";
        no_results_hint: "Prova con meno lettere, un altro nome o un'altra categoria.", "Try fewer letters, another name or another category.";
        clear: "Azzera ricerca e filtri", "Clear search and filters";
    }
```

### `TouchKeyboardLabels`

`kosmos::TouchKeyboardLabels` · `crates/kosmos/src/labels.rs`

`touch::keyboard`: nomi e facce dei tasti di servizio.

```rust
    TouchKeyboardLabels {
        shift: "Maiuscole", "Shift";
        caps_lock: "Blocco maiuscole", "Caps lock";
        space: "Spazio", "Space";
        symbols_key: "?123", "?123";
        symbols: "Numeri e simboli", "Numbers and symbols";
        more_symbols_key: "=\\<", "=\\<";
        more_symbols: "Altri simboli", "More symbols";
        letters_key: "ABC", "ABC";
        letters: "Lettere", "Letters";
        language: "Cambia lingua", "Switch language";
        /// Contiene `{c}`: la lettera.
        alternates: "Varianti di {c}", "Variants of {c}";
    }
```

### `TouchLabels`

`kosmos::TouchLabels` · `crates/kosmos/src/labels.rs`

Contenitori da tocco (`touch::`): nomi dei controlli equivalenti ai gesti.

```rust
    TouchLabels {
        expand: "Espandi", "Expand";
        collapse: "Riduci", "Collapse";
        row_actions: "Mostra le azioni", "Show actions";
        hide_row_actions: "Nascondi le azioni", "Hide actions";
        refresh: "Aggiorna", "Refresh";
        /// `ImageViewer` ingrandita. Contiene `{name}` e `{n}` (percentuale).
        zoomed: "{name}, ingrandimento {n}%", "{name}, zoom {n}%";
    }
```

### `TransportLabels`

`kosmos::TransportLabels` · `crates/kosmos/src/labels.rs`

```rust
    TransportLabels {
        play: "Riproduci", "Play";
        pause: "Pausa", "Pause";
        reset: "Azzera", "Reset";
        step_back: "Passo indietro", "Step back";
        step_forward: "Passo avanti", "Step forward";
        /// Simbolo del tempo nel lettore: «t = 1,2 s».
        time_symbol: "t", "t";
    }
```

### `VariablesLabels`

`kosmos::VariablesLabels` · `crates/kosmos/src/labels.rs`

```rust
    VariablesLabels {
        name: "Nome", "Name";
        value: "Valore", "Value";
        kind: "Tipo", "Type";
        dim: "Dimensioni", "Size";
        filter: "Filtra variabili", "Filter variables";
    }
```

### `WorkbenchLabels`

`kosmos::WorkbenchLabels` · `crates/kosmos/src/labels.rs`

`Workbench`: barra, pannelli, guida e stato vuoto.

```rust
    WorkbenchLabels {
        guide: "Come si usa", "How to use";
        guide_collapse: "Comprimi la guida", "Collapse the guide";
        guide_what: "Cosa fa", "What it does";
        guide_when: "Quando usarlo", "When to use it";
        guide_example: "Esempio guidato", "Worked example";
        guide_try: "Prova con questo", "Try this";
        guide_limits: "Limiti", "Limits";
        params: "Parametri", "Parameters";
        params_show: "Mostra i parametri", "Show parameters";
        params_collapse: "Comprimi i parametri", "Collapse parameters";
        /// Pulsante della striscia dei campi ridotti (`InspectorPlacement::Top`).
        params_edit: "Modifica", "Edit";
        console: "Console", "Console";
        console_show: "Mostra console", "Show console";
        console_hide: "Nascondi console", "Hide console";
        explain: "Spiega", "Explain";
        explanation: "Spiegazione", "Explanation";
        empty_hint: "Premi il pulsante principale per calcolare.", "Press the main button to run.";
        run: "Esegui", "Run";
        run_shortcut: "Ctrl ↵", "Ctrl ↵";
        tab_plot: "Grafico", "Plot";
        tab_table: "Tabella", "Table";
        tab_steps: "Passaggi", "Steps";
        tab_result: "Risultato", "Result";
        step_verified: "verificato", "verified";
        step_unverified: "non verificato", "unverified";
    }
```
