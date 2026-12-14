# Audit di genericità di Kosmos

Data: 2026-11-12. Sola lettura sul codice, nessuna compilazione.

## Criterio

Ogni componente pubblico deve poter entrare in un'app nuova, anche in dashboard e tab molto diverse da quelle di
Athena. Si controlla: (1) nomi e tipi con concetti di dominio; (2) stringhe visibili cablate; (3) dati e semantica
cablati; (4) layout cablato; (5) componibilità (pagina intera, stato globale, larghezza della finestra al posto di
quella del contenitore); (6) vetrina.

Gravità: **ALTA** = impedisce il riuso in un'altra app; **MEDIA** = riuso possibile, ma con testo o dato sbagliato e
senza modo di correggerlo; **BASSA** = solo nome o doc.

Metodo: grep dei letterali fuori da `#[cfg(test)]` e dei termini di dominio; lettura dei moduli grandi (calendar, workbench, tool_grid, dashboard, timeline, tour, master_detail, data_view, heat, rounds). I componenti semplici sono giudicati da grep e firme, non letti riga per riga; i conteggi sono stime a mano. `CalLabels` e `TourLabels` sono la strada giusta.

## components

| componente | file | esito | rilievo | correzione minima |
|---|---|---|---|---|
| Avatar, Badge/Pill, Button, IconButton, Icon, IconTile, Checkbox, Switch, Slider, Select, TextArea, Segmented, ChipGroup, Group, Subhead, SectionHeader, Callout, Kbd, Tooltip, Highlight, CountUp, Enter/Motion, QrCode, Progress, MonoNumber, ListRow, Nav, OverlayCard | `components/*.rs` | generico | nessuna stringa né dato di dominio | — |
| Card (`CardTone`/banda aura) | `components/card.rs:8,13,68` | doc non corretta | BASSA: doc dice «card di una materia» | riscrivere la doc: «card con banda tinta» |
| Field | `components/field.rs:133,147` | corretto (K-17) | MEDIA: «Usa l'esempio» e tooltip «Svuota» non sostituibili | `Field::labels(FieldLabels{use_example, clear})` o lettura dal `Labels` globale |
| FieldInfo | `components/field_info.rs:42` | corretto (K-17) | MEDIA: «Unità»/«Dominio»/«Esempio» cablati; i tre campi hanno taglio matematico | etichette da `Labels`; aggiungere `FieldInfo::row(label, value, code)` per righe libere |
| TourCard | `components/tour_card.rs:110,112,117,137,154` | corretto (K-17) | MEDIA: «Indietro», «Chiudi», «Avanti/Fine», «· passo {} di {}», «Nella schermata» cablati; `Tour` ha `TourLabels`, `TourCard` no | `TourCard::labels(TourLabels)` + campi `close`, `step_of`, `on_screen` in `TourLabels` |

## modules

| componente | file | esito | rilievo | correzione minima |
|---|---|---|---|---|
| Shell (AppShell) | `modules/shell.rs:143,147,149` | corretto (K-17) | MEDIA: «Ctrl K», «Indietro»/«Alt ←», «Avanti»/«Alt →» cablati (anche su macOS cambierebbero); `search_hint` invece è sostituibile. Presuppone finestra intera (legge `viewport_size`), per costruzione | testi e scorciatoie da `Labels::shell`; la finestra intera è accettabile per il guscio |
| Page, PageHeader | `modules/page.rs`, `page_header.rs:39` | doc non corretta | BASSA: doc cita «Materie»; legge `ShellInsets` globale (assente = 0, ok); `available_width` usa la finestra solo al primo fotogramma | solo doc |
| Dashboard, DashSection, `dashboard_plan` | `modules/dashboard.rs:14-18` | corretto (K-17) | MEDIA: regione principale/laterale fissa 8+4 colonne, KPI al massimo 4 per riga, divisori `FIT`; misurata sul contenitore (bene). Un cruscotto con 5-6 KPI o senza laterale va, ma non con altro rapporto | `Dashboard::split(main_span: u16)` e `kpi_max(n)`; default invariati |
| Grid12, Col, Span, Breakpoint | `modules/grid12.rs` | generico | misura il contenitore | — |
| CardGrid | `modules/grid.rs:94` | generico | stato vuoto sostituibile con `.empty()`; default «Niente da mostrare» | default da `Labels` |
| MasterDetail | `modules/master_detail.rs:201,203,240,254,267` | corretto (K-17) | ALTA (componibilità): `compact` usa `window.viewport_size()`, non la larghezza del contenitore: dentro una tab o una card stretta non passa mai a lista/dettaglio. In più 5 testi cablati («Nessun elemento», «Nessun risultato», «Prova con un'altra ricerca.», «Seleziona un elemento», «Elenco») | usare `container_width(id)` come Dashboard (soglia `compact_below` sul contenitore); testi da `Labels::master_detail` |
| DataView | `modules/data_view.rs:88,208,229,231,259` | corretto (K-17) | MEDIA: «Cerca», «{} di {}», «Nessun dato», «Nessun risultato» + dettaglio, «Chiudi» cablati | `DataView::labels(DataLabels)` o `Labels::data_view` |
| ToolGrid, ToolEntry, ToolCategory | `modules/tool_grid/mod.rs:49,182,192-198,251,275-279` | corretto (K-17) | MEDIA: ~13 testi cablati («Cerca uno strumento», «Tutti», «Recenti», «usati negli ultimi giorni», «Preferiti», «tocca la stella…», «Risultati», «Nessuno strumento…», «Azzera ricerca e filtri»…); il lessico «strumento» è del banco di Athena; `example` in mono è pensato per formule | `Labels::tool_grid`; `ToolEntry::example` va bene come «testo mono secondario» |
| Workbench (+ Guide, Panel, Readout, Step, ResultView) | `modules/workbench/{mod,guide,render,bar,steps,types}.rs` | corretto (K-17) | ALTA: struttura e testi del banco di calcolo cablati: sezioni guida «Cosa fa/Quando usarlo/Esempio guidato/Prova con questo/Limiti» (guide.rs:81-108), pill «verificato/non verificato» (steps.rs:11, semantica del CAS), console sempre presente con «Console»/«Mostra console» (render.rs:54,67), «Spiega/Spiegazione», «Parametri», «Come si usa», «Impostazioni», «Riprova», «Premi il pulsante principale per calcolare.» (render.rs:205); titoli di scheda «Grafico/Tabella/Passaggi/Risultato» (types.rs:41-44, sostituibili con `.titled()`). Solo `run_label` è sostituibile. ~22 testi non sostituibili | `Labels::workbench` per tutti i testi; `Guide` con sezioni libere `Vec<(titolo, icona, Vec<testo>)>` oltre alle quattro note; `Step::verified` → `Step::badge(text, Tone)`; `Workbench::console(false)` |
| Calendar | `modules/calendar/*` | corretto, resta week_start/24 h | MEDIA: `CalLabels` copre mesi, giorni, viste, «Oggi»…; restano cablati «Dal {} …» (types.rs:190), formato ora 24h (`format_time`, types.rs:~200), settimana da lunedì (`CalDate::week_start`, date.rs:70). `EventKind` (Block/Outline/Emphasis) e `CalCategory` sono neutri | `CalLabels::agenda_from`; `Calendar::week_starts_on(Weekday)` e `CalLabels::time_format` |
| Timeline, TimelineItem | `modules/timeline/view.rs:24,35,125` | corretto (K-17) | MEDIA: «Mostra altro (n giorni)» e «Adesso» cablati; il default vuoto «Niente in programma» sì sostituibile; la doc cita «Lezione», «Prova», «Ripassa» (BASSA) | `Timeline::labels(TimelineLabels{now, show_more})`; doc neutra |
| Tour | `modules/tour/*` | generico | testi in `TourLabels`; la card interna è `TourCard` (vedi sopra) | — |
| NavHistory<R>, Back/Forward | `modules/history.rs`, `navigation.rs` | generico | `R` generico; `alt-left/right` legati a contesto `None` (globali): se un'app ha già quei tasti, collide | `bind_keys(cx, context: Option<&str>)` — BASSA |

## overlays

| componente | file | esito | rilievo | correzione minima |
|---|---|---|---|---|
| Dialog, DialogCard, Sheet | `overlays/dialog.rs`, `dialog_card.rs`, `sheet.rs` | generico | — | — |
| `open_confirm` (helper) | `overlays/dialog.rs:182` | corretto (K-17) | MEDIA: «Annulla» cablato (la `Confirm` completa ha `cancel_label`) | parametro `cancel_label` o `Labels::common.cancel` |
| Confirm | `overlays/confirm_dialog.rs:13,34,35` | corretto (K-17) | BASSA: default italiani («Cosa succede:», «Conferma», «Annulla»), sovrascrivibili con i setter | default da `Labels` |
| CommandPalette, Command | `overlays/palette.rs:130,231,299-301` | corretto (K-17) | MEDIA: «Cerca un comando», «Nessun comando corrisponde», suggerimenti «naviga/esegui/chiudi» non sostituibili. Singleton per finestra (richiede `overlays::root`, documentato) | `Labels::palette` |
| Toast, OverlayRoot | `overlays/toast.rs`, `host.rs` | generico | richiede `overlays::root()` per finestra | — |

## panels

| componente | file | esito | rilievo | correzione minima |
|---|---|---|---|---|
| Popover, Menu, menu_entries, Tabs, Split, Anchored, Detached, HoverCard, hover_machine | `panels/*.rs` | generico | — | — |
| FloatingPanel | `panels/floating.rs:125,126` | corretto (K-17) | MEDIA: «Stacca in una finestra», «Chiudi» cablati | `Labels::common.close`, `Labels::panel.detach` |

## plot

| componente | file | esito | rilievo | correzione minima |
|---|---|---|---|---|
| Plot, PlotState, Series, ticks, decimate, sparkline, svg | `plot/*.rs` | corretto (K-17) | MEDIA: separatore decimale «,» cablato nelle tacche (`plot/chart/mod.rs:225,233`, `band.rs:206`, `bars.rs:257`) e in `metric.rs:17`; `data::format_number` usa «.»: i due non concordano | `Locale{decimal: char}` unico, letto da `format_tick`/`format_number` |
| MetricTile | `plot/metric.rs:44` | generico | «+» e «−» tipografici | — |
| LineChart/AreaChart, BandChart, BarChart | `plot/chart/{mod,band,bars}.rs` | corretto (K-17) | MEDIA: «Totale» (bars.rs:422) cablato; `Spread` formato «±» ok; stato vuoto «Nessun dato» sostituibile con `empty_state()` | `Labels::chart.total` |
| CalendarHeatmap | `plot/chart/heat.rs:17,18,20,327` | corretto, resta settimana da lunedì | MEDIA: mesi e giorni italiani (`MONTHS`, `WEEKDAYS`, `AXIS_DAYS` «Lun/Mer/Ven») e legenda «più/meno» cablati, settimana da lunedì; etichetta default «Valore» (riga 76) | prendere mesi/giorni da `CalLabels` (già esiste) o da `Labels::dates`; `week_starts_on` |
| RingChart/Gauge/Radial (`rounds`, `round`, `arcs`) | `plot/chart/rounds.rs:120,122,177,243` | corretto (K-17) | MEDIA: «Valore», «Quota», «Parziale», « di » nelle schede al passaggio; il doc di `Gauge` usa `caption("Padronanza")` (BASSA) | `Labels::chart.{value,share,partial,of}`; doc neutra |
| RadarChart | `plot/chart/radar.rs:1` | doc non corretta | BASSA: doc «competenze di una materia» | doc |

## instruments

| componente | file | esito | rilievo | correzione minima |
|---|---|---|---|---|
| ParamInspector, ParamSpec, ValueRow | `instruments/{inspector,param,spec,value_row}.rs` | corretto, resta il punto in «Non è un numero» | MEDIA: «Ripristina» (inspector.rs:188), «Scegli…» (value_row.rs:179,180), messaggio «Non è un numero. Scrivi un valore da {} a {}.» (param.rs:174) non sostituibili | `Labels::inspector.{reset,choose,not_a_number}` |
| Transport | `instruments/transport.rs:14,20,26,154,197-200` | corretto (K-17) | MEDIA: «Pausa/Riproduci/Azzera/Passo indietro/Passo avanti», «t = …» (tempo di simulazione, virgola decimale) e velocità `0,25×…` cablati; `SPEEDS` fisse a 4 valori | `Transport::labels(..)`, `speeds(&[f32])`, `time_prefix` |
| Console | `instruments/console.rs:16` | corretto (K-17) | BASSA: prompt «>>» cablato (stile REPL) | `Console::prompt(impl Into<SharedString>)` |

## data

| componente | file | esito | rilievo | correzione minima |
|---|---|---|---|---|
| DataTable, Column, Cell, TableSource, sort, selection, rows, strings | `data/*.rs` | generico | `format_number` (format.rs) cablato a «.» e soglie scientifiche 1e9/1e-4 (soglie non configurabili) | parametro `NumberFormat{decimal, sci_hi, sci_lo}` — BASSA |
| VariablesTable (variables.rs) | `data/variables.rs:51,52` | corretto (K-17) | MEDIA: intestazioni «Nome/Valore/Tipo/Dim.» e filtro «Filtra variabili» cablati; il concetto (variabili di un ambiente) è da REPL scientifico | intestazioni e placeholder come parametri; `Labels::variables` |

## Stringhe cablate

Formato `file:riga — testo — sostituibile`. «no» = l'app non può cambiarla senza forkare Kosmos.

components
- `components/field.rs:133` — «Usa l'esempio» — no
- `components/field.rs:147` — «Svuota» (tooltip) — no
- `components/field_info.rs:42` — «Unità», «Dominio», «Esempio» — no
- `components/tour_card.rs:110` — «Indietro» — no (in `Tour` sì, `TourLabels`)
- `components/tour_card.rs:112` — «Chiudi» — no
- `components/tour_card.rs:117` — «Fine» / «Avanti» — no (in `Tour` sì)
- `components/tour_card.rs:137` — «{guida} · passo {n} di {tot}» — no
- `components/tour_card.rs:154` — «Nella schermata» — no

modules
- `modules/shell.rs:143` — «Ctrl K» — no
- `modules/shell.rs:147,149` — «Indietro», «Alt ←», «Avanti», «Alt →» — no
- `modules/master_detail.rs:201` — «Nessun elemento» — no
- `modules/master_detail.rs:203` — «Nessun risultato» + «Prova con un'altra ricerca.» — no
- `modules/master_detail.rs:240` — «Seleziona un elemento» — no
- `modules/master_detail.rs:254` — «Elenco» — no
- `modules/data_view.rs:88` — «Cerca» — no
- `modules/data_view.rs:208` — «{} di {}» — no
- `modules/data_view.rs:229` — «Nessun dato» — no
- `modules/data_view.rs:231` — «Nessun risultato» + «Cambia la ricerca o togli un filtro.» — no
- `modules/data_view.rs:259` — «Chiudi» — no
- `modules/tool_grid/mod.rs:49` — «Cerca uno strumento» — no
- `modules/tool_grid/mod.rs:182` — «Tutti» — no
- `modules/tool_grid/mod.rs:192` — «Recenti», «usati negli ultimi giorni» — no
- `modules/tool_grid/mod.rs:193` — «Preferiti», «tocca la stella su una card per aggiungere» — no
- `modules/tool_grid/mod.rs:198` — «Risultati» — no
- `modules/tool_grid/mod.rs:251` — «Tocca una stella per aggiungere», «Aggiungi un altro strumento» — no
- `modules/tool_grid/mod.rs:275` — «Nessuno strumento in questa categoria», «Nessun risultato per «{}»» — no
- `modules/tool_grid/mod.rs:278,279` — «Prova con meno lettere, un altro nome o un'altra categoria.», «Azzera ricerca e filtri» — no
- `modules/timeline/view.rs:35` — «Mostra altro (1 giorno)» / «(… giorni)» — no
- `modules/timeline/view.rs:125` — «Adesso» — no
- `modules/calendar/types.rs:190` — «Dal {} {} {}» — no
- `modules/workbench/guide.rs:78` — «Comprimi la guida» — no
- `modules/workbench/guide.rs:81,84,98,108` — «Cosa fa», «Quando usarlo», «Esempio guidato», «Limiti» — no
- `modules/workbench/guide.rs:101` — «Prova con questo» — no
- `modules/workbench/render.rs:32` — «Mostra i parametri» — no
- `modules/workbench/render.rs:39` — «Parametri», «Comprimi i parametri» — no
- `modules/workbench/render.rs:54` — «Nascondi console» / «Mostra console» — no
- `modules/workbench/render.rs:67` — «Console» — no
- `modules/workbench/render.rs:116` — «Spiega» — no
- `modules/workbench/render.rs:161` — «Riprova» — no
- `modules/workbench/render.rs:182` — «Spiegazione» — no
- `modules/workbench/render.rs:205` — «Nessun risultato», «Premi il pulsante principale per calcolare.» — no
- `modules/workbench/bar.rs:24` — «Come si usa» — no
- `modules/workbench/bar.rs:31` — «Impostazioni» — no
- `modules/workbench/bar.rs:48` — «Indietro», «Alt ←» — no
- `modules/workbench/steps.rs:11` — «verificato» / «non verificato» — no

overlays e panels
- `overlays/dialog.rs:182` — «Annulla» (`open_confirm`) — no
- `overlays/palette.rs:130` — «Cerca un comando» — no
- `overlays/palette.rs:231` — «Nessun comando corrisponde» — no
- `overlays/palette.rs:299-301` — «naviga», «esegui», «chiudi» — no
- `panels/floating.rs:125` — «Stacca in una finestra» — no
- `panels/floating.rs:126` — «Chiudi» — no

plot
- `plot/chart/heat.rs:17,18,20` — mesi «gen…dic», giorni «lun…dom», «Lun/Mer/Ven» — no
- `plot/chart/heat.rs:76` — «Valore» (etichetta default) — da verificare se c'è un setter
- `plot/chart/heat.rs:327` — «più» (legenda; «meno» accanto) — no
- `plot/chart/rounds.rs:120` — «Valore» — no
- `plot/chart/rounds.rs:122` — «Quota» — no
- `plot/chart/rounds.rs:243` — «{} di {}» — no
- `plot/chart/bars.rs:422` — «Totale» — no

instruments e data
- `instruments/inspector.rs:188` — «Ripristina» — no
- `instruments/value_row.rs:179,180` — «Scegli…» — no
- `instruments/param.rs:174` — «Non è un numero. Scrivi un valore da {} a {}.» — no
- `instruments/transport.rs:14` — «0,25×», «0,5×», «1×», «2×» — no
- `instruments/transport.rs:20,26` — «t = —», «t = {s} {unità}» — no
- `instruments/transport.rs:154` — «Pausa», «Riproduci» — no
- `instruments/transport.rs:197` — «Azzera» — no
- `instruments/transport.rs:198,200` — «Passo indietro», «Passo avanti» — no
- `instruments/console.rs:16` — «>>» — no
- `data/variables.rs:51` — «Nome», «Valore», «Tipo», «Dim…» — no
- `data/variables.rs:52` — «Filtra variabili» — no

Già sostituibili (omesse sopra, 11 voci): `chat_message.rs:32`, `shell.rs:53`, `grid.rs:94`, `timeline/view.rs:24`, `CalLabels` (calendar/types.rs:148-158), `TourLabels` (tour/mod.rs:61), `workbench/mod.rs:80` e `types.rs:41-44`, `confirm_dialog.rs:13,34,35`, `shared.rs:27`, `rounds.rs:177`.

Conteggio: circa 99 letterali non sostituibili (≈70 se si contano insieme coppie titolo+dettaglio come una); 25 voci sostituibili.
Formati: separatore decimale «,» cablato in `plot/chart/mod.rs:225,233`, `band.rs:206`, `bars.rs:257`, `plot/metric.rs:17`, `instruments/transport.rs:22`; «.» in `data/format.rs`: incoerenti fra loro.

## Vetrina ed esempi

Indicazione da grep sui termini di studio, non lettura: quasi tutte le pagine di `examples/vetrina/` (tranne `agenda, banco, pannelli, strumenti, tipografia, frame_timer`) e `examples/{catalogo, galleria_oggi, guscio, navigazione}.rs` mostrano dati di studio; `examples/anteprima/*` è l'app Athena (per costruzione). Manca una pagina «non di studio» (monitor di rete, cruscotto finanziario…) per dashboard, calendario, launcher, banco, tabella e grafici.

## Correzioni applicate

Stato al 2026-11-12 (K-17: commit 311762c..38a278a, più la pagina «Monitor»). Tutti i testi stanno in `src/labels.rs` (`Labels`,
`set_labels`, `labels::fill`; italiano e inglese; guardia `tests/labels_guard.rs`); lessico neutro di default.

| rilievo (gravità) | esito |
|---|---|
| MasterDetail: compact sulla finestra, 5 testi (ALTA) | corretto: `compact` dalla larghezza del contenitore; testi da `Labels::master_detail`. Provato dentro una tab a 560 px (`monitor-servizi-stretta.png`) |
| Workbench: struttura e ~22 testi cablati (ALTA) | corretto: `Labels::workbench`, `Guide::section(titolo, [testi])`, `Step::badge(testo, Tone)`, `Workbench::console(bool)`. `Step::verified` resta come scorciatoia |
| Field, FieldInfo, TourCard (MEDIA) | corretto: `Labels::field` (+ `FieldInfo::row`), TourCard da `Labels::tour` |
| Shell: «Ctrl K», «Alt ←/→» (MEDIA) | corretto: `Labels::shell` |
| Dashboard: 8+4 colonne e 4 KPI (MEDIA) | corretto: `Dashboard::split(n)`, `kpi_max(n)`. Trovato componendo il Monitor: con 5 KPI il piano sceglieva 4 colonne (solo divisori di 12): ora i KPI stanno in una griglia propria e 5 è ammesso (`FIT` con 5; test `five_kpis_fit_one_row…`) |
| DataView, ToolGrid, Timeline, palette, FloatingPanel, `open_confirm`, Confirm (MEDIA) | corretto: gruppi `data_view`, `tool_grid`, `timeline`, `palette`, `panel`, `common`, `confirm`. Trovato componendo il Monitor: `ToolGrid` leggeva solo il global (il lessico «strumento» dell'app si vedeva in un launcher di azioni): aggiunto `ToolGrid::set_labels(ToolGridLabels, window, cx)` |
| Timeline: pillola «Adesso» fuori dalla card (trovato nel Monitor) | corretto: etichetta della voce troncata (`truncate`), pillola `flex_none` |
| Calendar: «Dal {}», ora in 24 h, settimana da lunedì (MEDIA) | testi corretti (`CalLabels::agenda_from`). **Non fatto**: settimana da lunedì e ora in 24 ore non configurabili (`CalDate::week_start`, `format_time`): servono `Calendar::week_starts_on` e un formato dell'ora; stessa settimana da lunedì in `CalendarHeatmap` |
| Plot: separatore decimale, «Totale», «Valore», «Quota», legende (MEDIA) | corretto: `Labels::decimal` e `Labels::chart`; mesi e giorni di `CalendarHeatmap` da `Labels::calendar` |
| ParamInspector, Transport, VariablesTable (MEDIA) | corretto: `Labels::inspector`, `transport` (+ `Transport::speeds`, `time_symbol`), `variables`. **Non fatto**: il messaggio «Non è un numero…» di `Param` mostra i limiti col punto decimale, non col separatore di `Labels::decimal` |
| Console, `bind_keys` (BASSA) | corretto: `Console::prompt`, `bind_keys_in(context)` |
| Card, Page, RadarChart: doc con termini di studio (BASSA) | non fatto: solo commenti di documentazione |
| Vetrina senza una pagina non di studio | corretto: «Monitor» (`examples/vetrina/monitor*.rs`), catture in `docs/catture/k17/` |
| SectionHeader / DashSection: titolo lungo con azione, l'azione usciva dalla card (coda K-17) | corretto: titolo ed eyebrow `min_w_0` + `truncate` («…»), azione `flex_none`. `PageHeader`, `Subhead`, `Workbench` avevano già `min_w_0` (il titolo va a capo o si tronca), nessun altro cambio. Solo cattura (`lunghi-*.png`), nessun test: è layout |
| RadarChart: raggio ridotto dalle etichette lunghe; BarChart: etichette x che si toccano (coda K-17) | corretto: `radar_geom::radius` non scende sotto `MIN_RADIUS_SHARE` (55 %) della metà del lato corto, le etichette occupano al più il 20 % della larghezza e si accorciano con «…» (`label_room`, `fit_text` alla ricostruzione, non a ogni fotogramma; nome intero nella scheda); `bars_geom::label_step` dirada le etichette x (larghezza del testo + 10 px, la prima sempre). Test `radius_wins_over_long_labels`, `label_step_thins_until_labels_do_not_touch` |
| Monitor, runbook aperto: «Impatto atteso» assente (coda K-17) | causa: non un difetto del `Workbench`: l'esempio apriva la guida con `guide_open(true)` e a quella larghezza la guida è in overlay e copre la seconda colonna dei risultati. Corretto l'esempio (guida chiusa, si apre con «?») |
| DataView: colonna che riempie la larghezza (coda K-17) | **non fatto, manca il modo**: `Column::grow()` vale solo nella tabella a righe (`DataTable::rows`), e `DataView` crea la sua `DataTable` in modalità griglia senza esporre `RowOptions`; in griglia resta una colonna vuota a destra. L'esempio usa una larghezza fissa (300 px). Servirebbe `DataView::rows(RowOptions)` o un `grow` anche in griglia |
| v1.1.2: limiti trovati portando Athena sui mockup `athena-v2` | aggiunte (solo aggiunte, nessun default cambiato): `Page::headless()`, `Timeline` (`done`, `now_line`, `no_day_headers`, `plain`), `ListRow::below`, `AppShell::logo`, `ThemeToggle`, `Section::separated`, `ToolGrid::set_tools`. `Avatar` e più `.action()` esistevano già. Caso nella pagina «Novità» della vetrina, catture in `docs/catture/v112/`. |
| v1.1.3: voci rimaste del porting di Athena (v1.1.2 non fatte 6-7) | aggiunte: `RadialBar::legend_beside(px)` + `Ring::detail` e buco centrale per il testo (`ring_radii_hole`), `AreaChart/LineChart::show_legend(bool)`, `Field::tall()`/`trailing(el)`, `ToolCategory::tint(i)`/`tone(Tone)`. Cambiati (difetti): `RadialBar` con `.centre(..)` ora lascia il buco al testo (con due anelli raggi invariati), `ToolGrid` Preferiti in `Highlight` e Recenti in `Accent`, ricerca alta con «/», `Timeline::plain()` con cerchi da 20 px e fondo corrente a tutta riga. Catture in `docs/catture/v113/` |

## Migrazione da v1.0.0

Rotture d'API di K-17 (elenco dato dall'orchestratore, non riletto uno a uno nel sorgente):

- `CONSEQUENCES_HEADING` → rimossa (il testo sta in `Labels::confirm.details`, `Confirm::details`)
- `metric_text(v)` → `metric_text(v, decimal)`
- `format_time(t, unit)` → `format_time(t, unit, &Labels)`
- `ResultTab.title: SharedString` → `Option<SharedString>` (`None` = titolo da `Labels::workbench`)
- `kosmos::fill` al root → `kosmos::labels::fill`
- `Step::verified(bool)` → resta, ma i testi «verificato/non verificato» vengono da `Labels::workbench`; per testi propri `Step::badge(testo, Tone)`

v1.1.1 (da Athena, schermata Oggi sul mockup `oggi.html`): `SectionHeader` va a capo (l'azione larga sotto il titolo, non il titolo troncato); `RadarChart` con etichette su due righe, raggio dalle larghezze misurate e carattere dell'interfaccia; `CalendarHeatmap` con `.fit_width()` e cella senza dato a filo tenue; `AreaChart`/`LineChart` con `.y_step(..)` e `.end_labels()`; `Pill::dot(i)`. Solo aggiunte, nessuna firma cambiata.

Riftgate (`desktop-native`, `kosmos` a v0.20.0 per i soli token del preset): `cargo check -j 4 --config "patch.'https://github.com/<owner>/kosmos'.kosmos.path='…/crates/kosmos'"` col Kosmos di `main` (2026-11-12): **0 errori**, 3 warning già presenti (`ExecSession`, `StoreHosts` mai costruite). Nessuna rottura da seguire per ora; `Cargo.lock` ripristinato.
