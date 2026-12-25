# Migrazione a Kosmos 2

Firme pubbliche cambiate nella v2, una riga per rottura: vecchio → nuovo, con la voce che l'ha introdotta. Nasce in
P-04a (CONTRATTI §C3: le firme cambiano solo dove serve all'accessibilità); F4 lo completa con i `sed` dove il passaggio
è meccanico.

| Voce | Vecchio | Nuovo | Come |
|---|---|---|---|
| P-04a | `IconButton::new(id, icona).tooltip(t)` | `IconButton::new(id, icona, t)` | l'etichetta è obbligatoria (nome accessibile e suggerimento); `.tooltip` resta solo per un suggerimento diverso. Senza tooltip prima: dare un'etichetta dai `Labels` dell'app |
| P-04a | `MessageAction::new(id, icona).tooltip(t)` | `MessageAction::new(id, icona, t)` | come `IconButton` |
| P-04a | `Controls { .. }` nel preset di un'app | `Controls { focus_ring_w, focus_ring_gap, .. }` | due campi nuovi (anello di focus da tastiera); i preset di Kosmos usano `px(2.)` e `px(2.)` |
| P-15 | `Controls { danger_filled, progress_fill_fg, segmented_*, error_tile_tinted, error_detail_boxed, menu_text_fg2, toast_*, metric_*, page_header_*, table_sort_two_state, list_row_*, .. }` | `Controls { danger: DangerStyle, progress_fill: ProgressFill, segmented: SegmentedStyle, error: ErrorStyle, menu_ink: Ink, toast: ToastStyle, metric: MetricStyle, page_header: PageHeaderStyle, table_sort: SortCycle, list_row: ListRowStyle, card_pad: Pixels, .. }` | da 103 a 31 campi, nessun `bool`: un flag → la variante dell'enum (`true` di Mono → `Outline`, `Fg`, `Primary`, `Boxed`, `Ink::Fg2`, `Dot`, `Compact`, `Wrapping`, `TwoState`, `Ledger`); le misure tolte (`switch_w/thumb`, `kbd_*`, `*_gap`, `*_pad*`, `*_text`, `dialog_w`, `toast_w`, `menu_min_w`, `icon_button_size`, `pill_h`, `field_clear_size`, `focus_ring_gap`, `palette_top`…) vengono da `Space`/`Shape`/`TypeScale`; `skeleton_animated: false` → `Motion::shimmer: Duration::ZERO`; `status_unknown_fg2` tolto (l'ignoto è sempre `fg3`); `card_pad: Option` → `Pixels` (prima `None` = `r_md`) |
| P-22 | `k.theme.shape.text` / `.text_sm` / `.title` / `.display` / `.heading` (anche con `let s = k.theme.shape`: `s.text_sm`) | `k.theme.type_scale.body.size` / `.small.size` / `.title.size` / `.display.size` / `.heading.size` | campi tolti da `Shape` (erano copie di `TypeScale`, valori identici, a schermo nulla cambia); sparisce anche la chiave in `[shape]` del file dei token a caldo; un preset d'app non scrive più `text: ..` ecc. in `Shape { .. }`. Per i `sed`: `s/\bshape\.text_sm\b/type_scale.small.size/` e simili, poi `cargo check` (un `s` rimasto inutilizzato va tolto). Misura 2026-11-24: Athena 76 usi di `shape.*` in 39 file (text 7, text_sm 67, heading 2) più gli alias locali `s.text/s.title` da trovare col compilatore; Riftgate desktop-native 0 (usa px letterali) |
| P-04b | `Switch::new(id, on)` | `Switch::new(id, on).label(t)` | additivo, non rompe la firma: il nome accessibile dell'interruttore (lo legge l'ispettore). Senza `.label` il nome è vuoto: darlo, di solito dai `Labels` dell'app |
| A-05 | `Timeline::empty(titolo, None::<Button>)` / `.empty(titolo, Some(azione))` | `.empty(titolo)` / `.empty_action(titolo, azione)` | l'azione non è più un `Option` (niente `None::<Button>`); il resto di A-05 è additivo (`CalendarHeatmap` con `CalDate`, `NumberInput` con `Option<f64>`, `row_id`, `DatePicker::today_now`) |

Comportamento cambiato senza rottura di firma (P-04a): `Button` e `IconButton` prendono il focus con Tab, si attivano
con Invio e Spazio e mostrano l'anello di focus da tastiera; spenti escono dall'ordine di tabulazione. `IconButton`
mostra sempre il suggerimento (l'etichetta) al passaggio.

P-04b lotto 1 (`Switch`, `Checkbox`, `Segmented`, `Tabs`, `ChipGroup`, `Breadcrumb`): stesso comportamento di P-04a (Tab, Invio e
Spazio, anello di focus, fuori dalla tabulazione se disabilitati, ruolo/etichetta/stato nell'ispettore). `Tabs` con
`.closable` ha la «x» come bottone proprio, focalizzabile, col nome `Labels.common.close`; la voce corrente di `Breadcrumb`
non è un controllo. Le voci di `Breadcrumb` hanno id
`NamedInteger(<id del gruppo>, i)`: `Breadcrumb::id(..)` è additivo, senza deriva dagli id delle `Crumb` (due percorsi con
le stesse voci nella stessa finestra vogliono `.id(..)`). L'ellissi «…» non è ancora focalizzabile e la voce corrente non
espone `aria-current`: da fare.

## P-04b, lotto 2 (ListRow, Pill, Card, NavItem, Rail, Dock, voci di menu, Tree)

Nessuna firma pubblica cambia. Comportamento cambiato:

- `ListRow`: la riga attiva (con `on_click`) e la riga negata (`.disabled(motivo)`) sono controlli del nucleo (Tab, Invio,
  Spazio, anello di focus, hover animato, ruolo `ListItem`, etichetta = titolo). Una riga senza `on_click` o `read_only()`
  non è più un controllo: niente hover né puntatore.
- `Pill`: con `.id(..)` e `.on_click(..)` è un controllo (ruolo `Pill`, etichetta = testo). Senza `on_click` resta un `div` inerte
  (l'id serve solo all'ispettore).
- `Card`: con `.id(..)` e `.on_click(..)` è un controllo (ruolo `Card`). Non ha un'etichetta propria: il nome accessibile è l'id
  (da dare con un `.label(..)` in P-04c se serve; oggi l'app non può darlo senza rompere la firma).
- `NavItem` e `DockItem`: controlli con ruolo `Button`, `selected` = attivo; l'hover del Dock è ora animato.
- `TreeView`: le intestazioni di sezione sono controlli (ruolo `Button`). Le righe restano com'erano: la tastiera è del
  contenitore (un solo tab stop, frecce), eccezione §C3 nel cricchetto.
- Voci e innesco dei menu (`panels/menu.rs`, `menu_entries.rs`): sono di `PopupMenu` di gpui-component (focus, frecce, Invio):
  eccezione §C3 nel cricchetto. L'innesco `MenuTrigger` non prende il focus da tastiera: aperto per P-04c.
- `Button` Secondary e Ghost usano `state.hover`/`state.press` (non più `p.hover`/`p.press`): hover e pressione cambiano di
  pochi punti secondo il preset. Spazio e Invio mostrano la pressione come il mouse (nucleo).

## P-04c-A (`modules/`)

Nessuna firma pubblica cambia. Controlli grezzi portati sul nucleo (Tab, Invio, Spazio, anello di focus, hover animato,
disabilitato fuori dalla tabulazione, nodo dell'ispettore): «indietro» di `PageHeader` (id `kosmos-page-back`), ricerca del
guscio (`kosmos-shell-search`, etichetta = segnaposto), pillola e velo di `CanvasWorkspace` (il velo è un controllo con
etichetta «chiudi pannello»: ora prende Tab), velo della guida di `Workbench`, giorni di `MiniMonth`, celle e chip del mese,
chip dei filtri e righe dell'agenda di `Calendar`, righe di `MasterDetail`, chip di `DataView` e `ToolGrid`, stella
dei preferiti (etichetta `Labels.tool_grid.favorites`) e azione delle tessere della settimana di `Timeline`.
Etichette accessibili: titolo dell'elemento (righe, eventi), «<giorno> <mese>» (celle), testo del chip.

Eccezioni §C3 rimaste nel cricchetto: scheda evento della settimana (trascinamento e ridimensionamento, `calendar/week.rs`),
hover decorativo di una tessera non attivabile (`timeline/week.rs`), striscia dei campi del `Workbench` (scorciatoia mouse
del `Button` «Modifica» che contiene, `workbench/fold.rs`). Le chiamate ai metodi dei componenti (`Button::on_click`…)
portano `// componente` a fine riga e la guardia non le conta.

## P-04c, lotto B (components/ e panels/)

Rotture di firma:

| Voce | Vecchio | Nuovo | Come |
|---|---|---|---|
| P-04c-B | `menu_dropdown(trigger, anchor, build)` | `menu_dropdown(trigger, nome, anchor, build)` | `nome` è il nome accessibile dell'innesco (lo legge l'ispettore): di solito il tooltip o `Labels.object_list.more` |
| P-04c-B | `MenuTrigger::bare(base)` | invariato, più `.named(nome)` | additivo |
| P-04c-B | `menu_button(id, IconName::Ellipsis, build)` | `menu_button(id, (IconName::Ellipsis, nome), build)` | additivo (`MenuLabel::IconNamed`): senza nome l'icona sola resta senza etichetta |
| P-04c-B | `FlipCard::new(id)` | `FlipCard::new(id).label(t)` | additivo: il nome accessibile della carta |

Comportamento cambiato senza rottura di firma: `ActionTile`, `LegendChip` (con `.id` e `.on_click`, ruolo `Toggle`), `CheckList` (la riga è
il controllo, ruolo `Checkbox` col titolo come nome; la casella disegnata dentro non è più focalizzabile), `RatingRow`,
`OutputList` (riga con `on_click`: ruolo `ListItem`), `FlipCard` (Invio e Spazio; anello di focus del nucleo), `SectionNav`,
`ObjectRow` (riga, interruttore di visibilità, «correggi»), `ObjectList` (intestazione di gruppo e «aggiungi»), `ToolBar`
(pulsante della pillola) e `Composer` (invio/stop, etichette `Labels.common.send/stop`) sono controlli del nucleo: Tab, Invio,
Spazio, anello di focus, hover animato, nodo dell'ispettore. `MenuTrigger` (anche `bare`) prende il focus con Tab, si apre
con Invio e Spazio e mostra l'anello da tastiera; un innesco `bare` prende cursore e hover `p.hover` da qui, non più
dall'app. `ObjectRow`: il nome accessibile è `command`, poi `note`, poi l'id. L'icona ⓘ dei campi non ha più il puntatore (è
un innesco di hover).

Eccezioni §C3 rimaste nel cricchetto, ognuna col motivo nella sua riga: `symbol_keyboard/view.rs` (agisce alla pressione e non
deve togliere il focus al campo), `tag_field.rs` (menu dei suggerimenti, tastiera del campo), `tree/render.rs`, `panels/menu*.rs`,
`panels/popover.rs` (ruolo `Dialog` del contenitore). La guardia non conta le righe con `// componente` (metodo di un componente
Kosmos come `IconButton::on_click`, che passa già dal nucleo).

## Sheet sul livello di `OverlayRoot` (P-08)

`open_sheet` e `close_sheet` hanno la stessa firma, ma lo sheet ora è un livello di `OverlayRoot`: una finestra senza `overlays::root` lo ignora (stampa un avviso) invece di usare la `Root` di gpui-component. Le app che aprono sheet devono già avvolgere il contenuto con `root` per toast e palette.

## Rotture viste nelle app (AD-01, 2026-11-24)

Misurate con `cargo check` di Athena (`athena-desktop`, Kosmos v1.10.2 → locale) e Riftgate `desktop-native` (v0.20.0 → locale)
con gpui-kit `=0.11.0`; conteggi e comandi in `docs/f1/ADOZIONE.md`. Le righe di P-04a sopra coprono la gran
parte; qui il resto, con la regola meccanica.

| Voce | Vecchio | Nuovo | Come |
|---|---|---|---|
| AD-01 (P-04a) | `IconButton::new(id, icona).<altri metodi>.tooltip(t)` (anche `.active(..)` fra `new` e `tooltip`) | `IconButton::new(id, icona, t)…` | `perl -0pi -e` che sposta l'argomento di `.tooltip(..)` dentro `new(..)`, anche se fra i due ci sono metodi; su Athena copre 35/35 con la variante «metodi in mezzo» (31/35 con la sola forma adiacente). Idem `MessageAction` |
| AD-01 (P-04a) | `div().id(i).tooltip(kosmos::tooltip(t, scorciatoia)).child(IconButton::new("k", icona))` (forma di Riftgate: il suggerimento sta nel `div` che avvolge) | `IconButton::new("k", icona, t)`; il `div` resta solo se serve per la scorciatoia o per `.on_click`/`.opacity` | caso «senza `.tooltip` prima» della riga P-04a: l'etichetta è il testo del `tooltip(..)` del `div`; 98 siti su Riftgate, tutti con il testo a vista sulla stessa riga. Sostituzione guidata (l'etichetta si copia dal `div`), non un `sed` cieco |
| AD-01 (P-04c-B) | `menu_dropdown(trigger, Anchor::X, build)` | `menu_dropdown(trigger, nome, Anchor::X, build)` | stessa riga di P-04c-B sopra; senza il nome compaiono anche tre E0277 (`SharedString: From<Anchor>`) sullo stesso sito, che spariscono da sole |
| AD-01 (S-02) | `ev.modifiers.secondary()` | `ev.modifiers.secondary(cx)` | gpui-pre 0.3.11+: serve `&App`; nei gestori `cx` c'è già. Riga S-02 «`Modifiers::secondary()` vuole `&App`» |
| AD-01 (gpui-pre 0.3.14) | `window.keystroke_text_for(&*azione)` | `window.keystroke_text_for(&*azione, cx)` | secondo argomento `cx: &App`; non era in S-02 |
| AD-01 (S-02) | `ThemeColor { .. }` come letterale (E0639) | `let mut c = ThemeColor::default(); c.<campo> = ..;` | riga S-02 `ThemeColor` `#[non_exhaustive]`; nelle app che costruiscono il proprio tema da zero (Riftgate `theme.rs`) conviene passare dai token di Kosmos (`component_colors.rs`) invece di ricopiare i 140 campi |
| AD-01 (S-02) | `ScrollWheelEvent`, `.on_scroll_wheel(..)` | `ScrollEvent`, `.on_scroll(..)` | solo avviso `deprecated` (Athena 4+8 occorrenze, Riftgate 7+6): non blocca la compilazione |

## P-20 (nome per costruzione, pressione, anello)

| Voce | Vecchio | Nuovo | Come |
|---|---|---|---|
| P-20 | `Switch::new(id, on).label(t)` | `Switch::new(id, on, t)` | nome obbligatorio; senza `.label` prima: darlo dai `Labels` dell'app |
| P-20 | `Checkbox::new(id, c).label(t)` | `Checkbox::new(id, c, t)` | etichetta obbligatoria (testo e nome) |
| P-20 | `Checkbox::new(id, c).name(n)` | `Checkbox::new(id, c, n).hide_label()` | nome senza testo visibile |

Regola meccanica (parentesi annidate comprese; le chiamate rimaste senza nome non compilano e si completano a mano):

```bash
perl -0pi -e '
  s/\b(Switch|Checkbox)::new\((?<x>(?:[^()]++|\((?&x)\))*)\)(?<ws>\s*)\.label\((?<l>(?:[^()]++|\((?&l)\))*)\)/$1::new($+{x}, $+{l})/g;
  s/\bCheckbox::new\((?<x>(?:[^()]++|\((?&x)\))*)\)(?<ws>\s*)\.name\((?<l>(?:[^()]++|\((?&l)\))*)\)/Checkbox::new($+{x}, $+{l}).hide_label()/g;
' $(rg -l 'Switch::new|Checkbox::new' --type rust .)
```

Comportamento: ogni controllo del nucleo mostra la pressione (velo `Palette::press_veil`); `Slider` prende il Tab e l'anello; i campi
di testo hanno l'anello pieno dei controlli invece dell'alone; i suggerimenti aspettano `Motion::hover_open` (700 ms) invece dei 500 ms di GPUI.
`Palette::press_veil` è un metodo nuovo, nessun campo nuovo nei preset.

## A-07a: tipi non più pubblici

| Tipo | Ora | Note |
|---|---|---|
| `CardFit` (e `card_fit`) | `pub(super)` in `modules/calendar/geom.rs` | nessun riferimento nelle app |
| `Armed` | `pub(super)` in `panels/hover_machine.rs` | nessun riferimento nelle app |
| `DonutData`, `RadialData`, `GaugeData` | restano pubblici | sono il parametro di `Donut`, `RadialBar`, `Gauge` (`Round<…>`): privati, gli alias non compilano per i chiamanti |

## alpha.11 (RQ-01..RQ-08, richieste delle app)

Rotture che compilano solo con un ritocco a mano (le aggiunte non elencate qui sono compatibili):

| Voce | Cosa cambia | Come |
|---|---|---|
| RQ-01 | `TypeRole` ha le varianti `Caption` e `BodyCompact`; `TypeScale` ha i campi `caption` e `body_compact` | un `TypeScale { .. }` scritto per intero nell'app (preset propri) li aggiunge; un `match` esaustivo su `TypeRole` aggiunge i due rami. Da `Text`: `Text::detail` e `Text::body_compact` |
| RQ-02 | `ListItem` ha il campo `group: bool` | un `ListItem { .. }` scritto per intero aggiunge `group: false`; i costruttori non cambiano. `MasterDetail::over` (velo dell'elenco verso il livello su cui poggia) e righe, selezione multipla, menu e barra di gruppo dell'app |
| RQ-05 | `SettingControl` ha `Number`, `List`, `Task`, `Custom`; `SettingValue` ha `List`; `SettingRow` ha i campi `controlled`, `meta`, `below` | un `match` esaustivo aggiunge i rami; un `SettingRow { .. }` scritto per intero aggiunge `controlled: false, meta: None, below: None` (i costruttori non cambiano) |
| RQ-04 | `NetNode` ha `ring_tone`, `frontier`, `level`, `badge`; `NetEdge` ha `flow`; `NetMode` ha `Tiers` e `Fixed` (coordinate date dall'app) | un `NetNode { .. }` o `NetEdge { .. }` scritto per intero aggiunge i campi (`None`/`false`); un `match` su `NetMode` aggiunge i rami |
| RQ-08 | `NetGraph::wheel(NetWheel::Zoom\|CtrlZoom\|Off)`, default `Zoom` | nessun ritocco; `CtrlZoom` lascia lo scorrimento della pagina alla rotella senza Ctrl |

Aggiunte senza rottura: `DiffView`/`DiffHunk` (RQ-06, RQ-07), `Board::accepts`, `SettingsSchema` (RQ-04), `catene.py --riscrivi` più prudente (RQ-03).

## alpha.12 … alpha.15 (richieste di Riftgate: `Text::leading`, MasterDetail ad albero, campo segreto)

Un solo bump basta (`tag = "v2.0.0-alpha.15"`, `cargo update -p kosmos` e solo quello; `gpui-kit` resta `=0.11.0`).

| Tag | Cosa cambia | Come |
|---|---|---|
| alpha.13 (RQ-10) | `ListItem` e `MasterRowState` hanno campi pubblici nuovi (cartella, genitore; `depth`, `open`, `count`) | chi li costruisce con un letterale di struct aggiunge `..` o passa ai costruttori (`ListItem::folder`, `.parent`); i costruttori esistenti non cambiano |

Aggiunte senza rottura: `Text::leading(ratio)` (alpha.12); `MasterDetail` ad albero con `.reorder()` e
`MasterDetailMove { ids, into, before }` (l'app aggiorna il modello, o `MasterDetailMove::apply`, e chiama `set_items`),
`.collapsed`/`set_collapsed`/`MasterDetailToggle` (alpha.13); `Field::new(&stato).revealable()` su un `InputState` già
mascherato, coi testi `Labels::field.reveal`/`conceal` (alpha.14); `IconButton::side` mai sotto il bersaglio minimo
(alpha.15). Note per app e punti di revisione non corretti: `docs/f4-richieste/`.

## Dopo alpha.20: gpui-kit 1.1 e GPUI ufficiale (B-04)

Si sale tutto insieme: Kosmos, `gpui-kit` e toolchain. Note a monte: `gh release view v0.12.0 -R longbridge/gpui-kit` (e v0.13.0, v1.0.0, v1.1.0).

| Cosa cambia | Come |
|---|---|
| `gpui-kit` è `=1.1.0`, il motore è la `gpui` ufficiale 0.3.0 | nel `Cargo.toml` dell'app `gpui-kit = { version = "=1.1.0", … }`; con `default-features = false` aggiungere la feature `"gpui-pre"` (nome storico: sceglie la GPUI ufficiale). Chi dipende da `gpui-pre` direttamente passa a `gpui = "=0.3.0"` |
| Rust minimo 1.100 | `rust-toolchain.toml` a `1.100.1`, come Kosmos |
| `gpui_kit::open_window` restituisce un `Task` | si attende l'esito in `cx.spawn(async move \|cx\| { if opened.await.is_err() { cx.update(\|cx\| cx.quit()) } }).detach()`. Se il `Task` cade la finestra non si apre. La chiusura che costruisce la vista è `'static`: `move` dove cattura variabili locali; ciò che serviva dopo l'apertura va dentro la chiusura (esempi `guscio`, `navigazione`) |
| `panels::detach_to_window` restituisce `Task<Result<AnyWindowHandle>>` invece di `Result<…>` | si attende o si stacca (`.detach()`): se cade, la finestra non si apre. `FloatingPanel` non cambia firma |
| X11 è la feature `x11` di `kosmos`, accesa di default | nessun ritocco. Per il solo Wayland: `default-features = false` su `kosmos` e nessuna `x11` sul `gpui-kit` dell'app |
| `gpui_component::IconName` è `#[non_exhaustive]` | un `match` esaustivo aggiunge `_ =>` |
| `Colorize::mix` di gpui-component: il fattore pesa sempre l'altro colore | chi la usa inverte il fattore |

Cambi di comportamento a monte, a firma invariata: più righe incollate in un campo a riga singola diventano spazi; un campo che passa in sola
lettura perde la cronologia di annullamento; Tab e frecce fanno scorrere l'area fino al controllo a fuoco; il font di sistema del tema di
gpui-component (solo chi usa `install_tokens`) riceve il nome alla fine dell'aggiornamento che esegue `init`.

## alpha.21, il resto: tocco, tema, ispettore

| Cosa cambia | Come |
|---|---|
| `Theme` e `Palette` hanno il campo `profile` (`RenderProfile`) | un preset scritto per intero nell'app aggiunge `profile: Default::default()`; chi parte da un preset di Kosmos non fa nulla |
| `Labels` ha `touch_keyboard`, `notification`, `quick_toggle`, `touch` | un `Labels { .. }` scritto per intero li aggiunge |
| `SystemOptions` ha `follow_accent`, `SystemPrefs` ha `accent` | un letterale completo li aggiunge o usa `..Default::default()` |
| `system::read_prefs` non è più pubblica | `install_system`: legge le preferenze e poi ne segue i cambiamenti a eventi, senza più processi periodici |
| `Node` di `inspect` dice `truncated`, `clipped`, `scroll` | `None` vuol dire «non misurato», non «a posto» |
| regola `tocco` di `kosmos::guard` | un'app col cricchetto aggiunge il conteggio di oggi per questa regola |
