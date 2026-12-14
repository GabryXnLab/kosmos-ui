# Ricetta: corrispondenze Riftgate `ds::X` → Kosmos (per K7.1c)

**Quando**: portando le schermate di Riftgate desktop-native (`src/ds/`) sul tema `riftgate_mono`. Solo i pezzi confrontati in K7.1b;
gli altri (`button`, `icon_button`, `card`, `pill`…) hanno già l'equivalente diretto del catalogo.

| Riftgate `ds::X` | Kosmos | Note di passaggio |
|---|---|---|
| `theme::apply(dark, cx)` + `Palette` | `kosmos::install_tokens(presets::riftgate_mono(), dark, cx)` dopo `theme::apply` | Riftgate imposta da sé il tema di gpui-component: `install_tokens` mette solo il global `Kosmos` (che i componenti leggono) e `set_dark` non risincronizza gpui-component. Non usare `install` |
| `ds::icon("search", color)` (nome Lucide, `assets/icons/search.svg`) | `icon(IconSource::lucide("search")).color(c)`; nei componenti `.icon(IconSource::lucide("search"))` | un `IconName` resta valido; `IconSource::from("icons/x.svg")` per un percorso intero |
| `switch` 34×20, `progress` 3 px (fill `fg`), `kbd` su `bg`, `skeleton` statico r 5, `button` Danger a contorno, MEDIUM, bordo Secondary `line_strong` | già nel preset: `Theme::controls` di `riftgate_mono()` (`Switch`, `ProgressBar`, `Kbd`, `Skeleton`, `Button`) | niente da fare nelle chiamate; i valori sono in `presets/mono.rs` |
| `menu::MenuItem::new(icon, label)` `.shortcut .danger .disabled(motivo) .on_click` | `MenuItemSpec::new(label).icon(IconName) .shortcut .danger .disabled(motivo) .on_click` | l'icona è `IconName` o `IconSource::lucide("trash")` (K7.1f); `.into()` per ottenere la `MenuEntry` |
| `menu::Entry::{Item, Separator}` | `MenuEntry::{Item, Separator}` | `Entry::Item(i)` → `i.into()` |
| `menu::ordered(entries)` | `ordered_entries(entries)` | stessa regola: distruttive per ultime dopo un separatore; in più elimina separatori doppi |
| `menu::menu(entries, palette)` (per `.context_menu`) | `context_menu(el, menu_from_entries(entries))` | niente palette: i colori vengono dal tema |
| `menu::dropdown(trigger, entries, palette)` | `menu_dropdown(trigger, nome, Anchor::TopRight, menu_from_entries(entries))` | l'innesco resta il pulsante dell'app (`MenuTrigger::bare`) |
| `menu::MenuTrigger` | `MenuTrigger::bare(stateful_div)` oppure `menu_button(id, IconName \| "Testo", build)` | |
| `select::select(&state, placeholder, enabled)` | `select(&state, placeholder, enabled)` | stato: `select_state(etichette, Some(i), window, cx)`; `SelectEvent`, `SearchableVec` riesportati |
| `tour::tour_card(view, overlay, notice, back, next, close, p)` | `TourCard::new(id, guida, titolo_passo, testo).step(pos, tot) .highlight(icona, etichetta) .intro(audience) .notice(..) .overlay(b) .on_back/.on_next/.on_close` | `can_back` = chiamare `.on_back` solo se c'è un passo prima; «Fine» all'ultimo passo da `step(tot, tot)`; `audience` va in `.intro` (si vede solo al passo 1) |
| `tour::help_button(id, p)` | `IconButton::new(id, IconName::..).tooltip("Come funziona (guida)")` con un'icona di aiuto | nessun componente nuovo |
| `qr::qr_code(cells, runs, module)` | `QrCode::new(cells).module(px(m))` | i tratti si calcolano da soli (`QrCode::runs`); `theme::qr_colors` → `tokens::qr_colors` |
| `blocked_state::blocked_state(title, reason, todo, p)` | `EmptyState::new(title).icon(IconName::Lock).detail(reason).hint(todo)` | |
| `search::search(&state, p, cx)` | `Field::new(&state).icon(IconName::Search).clearable(true)` | |
| `toast::push_toast(w, cx, status, title, detail)` | `toast(Toast::new(title).detail(..).tone(Tone), window, cx)` | già uguale: `Err` non scade da solo; serve `overlays::root` |
| `table::{Table, Column, Selection, Sort}` | `DataTable::new(cols, source, w, cx).rows(RowOptions::new()…)`, `Selection`, `Column::…grow()` | `Table.keys` → `TableSource::key(row)` (default = riga); `cell(key, col)` → `TableSource::cell(riga, col)`; `selection`/`on_select` → `DataTable::selection()`, `select_key`, `set_selection`, eventi `SelectionChanged` e `DataTableEvent::Selected(chiave primaria)`; `on_sort`/`sort` li gestisce la tabella (asc/desc a due stati dal token `table_sort_two_state` di `riftgate_mono`; negli altri preset il giro torna all'ordine dell'app); `on_primary` → `RowOptions::on_primary`; `menu: Fn(key)->Vec<Entry>` → `RowOptions::menu(\|key, &Selection\| Vec<MenuEntry>)` (calcolato all'apertura, con la selezione di quel momento); `actions` → `RowOptions::actions`; `decorate_row` → `RowOptions::decorate`; `Background{id,menu,decorate}` → `RowBackground::new(id, menu).decorate(f)`. `Column{title,width,sortable,grow}` → `Column::text(t).width(px).grow().sortable(false)`. Cella con icona + nome in grassetto: `TableSource::element(riga, col)` (il valore di ordinamento resta `cell`). Aggiornare la sorgente tenendo la selezione: `DataTable::set_source_keep_selection`; impostarla dall'app: `set_selection(Selection::of(chiavi, primaria))`. Margine esterno di 14 px: token `table_outer_pad_x` di `riftgate_mono`. Misure dal preset (`table_header_h` 32, `table_pad_x`/`table_gap` 10, `table_head_text` 11.5, riga `shape.row_h`). Non coperto: ordinamento calcolato dall'app (la tabella ordina con `sort_order` sulla sorgente) |


## Portabilità con `riftgate_mono` (K7.1e)

Confronto riga per riga di `ds/<x>.rs` con il componente Kosmos; ogni differenza di misura, raggio, livello, peso o testo è un campo di `Controls`
(valori Riftgate in `presets/mono.rs`, test `controls_k71e_match_each_app`).

| Riftgate | Kosmos | Portabile | Note |
|---|---|---|---|
| `button` / `Variant` | `Button` | sì | testo ereditato, bordo solo se c'è contorno, Ghost fermo in hover, nessuna attenuazione alla pressione. Non coperto: l'hover di Kosmos è una transizione animata (`motion.fast`), in Riftgate è istantaneo; `wrapping`/`button_disabled` con tooltip non esistono (usa `.disabled(true)` e un tooltip a parte) |
| `icon_button` | `IconButton` | sì | 28 px, raggio `r_sm`. Non coperto: `.active(true)` in Kosmos non esiste in Riftgate (non lo si usa); l'icona è nel `Shape::icon` (16, come Riftgate) |
| `badge` | `Pill` | sì | h 20, px 7, raggio `r_xs`, bordo `line`, testo 11,5; `Pill::mono(true)` per i livelli `L0`-`L4`. Non coperto: i toni di Kosmos hanno fondo tinto, Riftgate usa solo il neutro |
| `segmented` | `Segmented` | sì | fondo `bg`, voce attiva `primary` piena, hover con fondo, peso normale, 22 px |
| `empty_state` | `EmptyState` | sì | tile 40 con bordo, titolo 14 medio, dettaglio `fg3` (`note_ink`, P-15). Non coperto: il `blocked_state` di Riftgate ha il dettaglio in `fg2`, qui `fg3` (la riga `.hint` resta `fg3`); larghezza massima 424 contro 340/380/420 |
| `error_state` | `ErrorState` | sì | tile neutro, dettaglio in riquadro mono, icona a cerchio dal preset (`error_icon`; `.icon(..)` per un'altra, K7.1f). Non coperto: il «Riprova» è dell'app (`.action(Button..)`) |
| `blocked_state` | `EmptyState` `.icon(Lock).detail().hint()` | sì | |
| `field` | `Field` | no (in parte) | fondo `bg`, px 10 sì; l'etichetta sopra, il suggerimento, gli errori a pallino e `field_area` non sono di `Field`: restano un composto dell'app |
| `search` | `Field` `.icon().clearable(true)` | sì | «x» di 20 px; raggio della «x» 8 invece di 6 |
| `row` | `ListRow` | no | contenuto diverso: valore, chevron, bordo inferiore, danger, motivo di disabilitazione; `ListRow` è un elemento arrotondato con selezione |
| `section_label` | `SectionHeader::eyebrow` | no | `section_label` è un'etichetta sola, `SectionHeader` ha titolo e azione; solo la dimensione dell'occhiello (10,5) è un token |
| `page_header` | `PageHeader` (sola) / `Page` | sì | `ds::page_header(titolo, sottotitolo, &p)` + `.child(azione)` diventa `PageHeader::new(titolo).subtitle(s).action(azione)`: titolo 20, sottotitolo 12,5 `fg3`, margini 22/18/14 (`page_header_pad`), distanza 12, azioni che vanno a capo con titolo largo almeno 200 (`page_header_wrap`, `page_header_title_min_w`, K7.1f). Le azioni stanno in un gruppo a destra (`flex_none`, gap 8), non più figlie dirette del flex: se erano più di una e dovevano andare a capo una per una, ora vanno a capo insieme. `PageHeader` porta i margini 22/18/14; dentro una `Page` li dà la pagina. `ds::page_header` non ha icona e `PageHeader` neppure. Con `page_header_pad` il corpo di `Page` ha lo stesso margine laterale dell'intestazione e nessuna distanza fissa dall'intestazione (K7.1g: `PageHeader`) |
| `metric` | `MetricTile` | no | in Riftgate la tile ha la barra di percentuale (soglia 80 % in `warn`) e valori interi; `MetricTile` ha delta e andamento. Misure e font del valore sono token |
| `menu` | `menu_from_entries` | sì | larghezza 230, gap 10, scorciatoia 10,5, testo delle voci `fg2` (`menu_text_fg2`, K7.1f) |
| `select` | `select` | sì | stesso codice di gpui-component |
| `tour` | `TourCard` | sì | margini 22/14. Non coperto: larghezza 520 contro `inspector_w × 1,6` (512), titolo 18 contro `text × 1,35` (17,55), testo piccolo 11,5 contro `text_sm` (12): differenze sotto 1 px |
| `toast` | `toast` | no (in parte) | bordo `line_strong`, titolo medio, dettaglio `fg3`. Non coperto: pallino di stato in Riftgate, icona in Kosmos; raggio e margini del toast di Riftgate sono quelli di gpui-component |
| `dialog` / `dialog_sized` / `dialog_dismissable` / `confirm_dialog` | `open_dialog` / `confirm` / `open_confirm` | sì | 440, margine 18, gap 14, titolo 16. `DialogAction::checked(l, v, check)` diventa `DialogAction::new(l).primary().check(check)` (con `on_click` se serve: il bottone chiude solo se `check` è `true`); `on_dismiss` è `Dialog::on_dismiss(\|cx\| ..)` (Esc e scrim, non i bottoni); il corpo scorre da solo oltre l'altezza della finestra (titolo e azioni fermi, margine 230 come `DIALOG_BODY_MARGIN`). `Confirm { verb, object, effects, danger }` diventa `Confirm::new(format!("{verb} «{object}»?")).consequences(effects).confirm_label(verb).danger()` + `open_confirm(.., run)`. «Cosa succede:» e il puntino «·» sono lo stile `ConsequencesStyle::Bulleted` del preset `riftgate_mono` (token `confirm_consequences`; testo dell'intestazione `Labels.confirm.details`, o `Confirm::heading(..)`). «Annulla» resta Secondary con bordo e la riga dei bottoni di `Confirm` senza il `dialog_actions_pt` extra, come il `confirm_dialog` di Riftgate (misurato a schermo). Non coperto: `inline_dialog` (dialog dentro una vista, senza `Root`: resta in `ds/`), Invio che non conferma (in Kosmos non esiste «ok» implicito: nessun effetto) |

K7.1g: la larghezza massima del dettaglio di `EmptyState` è il token `Controls::empty_detail_max_w` (`None` = `rail_w * 2`; 340 in `riftgate_mono`): `ds::empty_frame` locale si toglie.

### Dialog dentro la `Root` di gpui-component (K7.1f)

Nessun adattatore: `open_dialog`, `confirm`, `open_confirm` e `open_sheet` chiamano `window.open_dialog`/`open_sheet` della `Root` di gpui-component,
la stessa che Riftgate usa (`gpui_kit::open_window` la crea). Solo `toast` e `open_palette` vogliono `overlays::root`: senza, restano inerti. Quindi
`ds::dialog(window, cx, titolo, |p| corpo, azioni)` diventa `open_dialog(window, cx, move |_, _| Dialog::new(titolo).body(corpo).actions([..]))`:
la closure non riceve la palette (i colori del corpo vengono dai token: `Kosmos::get(cx).palette()`), la larghezza propria è `Dialog::width(px(..))`
(`dialog_sized`), `DialogAction::new("Elimina").danger()` sostituisce `Variant::Danger`, e «Annulla» è `DialogAction::new("Annulla")` (chiude e basta).
