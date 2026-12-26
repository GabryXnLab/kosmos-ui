//! Elenco a cricchetto della guardia dell'interazione (CONTRATTI §C3, P-04a): per file, quante volte compaiono
//! `.on_click(`, `.hover(`, `.cursor_pointer(`, `tab_index`, `.role(`, `aria_` fuori dal nucleo `components/interact/`.
//! Un numero che sale o scende fa fallire `interaction_ratchet`: chi porta un controllo sul nucleo abbassa qui la sua
//! riga, chi ne aggiunge sbaglia (usa `interact::Control`). Va a zero con P-04b e P-04c, salvo le eccezioni di §C3.
//! Le chiamate ai metodi omonimi dei componenti (`Button::on_click`) non sono siti: la riga porta `// componente: <Tipo>` con un tipo pub di Kosmos (verificato da `declared_component`) e la guardia non la conta. Contati anche `.on_mouse_down(`, `.on_mouse_up(`, `.on_key_down(` (P-19).
//! File assenti: 0.

pub const RATCHET: &[(&str, u32)] = &[
    ("touch/image_viewer/view.rs", 1), // non-controllo §C3: frecce, + e - del visore (il controllo è un Control)
    ("components/symbol_keyboard/view.rs", 6), // eccezione §C3: tasti, schede e «Chiudi» agiscono alla pressione con prevent_default per non togliere il focus al campo che sta scrivendo; non sono tab stop (decine di tasti); + tasti alla pressione
    ("touch/home/lock_clock.rs", 2), // non è un controllo: ruolo e valore per annunciare l'ora intera invece dei glifi separati
    ("touch/home/pin_pad.rs", 1), // il tasto passa da `Control`; prevent_default col mouse: il tasto premuto non prende il fuoco (non resta nell'ispettore)
    ("touch/home/round_button.rs", 1), // il tasto passa da `Control`, che non annuncia lo stato di un interruttore: `aria_toggled`
    ("touch/keyboard/view.rs", 2), // il tasto passa da `Control`; pressione lunga e prevent_default col mouse (il dito passa da view/finger_input.rs)
    ("touch/keyboard/view/popup.rs", 1), // prevent_default sulle varianti: non ruba il focus al campo
    ("components/cell_grid.rs", 2), // eccezione §C3: la griglia è una sola fermata di Tab; clic sulle celle e tasti (frecce, Invio, F2, Esc) li gestisce il contenitore, le celle non sono controlli separati
    ("components/tag_field.rs", 2), // eccezione §C3: voci del menu dei suggerimenti, guidate dalla tastiera del contenitore (frecce, Invio dal campo) senza prendere il focus al campo; + voci del menu dei suggerimenti con mouse_down senza prendere il focus al campo
    ("components/tree/render.rs", 6), // eccezione §C3: riga e chevron dell'albero (tastiera di contenitore con un solo tab stop, trascinamento, clic con modificatori); + tastiera di contenitore e clic con modificatori
    ("data/rows.rs", 4), // eccezione §C3: la riga (virtualizzata, `decorate` riceve un Div; selezione con modificatori e doppio clic); l'intestazione ordinabile è un Control; + menu contestuale col tasto destro e stop_propagation
    ("modules/calendar/week.rs", 5), // eccezione §C3: la scheda dell'evento (selezione, trascinamento e ridimensionamento con mouse_down proprio); + selezione, trascinamento e ridimensionamento con mouse proprio
    ("modules/workbench/fold.rs", 2), // eccezione §C3: la striscia dei campi è una scorciatoia mouse del Button «Modifica» che contiene (la tastiera è del Button)
    ("panels/menu.rs", 1), // eccezione §C3: voci di PopupMenu (gpui-component gestisce focus, frecce e Invio); l'innesco è un Control
    ("panels/menu_entries.rs", 2), // eccezione §C3: voci di PopupMenu (gpui-component)
    ("panels/popover.rs", 2), // eccezione §C3: ruolo `Dialog` del contenitore del popover (non è attivabile); + il div del trigger fa il toggle col mouse: il Control interno è il raggiungibile
    ("plot/chart/net/view.rs", 3), // eccezione §C3: il grafico a rete è un canvas con pan, zoom e trascinamento; + pan e trascinamento del canvas
    ("components/check_list.rs", 1), // non-controllo §C3: solo stop_propagation sulla casella
    ("components/date_picker.rs", 1), // non-controllo §C3: frecce e Invio del calendario aperto: tastiera di contenitore
    ("components/object_list/row.rs", 4), // non-controllo §C3: solo stop_propagation (innocui)
    ("components/output_list.rs", 1), // non-controllo §C3: solo stop_propagation sull'azione della riga
    ("components/pagination.rs", 1), // non-controllo §C3: frecce fra le pagine: roving del gruppo (P-05)
    ("components/radio.rs", 1), // non-controllo §C3: frecce del gruppo: roving (P-05)
    ("components/stepper.rs", 1), // non-controllo §C3: frecce del campo numerico
    ("components/tool_bar/render.rs", 1), // non-controllo §C3: PopupMenuItem di gpui-component: non è un componente Kosmos
    ("math_edit/field_view.rs", 3), // non-controllo §C3: campo matematico: tastiera, puntatore e selezione sono del campo (IME e caret propri)
    ("modules/calendar/mod.rs", 1), // non-controllo §C3: tastiera di selezione del calendario (contenitore con un solo tab stop)
    ("modules/master_detail_columns.rs", 2), // non-controllo §C3: solo stop_propagation sullo slot delle azioni di riga (le azioni sono Button dell'app)
    ("modules/master_detail_list.rs", 2), // non-controllo §C3: frecce della lista (tastiera di contenitore) e tasto destro che seleziona la riga prima del menu
    ("modules/shell.rs", 2), // non-controllo §C3: pulsanti di navigazione del mouse (Indietro/Avanti), non attivano controlli
    ("modules/three_pane_resize.rs", 1), // non-controllo §C3: fine del trascinamento del divisore (tastiera sul Control del divisore)
    ("modules/tool_grid/cards.rs", 1), // non-controllo §C3: stop_propagation sul pulsante stella della scheda
    ("modules/tool_grid/mod.rs", 1), // non-controllo §C3: frecce della griglia: tastiera di contenitore
    ("modules/tour/view.rs", 1), // non-controllo §C3: Esc/frecce del tour: tastiera del contenitore
    ("modules/workbench/render.rs", 1), // non-controllo §C3: scorciatoie del banco: tastiera di contenitore
    ("overlays/fullscreen.rs", 1), // non-controllo §C3: Esc dell'overlay a schermo intero
    ("overlays/palette.rs", 3), // non-controllo §C3: tastiera della palette e stop_propagation sul pannello
    ("panels/context_menu.rs", 1), // non-controllo §C3: innesco del menu contestuale col tasto destro (non esiste un equivalente da tastiera nel nucleo)
    ("panels/floating.rs", 1), // non-controllo §C3: la barra del titolo trascina il pannello: puntatore, non attivazione
    ("panels/split.rs", 2), // non-controllo §C3: fine del trascinamento del divisore, in px e a rapporto (il divisore è già un controllo con tastiera)
    ("plot/render.rs", 2), // non-controllo §C3: trascinamento dell'intervallo sul grafico
];
