//! Testi che i componenti mostrano da soli (K-17 di ui-v2): nessun componente scrive un testo per l'utente nel
//! proprio codice, lo legge da [`Labels::get`]. L'app li sostituisce in blocco con [`set_labels`] (un'altra lingua,
//! un altro lessico) o uno per uno partendo da [`Labels::italian`]; i setter per istanza dei componenti vincono
//! sul global. Il test `tests/it/labels_guard.rs` vieta i testi cablati fuori da questo file.
//!
//! I modelli con segnaposto (`{n}`, `{q}`…) si riempiono con [`fill`].

use gpui_kit::gpui::{App, Global, SharedString};
use std::sync::LazyLock;

use crate::modules::{CalLabels, SchemaLabels, TourLabels};

/// Un gruppo di testi con i default italiano e inglese affiancati.
macro_rules! labels {
    ($(#[$m:meta])* $name:ident { $($(#[$fm:meta])* $f:ident: $it:literal, $en:literal;)* }) => {
        $(#[$m])*
        #[derive(Clone, Debug, PartialEq)]
        pub struct $name { $($(#[$fm])* pub $f: SharedString,)* }
        impl $name {
            pub fn italian() -> Self { Self { $($f: SharedString::from($it),)* } }
            pub fn english() -> Self { Self { $($f: SharedString::from($en),)* } }
        }
    };
}

labels! {
    /// Testi condivisi da più componenti.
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
}

labels! {
    /// `SymbolKeyboard`: i tasti azione fissi (i simboli li dà l'app).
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
}

labels! {
    /// `AppShell`: scorciatoie mostrate accanto a ricerca e frecce.
    ShellLabels {
        palette_shortcut: "Ctrl K", "Ctrl K";
        back_shortcut: "Alt ←", "Alt ←";
        forward_shortcut: "Alt →", "Alt →";
        theme_to_light: "Passa al tema chiaro", "Switch to light theme";
        theme_to_dark: "Passa al tema scuro", "Switch to dark theme";
    }
}

labels! {
    /// `ToolBar`: tooltip del pulsante «altro» e della freccia di una famiglia.
    ToolBarLabels {
        more: "Altri strumenti", "More tools";
        /// Contiene `{group}`: «Altri strumenti: Analisi».
        group_more: "Altri strumenti: {group}", "More tools: {group}";
    }
}

labels! {
    /// `CanvasWorkspace`: tooltip del pulsante che chiude il cassetto.
    CanvasWorkspaceLabels {
        close_panel: "Chiudi il pannello", "Close the panel";
    }
}

labels! {
    /// Bacheca a colonne.
    BoardLabels {
        empty: "Nessun elemento", "No items";
    }
}

labels! {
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
}

labels! {
    /// Controlli di `SettingsForm` (lista modificabile).
    SettingsFormLabels {
        add: "Aggiungi", "Add";
        remove: "Rimuovi", "Remove";
    }
}

labels! {
    /// `DiffView`: intestazione di ogni blocco (contiene `{n}`) e nome accessibile dell'elenco.
    DiffLabels {
        title: "Modifiche", "Changes";
        from_line: "Dalla riga {n}", "From line {n}";
    }
}

labels! {
    DataViewLabels {
        empty: "Nessun dato", "No data";
        no_results_hint: "Cambia la ricerca o togli un filtro.", "Change the search or remove a filter.";
    }
}

labels! {
    /// `ToolGrid` (launcher): lessico neutro, l'app mette il suo («strumento», «servizio», «modello»…).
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
}

labels! {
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
}

labels! {
    /// `Workbench`: barra, pannelli, guida e stato vuoto.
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
}

labels! {
    PaletteLabels {
        placeholder: "Cerca un comando", "Search a command";
        empty: "Nessun comando corrisponde", "No matching command";
        hint_navigate: "naviga", "navigate";
        hint_run: "esegui", "run";
        hint_close: "chiudi", "close";
    }
}

labels! {
    PanelLabels {
        detach: "Stacca in una finestra", "Detach into a window";
    }
}

labels! {
    /// `Field` e `FieldInfo`.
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
}

labels! {
    /// `Pagination`, `Stepper` e `Stages`.
    NavigationLabels {
        prev_page: "Pagina precedente", "Previous page";
        next_page: "Pagina successiva", "Next page";
        /// Contiene `{n}`.
        page: "Pagina {n}", "Page {n}";
        /// Contiene `{n}` e `{label}`: etichetta accessibile di un passo.
        step: "Passo {n}: {label}", "Step {n}: {label}";
        /// Etichetta della tappa in cui ci si trova (misurata).
        stage_measured: "misurato", "measured";
        /// Etichetta della tappa voluta.
        stage_desired: "voluto", "desired";
    }
}

labels! {
    /// `DatePicker`, `Combobox` e `NumberInput`.
    InputLabels {
        increase: "Aumenta", "Increase";
        decrease: "Diminuisci", "Decrease";
        choose_date: "Scegli una data", "Choose a date";
        choose_option: "Scegli…", "Choose…";
        previous_month: "Mese precedente", "Previous month";
        next_month: "Mese successivo", "Next month";
    }
}

labels! {
    /// `Picture` e `DropZone`.
    MediaLabels {
        image_failed: "Immagine non disponibile", "Image unavailable";
        drop_hint: "Trascina qui i file", "Drop files here";
        /// Con file trascinati sopra la zona.
        drop_release: "Rilascia qui i file", "Release files here";
        /// Prima di `drop_browse` nella riga dell'alternativa da tastiera.
        drop_or: "oppure", "or";
        /// L'azione, scritta come un link.
        drop_browse: "sfoglia", "browse";
        /// Il tasto che la attiva da tastiera.
        drop_key: "Invio", "Enter";
    }
}

labels! {
    /// `ChatPanel` e `SideDock`.
    ChatLabels {
        watching: "Sta guardando:", "Looking at:";
        close_dock: "Chiudi il pannello", "Close the panel";
        resize_dock: "Trascina per la larghezza", "Drag to resize";
    }
}

labels! {
    /// `TagField`.
    TagLabels {
        placeholder: "Aggiungi un tag", "Add a tag";
        remove: "Rimuovi il tag", "Remove the tag";
        create: "Crea il tag", "Create tag";
    }
}

labels! {
    /// `ObjectRow` e `ObjectList`: tooltip dei bottoni e riga «aggiungi».
    ObjectListLabels {
        show: "Mostra", "Show";
        hide: "Nascondi", "Hide";
        more: "Altre azioni", "More actions";
        dismiss: "Annulla la modifica", "Discard the edit";
        add: "Aggiungi una riga", "Add a row";
    }
}

labels! {
    /// Schede al passaggio e legende dei grafici.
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
}

labels! {
    /// `ParamInspector`, `ValueRow`, `Param`.
    InspectorLabels {
        choose: "Scegli…", "Choose…";
        /// Contiene `{min}` e `{max}`.
        not_a_number: "Non è un numero. Scrivi un valore da {min} a {max}.", "Not a number. Enter a value from {min} to {max}.";
    }
}

labels! {
    TransportLabels {
        play: "Riproduci", "Play";
        pause: "Pausa", "Pause";
        reset: "Azzera", "Reset";
        step_back: "Passo indietro", "Step back";
        step_forward: "Passo avanti", "Step forward";
        /// Simbolo del tempo nel lettore: «t = 1,2 s».
        time_symbol: "t", "t";
    }
}

labels! {
    VariablesLabels {
        name: "Nome", "Name";
        value: "Valore", "Value";
        kind: "Tipo", "Type";
        dim: "Dimensioni", "Size";
        filter: "Filtra variabili", "Filter variables";
    }
}

labels! {
    /// Default di `Confirm` e `open_confirm` (i setter per istanza vincono).
    ConfirmLabels {
        details: "Cosa succede:", "What happens:";
    }
}

labels! {
    /// Contenitori da tocco (`touch::`): nomi dei controlli equivalenti ai gesti.
    TouchLabels {
        expand: "Espandi", "Expand";
        collapse: "Riduci", "Collapse";
        row_actions: "Mostra le azioni", "Show actions";
        hide_row_actions: "Nascondi le azioni", "Hide actions";
        refresh: "Aggiorna", "Refresh";
        /// `ImageViewer` ingrandita. Contiene `{name}` e `{n}` (percentuale).
        zoomed: "{name}, ingrandimento {n}%", "{name}, zoom {n}%";
    }
}

labels! {
    /// `touch::keyboard`: nomi e facce dei tasti di servizio.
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
}

labels! {
    /// `touch::Notification`.
    NotificationLabels {
        expand: "Espandi la notifica", "Expand notification";
        collapse: "Comprimi la notifica", "Collapse notification";
        dismiss: "Ignora la notifica", "Dismiss notification";
        /// Contiene `{n}`.
        more: "Altre {n}", "{n} more";
    }
}

labels! {
    /// `touch::QuickToggle`.
    QuickToggleLabels {
        on: "Acceso", "On";
        off: "Spento", "Off";
        unavailable: "Non disponibile", "Unavailable";
        /// Contiene `{name}`.
        details: "Dettagli di {name}", "{name} details";
    }
}

/// Tutti i testi dei componenti e il formato dei numeri. Global di GPUI: se l'app non lo imposta vale l'italiano.
#[derive(Clone, Debug, PartialEq)]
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
    /// Default di `Calendar` e dei mesi/giorni di `CalendarHeatmap`.
    pub calendar: CalLabels,
    /// Default di `Tour` e `TourCard`.
    pub tour: TourLabels,
    /// Separatore decimale dei numeri che i componenti formattano da soli (assi, schede, tile, lettore).
    pub decimal: char,
}

static ITALIAN: LazyLock<Labels> = LazyLock::new(Labels::italian);

impl Global for Labels {}

impl Labels {
    pub fn italian() -> Self {
        Self {
            common: CommonLabels::italian(),
            shell: ShellLabels::italian(),
            keyboard: KeyboardLabels::italian(),
            touch_keyboard: TouchKeyboardLabels::italian(),
            notification: NotificationLabels::italian(),
            quick_toggle: QuickToggleLabels::italian(),
            master_detail: MasterDetailLabels::italian(),
            settings_form: SettingsFormLabels::italian(),
            settings_schema: SchemaLabels::italian(),
            board: BoardLabels::italian(),
            data_view: DataViewLabels::italian(),
            diff: DiffLabels::italian(),
            tool_grid: ToolGridLabels::italian(),
            tool_bar: ToolBarLabels::italian(),
            canvas_workspace: CanvasWorkspaceLabels::italian(),
            timeline: TimelineLabels::italian(),
            workbench: WorkbenchLabels::italian(),
            palette: PaletteLabels::italian(),
            panel: PanelLabels::italian(),
            field: FieldLabels::italian(),
            chat: ChatLabels::italian(),
            tags: TagLabels::italian(),
            navigation: NavigationLabels::italian(),
            touch: TouchLabels::italian(),
            input: InputLabels::italian(),
            media: MediaLabels::italian(),
            object_list: ObjectListLabels::italian(),
            chart: ChartLabels::italian(),
            inspector: InspectorLabels::italian(),
            transport: TransportLabels::italian(),
            variables: VariablesLabels::italian(),
            confirm: ConfirmLabels::italian(),
            calendar: CalLabels::italian(),
            tour: TourLabels::italian(),
            decimal: ',',
        }
    }

    pub fn english() -> Self {
        Self {
            common: CommonLabels::english(),
            shell: ShellLabels::english(),
            keyboard: KeyboardLabels::english(),
            touch_keyboard: TouchKeyboardLabels::english(),
            notification: NotificationLabels::english(),
            quick_toggle: QuickToggleLabels::english(),
            master_detail: MasterDetailLabels::english(),
            settings_form: SettingsFormLabels::english(),
            settings_schema: SchemaLabels::english(),
            board: BoardLabels::english(),
            data_view: DataViewLabels::english(),
            diff: DiffLabels::english(),
            tool_grid: ToolGridLabels::english(),
            tool_bar: ToolBarLabels::english(),
            canvas_workspace: CanvasWorkspaceLabels::english(),
            timeline: TimelineLabels::english(),
            workbench: WorkbenchLabels::english(),
            palette: PaletteLabels::english(),
            panel: PanelLabels::english(),
            field: FieldLabels::english(),
            chat: ChatLabels::english(),
            tags: TagLabels::english(),
            navigation: NavigationLabels::english(),
            touch: TouchLabels::english(),
            input: InputLabels::english(),
            media: MediaLabels::english(),
            object_list: ObjectListLabels::english(),
            chart: ChartLabels::english(),
            inspector: InspectorLabels::english(),
            transport: TransportLabels::english(),
            variables: VariablesLabels::english(),
            confirm: ConfirmLabels::english(),
            calendar: CalLabels::english(),
            tour: TourLabels::english(),
            decimal: '.',
        }
    }

    /// I testi correnti: quelli di [`set_labels`], altrimenti i default italiani (anche nei test senza `install`).
    pub fn get(cx: &App) -> &Labels {
        cx.try_global::<Labels>().unwrap_or(&ITALIAN)
    }

    /// Un numero già formattato con il punto (`format!("{v:.1}")`) nel separatore decimale corrente.
    pub fn decimal(&self, formatted: String) -> String {
        if self.decimal == '.' { formatted } else { formatted.replace('.', self.decimal.encode_utf8(&mut [0; 4])) }
    }
}

/// Sostituisce i testi dei componenti per tutto il processo. Da chiamare dopo `install`, prima di aprire la finestra;
/// chiamata a caldo vale dal ridisegno successivo.
pub fn set_labels(labels: Labels, cx: &mut App) {
    cx.set_global(labels);
}

/// Riempie il segnaposto `{key}` di un modello: `fill(&l.timeline.show_more, "n", 3)`.
pub fn fill(template: &str, key: &str, value: impl std::fmt::Display) -> String {
    template.replace(&format!("{{{key}}}"), &value.to_string())
}

/// Nomi delle lingue nella lingua stessa (barra spaziatrice della tastiera a schermo): non si traducono, quindi non stanno in [`Labels`].
pub(crate) const LANGUAGE_ITALIAN: &str = "Italiano";
pub(crate) const LANGUAGE_ENGLISH: &str = "English";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_replaces_only_the_named_placeholder() {
        assert_eq!(fill("Mostra altro ({n} giorni)", "n", 3), "Mostra altro (3 giorni)");
        assert_eq!(fill(&fill("{a} di {b}", "a", 2), "b", 9), "2 di 9");
        assert_eq!(fill("senza segnaposto", "n", 1), "senza segnaposto");
    }

    #[test]
    fn decimal_follows_the_language() {
        assert_eq!(Labels::italian().decimal(format!("{:.2}", 0.25)), "0,25");
        assert_eq!(Labels::english().decimal(format!("{:.2}", 0.25)), "0.25");
    }

    /// Le due lingue hanno gli stessi segnaposto: un modello tradotto senza `{n}` perderebbe il dato.
    #[test]
    fn both_languages_keep_the_placeholders() {
        let (it, en) = (Labels::italian(), Labels::english());
        let pairs = [
            (&it.common.count_of, &en.common.count_of, vec!["{a}", "{b}"]),
            (&it.tool_grid.no_results_for, &en.tool_grid.no_results_for, vec!["{q}"]),
            (&it.timeline.show_more, &en.timeline.show_more, vec!["{n}"]),
            (&it.inspector.not_a_number, &en.inspector.not_a_number, vec!["{min}", "{max}"]),
            (&it.navigation.page, &en.navigation.page, vec!["{n}"]),
            (&it.navigation.step, &en.navigation.step, vec!["{n}", "{label}"]),
            (&it.calendar.more, &en.calendar.more, vec!["{n}"]),
            (&it.calendar.week_number, &en.calendar.week_number, vec!["{n}"]),
        ];
        for (a, b, keys) in pairs {
            for k in keys {
                assert!(a.contains(k) && b.contains(k), "manca {k} in «{a}» o «{b}»");
            }
        }
    }

    #[test]
    fn languages_differ_where_words_differ() {
        assert_ne!(Labels::italian(), Labels::english());
        assert_ne!(Labels::italian().calendar.months, Labels::english().calendar.months);
    }
}
