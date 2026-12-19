# Proposte: gpui-kit-component

Fonte: gpui-kit rev 370ff117f755 (53 commit dopo il tag `v1.0.0`), `crates/component` e `crates/base`, Apache-2.0,
classe `copiabile`; copyright «2024 - 2026 Longbridge» (`LICENSE-APACHE:1` della fonte), **nessun `NOTICE`** nella
radice (verificato con `ls`). Ingressi: `confronto.md`, `famiglie.json`, le 8 schede. Kosmos è su gpui-kit `=0.11.0`
(`Cargo.toml:13`), che porta **gpui-base 0.11.0** come `gpui_kit::base` (lib.rs di gpui-kit 0.11: `pub use ::gpui_base as
base`); Kosmos la usa già in 60 punti (es. `overlays/presence.rs:6`, `panels/popover.rs:4`, `components/markdown.rs:6`).

## Prima di tutto: il confronto ha un difetto, e cambia le proposte

`scripts/ricognizione/confronta.py:144-146` mette come base solo `gpui-component-0.11.0` e `gpui-kit-0.11.0`, non
`gpui-base-0.11.0`. Per questo quasi tutto `crates/base` risulta «mancante»: dei 208 elementi «mancanti» di `crates/base`,
**180 hanno lo stesso nome pubblico in gpui-base 0.11.0** (misurato per nome sui sorgenti; restano 28, quasi tutti esempi,
`Harness` di test o tipi privati). Gli esiti giusti sono quindi molti più «in-base» e molti meno «mancante» di quanto dica
`confronto.md` (in-base 259, mancante 222). Conseguenze verificate a mano sui file di gpui-base 0.11.0:

| scheda dice | in realtà, in gpui-base 0.11.0 (già una dipendenza di Kosmos) |
|---|---|
| `DockArea`, `DockLayout`, `Panel` mancanti (base-dock) | ci sono: `src/dock/dock_area.rs:99`, `DockAreaRenderer` a `:1911`, `TabGroupRenderer` in `tab_group.rs:902` |
| `VirtualList` da copiare (base-virtual-list-a11y §1) | c'è: `src/virtual_list.rs:139` `v_virtual_list`, `:216` `VirtualList`, riesportata in `lib.rs:233-234` |
| FocusTrap «oggi mancante» (§2) | **già usata da Kosmos**: `FocusTrapElement` in `overlays/palette.rs:4`, `panels/popover.rs:4`, `panels/menu.rs:4`, `modules/three_pane_drawer.rs:6`. La scheda base-popover dice il contrario (giusto) |
| reduce_motion «in `src` nessuno lo imposta», copia con `ashpd` (§3) | Kosmos lo imposta in `system.rs:70` (lettura `gdbus` del portale, `system.rs:59-66`); **e gpui-base 0.11 lo fa già da sé**: `gpui_base::init` chiama `reduce_motion::init` (`lib.rs:250`) che chiama `apply_system_reduce_motion` (`reduce_motion.rs:49-50`), con `ashpd` già fra le sue dipendenze Linux |
| `TextViewMotion` (streaming) da copiare (base-text) | c'è: `src/text/stream_fade.rs:28`, riesportata in `lib.rs:199`; il `Markdown` di Kosmos usa già il `TextView` di gpui-base (`components/markdown.rs:6`) |
| `PlotAppear`, `PathCache` da copiare (base-plot) | ci sono: `src/plot/appear.rs:32`, `src/plot/path_cache.rs` |
| `OtpInput`, `MaskPattern` da copiare (input) | ci sono: `src/otp_input.rs:165` (e `gpui-component 0.11` `src/input/otp_input.rs:22`), `src/input/base/mask_pattern.rs:78` |
| Popup annidati: registro da portare (base-popover) | il registro c'è (`GlobalState::register_deferred_popover`, `global_state.rs:175`, pubblico) ma la domanda `has_deferred_popover_after` è `pub(crate)` (`global_state.rs:154`, uguale in 1.0): da fuori non si usa |
| `live_region` assente (base-virtual-list-a11y, cercato solo in `crates/base`) | esiste in 1.0: `crates/component/src/live_region.rs` (171 righe, `LiveRegion` a `:40`); **non** c'è in 0.11 |
| `frozen_rows`, `multi_sort` mancano in 0.11 (component-table) | confermato: 0 occorrenze in `gpui-component 0.11.0` `src/table/state.rs`, 36 nella fonte |

Per questo molte voci sotto sono **«uso dalla base 0.11»** (avvolgere coi token un tipo che c'è già, nessuna copia, nessuna
attribuzione) invece di «copia». Il difetto del confronto è la voce 01: va corretto prima della prossima ricognizione su
gpui-kit (RC-06, vigilanza mensile).

Domanda delle app (letta nei repo; il confronto automatico dà quasi ovunque «—»):

| app | dove | cosa mostra |
|---|---|---|
| Athena | `apps/athena-desktop/src/screens/search/ask.rs:101` | `Markdown` per la risposta di un modello: lo streaming a dissolvenza servirebbe qui (che la risposta arrivi a pezzi: **non verificato**) |
| Athena | `apps/athena-desktop/src/screens/study/studio_panel.rs:210`, `screens/study/mod.rs:49` | `OutputList` e `ChatMessage`: liste a righe di altezza diversa, oggi non virtualizzate (`components/chat_panel.rs:109` mette tutti i messaggi in uno `ScrollArea`) |
| Riftgate, Iris, Atlas | — | nessuna domanda vista per queste famiglie; Atlas non dipende da gpui-kit né da Kosmos (nessun `Cargo.toml` con `gpui` o `kosmos`) |

## Valore

valore = (1 + D) × G × 100 ÷ C, con D = app con domanda vista (0-2), G = genericità (1 una sola app, 2 una famiglia di
componenti, 3 ogni vista o ogni ricognizione), C = righe stimate di codice più test. Le stime di costo sono stime, non misure.
Strade: **uso dalla base 0.11** (si avvolge un tipo di `gpui_kit::base` che c'è già), **copia con attribuzione**,
**clean-room** (nessuna riga copiata), **salto** (solo con gpui-kit 1.0).

| # | proposta | valore | D | G | C | strada | licenza | rischio |
|---|---|---|---|---|---|---|---|---|
| 01 | `confronta.py`: gpui-base 0.11 fra le basi (`confronta.py:144-146`), test che `DockArea` e `VirtualList` escano «in-base»; rigenerare `confronto.*` di questa cartella | 20,0 | 0 | 3 | 15 | — (script di Kosmos) | — | basso; cambia i conteggi di `MISURA.md` di RC-03 e RC-04 |
| 02 | Movimento ridotto: Kosmos smette di rileggere `reduced-motion` con `gdbus` (`system.rs:59-70`) e usa `gpui_kit::base::set_reduce_motion_preference` (`Reduce`/`Allow` quando l'app forza, `System` quando segue): una sola fonte, macOS e Windows inclusi, ascolto continuo su Linux | 7,5 | 0 | 3 | 40 | uso dalla base 0.11 (`reduce_motion.rs:49-68`, `lib.rs:164-165`) | — | medio: oggi due scrittori dello stesso flag (base all'avvio, poi Kosmos); va provato che `KOSMOS_REDUCED_MOTION=1` della vetrina (`examples/vetrina/main.rs:90`) vinca ancora |
| 03 | `Markdown::streaming`: testo che cresce con `push_str` e caratteri nuovi in dissolvenza (`TextViewMotion`), durate da `Motion`, zero con movimento ridotto | 7,5 | 1 | 2 | 80 | uso dalla base 0.11 (`text/stream_fade.rs:28`, `TextViewState::push_str`) | — | basso; serve sapere se Athena riceve la risposta a pezzi |
| 04 | Accordion più accessibile: `AccordionItem::disabled`, `AccordionItem::level` con ruolo `Heading`, `Region` sul corpo e `Group` sulla radice, `keep_mounted` (`components/collapse.rs:86-190`, oggi solo `Role::Button` a `:125`) | 3,8 | 0 | 3 | 80 | clean-room (proprietà e ruoli: fatti, nessuna riga) | — | basso; baseline di `albero.py` da aggiornare |
| 05 | `LiveRegion`: testo annunciato dai lettori di schermo quando cambia (`Role::Status`, `accesskit::Live` polite/assertive), poi usato da `Toast` e dal conteggio della palette | 2,5 | 0 | 3 | 120 | **copia con attribuzione** di `crates/component/src/live_region.rs:1-171` (test inclusi); compila su gpui-pre 0.3.14: `Element::write_a11y_info` (`element.rs:121`) e `accesskit` riesportato (`gpui.rs:5`) ci sono | Apache-2.0 | basso; con gpui-kit 1.0 si potrebbe usare quella della fonte e togliere la copia |
| 06 | Lista virtuale ad altezza variabile per `ChatPanel` e `OutputList` (oggi tutti i figli in `ScrollArea`, `chat_panel.rs:109`), con `scroll_to_bottom` differito | 2,7 | 1 | 2 | 150 | uso dalla base 0.11 (`virtual_list.rs:139`, `VirtualListScrollHandle`) oppure `list`/`ListState` di GPUI (già nel prelude, `prelude.rs:19-20`): scelta nella voce, con misura | — | medio: misura prima/dopo con `KOSMOS_FRAME_STATS` su 1.000 messaggi (D32); le altezze vanno misurate o stimate |
| 07 | Popup annidati nel `Popover` di Kosmos: un clic in un menu o una select aperti dal contenuto non chiude il popover (oggi `on_mouse_down_out` chiude sempre, `panels/popover.rs:151-157`) | 2,0 | 0 | 3 | 150 | registro dei popup in `overlays/presence`: **copia con attribuzione** di popover.rs:79-97 e 446-468 e di `GlobalState::has_deferred_popover_after` della fonte, o clean-room; da gpui-base non si può usare (`pub(crate)`, `global_state.rs:154`) | Apache-2.0 | medio: tocca menu, select e context menu di Kosmos (devono registrarsi) |
| 08 | `Field::mask(pattern)` e componente `Otp` (celle da `Shape::inner`, colori da `Palette`, focus da `interact`, testi da `Labels`) | 2,0 | 0 | 2 | 100 | uso dalla base 0.11 (`MaskPattern`, `OtpInput`/`OtpState`) | — | basso; nessuna domanda vista: da fare con la prima app che la chiede. `Otp` è un componente nuovo: regola agy normale |
| 09 | Grafici: apparizione a scaglioni (`staggered`) e scope che non la rigioca nelle liste virtuali | 1,7 | 0 | 2 | 120 | uso dalla base 0.11 (`plot/appear.rs:32`) o copia di `staggered`; durate da `Motion` (non da `PlotMotion` del tema di gpui-base) | — / Apache-2.0 | basso; `plot/chart/view.rs:70` ha già un'apparizione a clip |
| 10 | Cache dei tracciati dei grafici per chiave di forma | 1,3 | 0 | 2 | 150 | uso dalla base 0.11 (`plot/path_cache.rs`) | — | **misura prima**: nessuna evidenza che la tessellazione pesi in Kosmos |
| 11 | Tabella: righe congelate, ordinamento multiplo con priorità, `scroll_to_row` differito nel `DataTable` di Kosmos (`data/table.rs:154`) | 1,0 | 0 | 2 | 200 | **salto** (in 0.11 non esistono; `TableRowCells` non è portabile da solo, la scheda lo misura) | — | dipende dalla decisione sul salto |
| 12 | `DockArea` con un renderer di Kosmos (maniglie, schede e indicatore di rilascio dai token), `SideDock` come primo caso | 0,1 | 0 | 2 | 1500 | uso dalla base 0.11 (`dock/dock_area.rs:99`, `DockAreaRenderer`) | — | alto rispetto alla domanda (zero); rinviata finché un'app non chiede pannelli riordinabili |
| 13 | Sankey | 0,2 | 0 | 1 | 1300 | uso dalla base 0.11 (`plot/shape/sankey.rs`) o salto; la fonte cita d3-sankey (BSD-3) come riferimento | — | rinviata: nessuna domanda |
| — | FocusTrap | — | — | — | 0 | già coperto: Kosmos usa `FocusTrapElement` di gpui-base (vedi sopra) | — | — |
| — | Evidenziazione dei completamenti (`highlight_prefix` e simili) | — | — | — | 0 | già in gpui-base 0.11 (note di rilascio 0.8); nessun campo di completamento in Kosmos lo chiede | — | — |
| — | Editor di codice, LSP, host di geometria per WYSIWYG (`editor_host`, `caret`) | — | — | — | 0 | non portare: nessuna domanda; `math_edit` di Kosmos ha il suo modello | — | — |

Ordine consigliato: 01 subito (difetto dello strumento); 02 e 03 (basso costo, una sola fonte); 04 e 05 insieme
(accessibilità, `interact`); 06 con la misura; 07 alla prima segnalazione di un popup annidato; 08-13 rinviate o legate al salto.

## Regole comuni alle voci

- **Solo token**: colori da `Palette`, durate da `Motion` (zero con movimento ridotto, K-05), distanze da `Space`, raggi
  da `Shape`; nessun `rgb(`, `px(N)` o `Duration::from_millis(` nel componente (`style_guard`). Focus, ruolo, etichetta,
  hover e pressione solo da `components/interact` (`interact_guard`); overlay nuovi con `presence` (`presence_guard`).
  Testi per l'utente solo in `src/labels.rs` (it ed en, `labels_guard`). Un tipo di gpui-base usato così come è disegna
  con il `Theme` di gpui-base: si passa lo stile dai token (come `TextViewStyle` in `components/markdown.rs:81`), mai i
  suoi default.
- **Copia con attribuzione** (voci 05 e 07): in testa al file che riceve il codice, «Parti derivate da gpui-kit
  (https://github.com/longbridge/gpui-kit, rev 370ff117f755, `<file della fonte>`), Copyright 2024 - 2026 Longbridge,
  Apache License 2.0; modificato per Kosmos (token, `interact`, `Labels`)»; e la riga in **`THIRD-PARTY.md`** nella radice
  di Kosmos, da creare con la prima voce di copia (colonne: componente Kosmos, file Kosmos, fonte, rev, file della fonte,
  licenza, copyright, «modificato»). Il testo Apache-2.0 c'è già in `LICENSE-APACHE` di Kosmos; la fonte non ha `NOTICE`,
  quindi nulla da riportare. Se `THIRD-PARTY.md` nasce prima con la voce RCP-gpui-kit-command-01, si aggiunge una riga.
- **Uso dalla base 0.11**: nessuna copia, nessuna attribuzione (è una dipendenza); il tipo resta legato alla versione
  esatta di gpui-kit, e al salto si ricontrolla.
- **Regola agy** (`CLAUDE.md`, «Fatto per una voce UI»; README della ricognizione, §Rischi): per un componente copiato o
  avvolto da gpui-kit far «creare» la UI ad Antigravity non ha senso. Proposta, **da confermare dal proprietario**:
  eccezione per le voci di porting (05, 07, 09), che restano con catture nei due temi e mono, a 1280 e 760 px, e tavola
  dove c'è un mockup. `Otp` (08) e il renderer del dock (12) sono aspetto nuovo: regola agy normale.
- **Clean-room** qui non è obbligatoria (fonte `copiabile`); vuol dire solo nessuna riga copiata. `somiglianza.py` non serve.

## Salto 0.11 → 1.0

**Cosa cambia sotto.** 1.0 passa il motore di default da `gpui-pre 0.3.14` alla GPUI ufficiale autonoma `gpui =0.3.0`
(`zed-industries/gpui`; commit 8ee238fc «migrate the default runtime to official standalone GPUI», fonte `Cargo.toml:63-66`),
GPUI Fast da 0.1.19 a 0.1.23 (`Cargo.toml:73`). In mezzo ci sono 0.12 e 0.13: 508 commit da `v0.11.0` a `v1.0.0`, +57.904
e -5.967 righe in `crates/base/src` e `crates/component/src`.

**Tipi di 1.0 che Kosmos oggi rifà a mano o non ha** (pubblici in 1.0, assenti in 0.11, contati sui sorgenti): in base 20,
in component 6. Quelli che contano per Kosmos:

| tipo di 1.0 | in Kosmos oggi |
|---|---|
| `LiveRegion` (`component/src/live_region.rs:40`) | niente (voce 05 lo copia anche senza salto) |
| `frozen_rows`, `multi_sort`, `scroll_to_row` di `TableState` | niente; `data/sort.rs:32` `sort_order` ordina per una colonna sola |
| `SettingsState`, `SettingSection` (`component/src/setting/settings.rs:410, 536`) | fatto a mano: `modules/settings_form.rs`, `modules/settings_schema/`, `modules/settings_controls.rs`, `components/setting_line.rs` (1.252 righe in tutto); non si sostituisce (lessico e `Labels` di Kosmos), al più si allinea |
| `A11yDisabled` / `A11yDisabledExt` (`base/src/a11y_disabled.rs:13, 28`) | `components/interact/mod.rs:158` porta già lo stato disabilitato |
| `ValueMapping` (`base/src/value_mapping.rs:13`, slider a scala) | niente; `components/slider.rs:7` riesporta `SliderState` senza scala |
| popup oltre la finestra (`set_popups_beyond_window`), `TOP_PRIORITY`, `layer_priority` | niente |
| `SpellChecker`, `InlayHintProvider`, `LineDecorationProvider` | non serve |

Più 508 commit di correzioni (focus dei dialoghi, popover, tabelle, input, testo) che Kosmos riceverebbe gratis: non contate una per una.

**Rotture d'API attese** (misurate per nome e firma sui sorgenti, nessuna build):

- GPUI: fra `gpui-pre 0.3.14` e `gpui 0.3.0` sparisce un solo simbolo pubblico (`should_truncate_line`, non usato), 16 firme
  diverse (mappe da `HashMap` a `FxHashMap` nel registro delle azioni, `scheduler` → `gpui_scheduler`, `request_measured_layout`
  di `taffy.rs` interno; quella di `Window`, usata da `components/balanced_text.rs:83`, resta uguale), 32 nuovi. `ShapedRun::glyphs`
  diventa `ShapedGlyphs`: lo usa solo uno spike di Athena (`apps/athena-desktop/src/spike/formule.rs:182`).
- gpui-kit: tutti i 94 simboli che Kosmos importa da `gpui_kit::base` e `gpui_kit::component` esistono in 1.0 (i 7 «assenti»
  dello script sono alias o varianti: `GcTable`, `KitTheme`…); idem i 20 di Athena e i 26 di Riftgate. `ThemeColor` ha gli
  stessi 135 campi (`component_colors.rs` non cambia). Firme cambiate: `Slider::scale(SliderScale)` → `mapping(ValueMapping)`
  (Kosmos non chiama `scale`), `title` e `description` di `Dialog`, `AlertDialog`, `Sheet` chiedono `IntoElement + 'static`,
  `Combobox::set_items` usa `window`; il resto è aggiunta.
- Gli esempi della fonte dopo la migrazione aggiungono `extern crate gpui_kit as gpui;` (es. `examples/hello_world/src/main.rs:1`):
  serve dove una macro emette `::gpui::`; da provare su Kosmos e app.
- `docs/RENDERER.md` dà la strada B «solo upstream e su GPUI Fast» con `gpui-pre`: con 1.0 l'upstream diventa `zed-industries/gpui`
  e GPUI Fast resta opzionale; `RENDERER.md:130` dice già di rileggere R-08 se cambia il motore di default.

**Lavoro stimato sulle app** (rg dei punti che toccano tipi di gpui-kit; stima, non misura):

| repo | dipendenza oggi | file con `gpui_kit::component`/`base` | punti toccati da rotture | stima |
|---|---|---|---|---|
| Kosmos | `=0.11.0` | 44 file con `component`, 60 con `base`, 94 simboli distinti | nessuno per nome; `component_colors.rs` invariato | bump, compilazione, `verify.sh --full`, `regressione.sh` sui 3 temi: 1 sessione, più le differenze di pixel da rivedere |
| Athena | `=0.11.0`, kosmos `v2.0.0-alpha.18` | 40 file (42 righe), quasi tutti `component::input` | spike `formule.rs:182` | bump in sequenza dopo Kosmos, `regressione.sh --app`: mezza sessione |
| Riftgate | `=0.11.0`, kosmos `v2.0.0-alpha.18` | 97 file (128 righe), `component::input` 145 usi, `menu` 7 | nessuno per nome | come Athena, più il suo `CARGO_TARGET_DIR`: mezza sessione o una |
| Iris (`iris`, `iris-ui`) | `=0.11.0`, kosmos `rev d646c3c` (indietro rispetto ad alpha.18) | 0 (3 file con `gpui_kit::` di base) | nessuno | prima va portato all'ultimo Kosmos, poi bump: poco |
| Atlas | nessuna (non è un'app GPUI oggi) | 0 | — | 0 |

**Numero per decidere.** Guadagno diretto per Kosmos: 1 tipo con domanda generica (`LiveRegion`, che si copia anche
senza salto in 120 righe) e 3 funzioni di tabella senza domanda vista; tutto il resto che le schede chiamavano «nuovo»
c'è già in 0.11. Costo: ~2-3 sessioni (Kosmos più tre app in sequenza) e il rischio non misurato del cambio di motore
(GPUI ufficiale al posto di `gpui-pre`: API quasi uguale per nome, comportamento non provato). **Raccomandazione: non
saltare ora per i componenti; saltare quando serve una delle tre funzioni di tabella o quando gpui-kit 0.11 smette di
ricevere correzioni che servono**, e in quel momento farlo come voce di gruppo (un bump per tutte le app, come per S-02).
La decisione resta al proprietario: questa ricognizione non la prende.

## Dove le schede si contraddicono o restano «non verificate»

- FocusTrap: base-virtual-list-a11y la dà «mancante», base-popover dice che il `Popover` di Kosmos ha `focus_trap`.
  Verificato: Kosmos la usa da gpui-base in quattro file (tabella in testa).
- reduce_motion: la scheda dice «in `src` nessuno lo imposta» e propone di copiare 425 righe con tre dipendenze nuove.
  Verificato: `system.rs:70` lo imposta, e gpui-base 0.11 lo fa già all'avvio (voce 02).
- Le schede base-text, base-plot, base-virtual-list-a11y, input propongono «copia» di file che esistono in gpui-base 0.11:
  la causa è il difetto del confronto (voce 01), non le schede. Le loro descrizioni di comportamento restano valide.
- base-dock: «dipende da `gpui_component` (`ResizableState`…)»: non verificato, e non cambia la proposta (uso dalla base).
- `live_region`: la scheda l'ha cercata solo in `crates/base`; c'è in `crates/component` (verificato).
- `NOTICE` della fonte: «non verificato» in due schede; verificato assente nella radice.
- Non verificato e condiziona una voce: che Athena riceva le risposte a pezzi (voce 03); quante righe abbiano le chat e le
  uscite di Athena (voce 06); che il flag di gpui-base e quello di Kosmos non si scavalchino in modo diverso da quanto
  letto (voce 02); il comportamento di GPUI 0.3.0 ufficiale (nessuna build: le fasi 2-3 non compilano).

## Voci pronte

```json
[
  {
    "id": "RCP-gpui-kit-component-01",
    "descrizione": "scripts/ricognizione/confronta.py: aggiungere gpui-base-0.11.0 alle cartelle di base di default (confronta.py:144-146, oggi solo gpui-component e gpui-kit), così gli elementi di crates/base presenti in gpui-base 0.11 escono «in-base» e non «mancante» (180 su 208 in questa ricognizione). Poi rigenerare confronto.json e confronto.md di docs/ricognizioni/gpui-kit-component e annotare in MISURA.md i conteggi nuovi. Strada: script di Kosmos, nessuna licenza.",
    "prova": "test dello script (accanto a quelli di scripts/ricognizione): un catalogo con DockArea e VirtualList di crates/base esce «in-base»; confronto.md rigenerato con meno di 60 «mancante» in crates/base; python3 scripts/ricognizione/barriera.py docs/ricognizioni/gpui-kit-component e scripts/pubblico.sh escono 0",
    "esecutore": "sonnet",
    "dopo": [],
    "passes": false
  },
  {
    "id": "RCP-gpui-kit-component-02",
    "descrizione": "Movimento ridotto con una sola fonte: in crates/kosmos/src/system.rs Kosmos non rilegge più `reduced-motion` con gdbus (read_prefs e apply, system.rs:59-70) e chiama `gpui_kit::base::set_reduce_motion_preference` (`ReduceMotionPreference::Reduce`/`Allow` se `SystemOptions::reduce_motion` forza, `System` se segue). gpui-base 0.11 applica già la preferenza del sistema in `init` (lib.rs:250, reduce_motion.rs:49-50) su Linux, macOS e Windows. Contrasto e scala del testo restano letti come oggi. Strada: uso dalla base 0.11, nessuna copia, nessuna attribuzione.",
    "prova": "test: SystemOptions con reduce_motion Some(true) → cx.reduce_motion() vero anche dopo un cambio simulato del sistema; None → segue; KOSMOS_REDUCED_MOTION=1 cargo run --example vetrina con KOSMOS_SMOKE_SECS=3 senza transizioni (pagina Movimento); scripts/agent/verify.sh verde",
    "esecutore": "sonnet",
    "dopo": [],
    "passes": false
  },
  {
    "id": "RCP-gpui-kit-component-03",
    "descrizione": "Markdown in streaming (crates/kosmos/src/components/markdown.rs): un modo con stato in cui l'app aggiunge testo (`push_str` del TextViewState di gpui-base) e i caratteri nuovi compaiono in dissolvenza con `TextViewMotion` (gpui-base 0.11, text/stream_fade.rs:28); durate da `Motion` del tema (mai scritte), zero con movimento ridotto. Strada: uso dalla base 0.11, nessuna copia. Domanda: Athena apps/athena-desktop/src/screens/search/ask.rs:101 (risposta di un modello; che arrivi a pezzi va verificato nella voce). Una pagina di vetrina che simula lo streaming.",
    "prova": "test GPUI: tre push_str → testo reso uguale alla concatenazione; con reduce_motion la dissolvenza è nulla; catture con scripts/scatta.sh della pagina nei due temi e mono, a 1280 e 760 px; docs/catalogo rigenerato (python3 scripts/catalogo.py) e CHANGELOG; scripts/agent/verify.sh verde",
    "esecutore": "sonnet",
    "dopo": [],
    "passes": false
  },
  {
    "id": "RCP-gpui-kit-component-04",
    "descrizione": "Accordion di Kosmos più accessibile (crates/kosmos/src/components/collapse.rs:86-190): `AccordionItem::disabled(bool)` (clic e tasti spenti, colori disabilitati di Palette, stato via `interact`), `AccordionItem::level(u8)` con ruolo Heading attorno al bottone, ruolo Region sul corpo, Group sulla radice, `keep_mounted` per il corpo chiuso. Ruoli solo da `components/interact` (servono i ruoli Heading, Region, Group se mancano). Strada: clean-room (proprietà e ruoli osservati nella fonte, nessuna riga copiata), nessuna attribuzione.",
    "prova": "test sul dump di kosmos::inspect: ruoli Group/Heading/Region, livello, disabilitato, stato espanso; python3 scripts/albero.py sulla pagina della vetrina con l'accordion senza difetti nuovi; catture nei due temi con KOSMOS_FORCE_STATE=disabled; scripts/agent/verify.sh verde",
    "esecutore": "sonnet",
    "dopo": [],
    "passes": false
  },
  {
    "id": "RCP-gpui-kit-component-05",
    "descrizione": "`LiveRegion` in Kosmos (file suo, es. crates/kosmos/src/components/live_region.rs): testo che i lettori di schermo annunciano quando cambia, ruolo Status, `accesskit::Live` polite di default e `assertive()`; nessuno stile proprio oltre ai token di testo. Poi usato dal Toast di Kosmos e dal conteggio dei risultati della CommandPalette. Strada: copia con attribuzione di crates/component/src/live_region.rs:1-171 di gpui-kit rev 370ff117f755, Apache-2.0, Copyright 2024 - 2026 Longbridge: commento in testa con fonte, rev, licenza e «modificato per Kosmos», riga in THIRD-PARTY.md nella radice (crearlo se non c'è). Compila su gpui-pre 0.3.14 (Element::write_a11y_info e accesskit riesportato ci sono). Regola agy: eccezione per porting da confermare dal proprietario; catture comunque.",
    "prova": "i tre test della fonte riportati (etichetta e valore, testo vuoto, assertive); test GPUI: Toast mostrato → nodo Status con live polite nel dump di kosmos::inspect; THIRD-PARTY.md con la riga; docs/catalogo rigenerato e CHANGELOG; scripts/agent/verify.sh verde",
    "esecutore": "sonnet",
    "dopo": [],
    "passes": false
  },
  {
    "id": "RCP-gpui-kit-component-06",
    "descrizione": "ChatPanel e OutputList virtualizzati con righe di altezza diversa (oggi tutti i figli in uno ScrollArea, crates/kosmos/src/components/chat_panel.rs:109): solo le righe visibili, `scroll_to_bottom` differito al prepaint, spazio fra righe da `Space`. Strada: uso dalla base 0.11 (`gpui_kit::base::v_virtual_list`, virtual_list.rs:139, `VirtualListScrollHandle`) oppure `list`/`ListState` di GPUI (prelude.rs:19-20): la voce sceglie con la misura e lo dice nel rapporto. Nessuna copia. Domanda: Athena apps/athena-desktop/src/screens/study/studio_panel.rs:210 e screens/study/mod.rs:49.",
    "prova": "misura prima/dopo con KOSMOS_FRAME_STATS=1 su una pagina di vetrina con 1.000 messaggi (docs/MISURE.md, regola D32); test GPUI: scroll_to_bottom dopo un messaggio aggiunto prima del disegno mostra l'ultimo; catture nei due temi; scripts/agent/verify.sh verde",
    "esecutore": "sonnet",
    "dopo": [],
    "passes": false
  },
  {
    "id": "RCP-gpui-kit-component-07",
    "descrizione": "Popup annidati nel Popover di Kosmos (crates/kosmos/src/panels/popover.rs:151-157 chiude a ogni clic fuori): un registro dei popup aperti in overlays/presence; un menu, una select o un context menu aperti da dentro un popover si registrano, e il clic dentro di loro non chiude il popover; il clic fuori da entrambi li chiude tutti. Strada: copia con attribuzione della logica di popover.rs:79-97 e 446-468 e di GlobalState::register_deferred_popover/has_deferred_popover_after (crates/base/src/global_state.rs) di gpui-kit rev 370ff117f755, Apache-2.0, Copyright 2024 - 2026 Longbridge, commento «modificato» e riga in THIRD-PARTY.md; oppure clean-room dalla scheda base-popover (la voce dice quale). gpui-base 0.11 non basta: has_deferred_popover_after è pub(crate). Da eseguire alla prima segnalazione di un popup dentro un popover in un'app.",
    "prova": "test GPUI riscritti dai casi della fonte (popover.rs:618-660: clic nel popup annidato non chiude, fuori chiude entrambi; :484-511: registro rilasciato se l'innesco sparisce); i test esistenti di panels/popover_tests.rs verdi; scripts/agent/verify.sh verde",
    "esecutore": "sonnet",
    "dopo": [],
    "passes": false
  },
  {
    "id": "RCP-gpui-kit-component-08",
    "descrizione": "`Field::mask(pattern)` (telefono, data, codici) con `MaskPattern` di gpui-base 0.11 (input/base/mask_pattern.rs:78) e componente `Otp` sopra `OtpInput`/`OtpState` di gpui-base 0.11 (otp_input.rs:165): celle con raggio `Shape::inner`, colori da Palette, focus e anello da `interact`, etichette da `Labels`, spazi da `Space`. Strada: uso dalla base 0.11, nessuna copia. `Otp` è aspetto nuovo: regola agy normale (`agy-ui costruisci --componente`). Da eseguire solo quando un'app lo chiede (nessuna domanda vista il 2026-12-19).",
    "prova": "test: maschera telefono applicata e tolta; Otp con 6 celle, incolla di 6 cifre, Backspace torna alla cella prima; catture nei due temi e mono, stati focus e invalid; docs/catalogo rigenerato e CHANGELOG; scripts/agent/verify.sh verde",
    "esecutore": "sonnet",
    "dopo": [],
    "passes": false
  },
  {
    "id": "RCP-gpui-kit-component-09",
    "descrizione": "Grafici di Kosmos: apparizione a scaglioni per marchio (barre, punti) e scope che ricorda i grafici già apparsi, così una riga di lista virtuale che torna in vista non rigioca l'animazione. Modulo suo (es. crates/kosmos/src/plot/appear.rs), non dentro plot/chart/view.rs. Durate e curva da Motion (mai PlotMotion del tema di gpui-base), zero con movimento ridotto. Strada: uso dalla base 0.11 di PlotAppear (plot/appear.rs:32) se la sua temporizzazione accetta i token di Kosmos; altrimenti copia con attribuzione di `staggered` (appear.rs della fonte, con i suoi test) e riga in THIRD-PARTY.md.",
    "prova": "test di staggered (ultimo marchio finisce con l'animazione, spread limitato) e dello scope; catture della pagina Grafici nei due temi con KOSMOS_MOTION_LOOP=1; KOSMOS_FRAME_STATS prima/dopo; scripts/agent/verify.sh verde",
    "esecutore": "sonnet",
    "dopo": [],
    "passes": false
  }
]
```

Le proposte 10-13 non hanno voce: 10 chiede prima una misura, 11 dipende dal salto, 12 e 13 non hanno domanda.
