# Dove ci collochiamo: Kosmos tra gli stack UI, aggiornamento del 2026-11-24

Rifà la parte «Collocazione di Kosmos» di `~/repos/kosmos/docs/analisi-2026-11-23/stack.md`. Nessun file di Kosmos modificato.
Convenzioni: **[V]** letto alla fonte oggi (API crates.io, GitHub, npm, sorgente di Kosmos al commit `b0dfef5`); **[I]** inferenza o conoscenza generale non verificata oggi; **[N]** non trovato.
«Kosmos 23/11» = tag `v2.0.0-alpha.1` (`0693440`, chiusura di F0), verificato con `git grep` su quel tag. «Kosmos oggi» = `b0dfef5` (24/11, F1 a metà).

## 1. Novità degli stack dal 23/11 (fonti)

| Stack | Versione e data [V] | Novità e feature passive | Fonte |
|---|---|---|---|
| `gpui-kit` / `gpui-component` (stessa release; il repo è stato spostato, 301) | **0.11.0, 2026-11-23**, ancora l'ultima; cadenza settimanale (0.10.0 il 16/11, 0.9.1 il 9/11) | 0.11: X11 diventa feature, `chrono`→`jiff` in Calendar/DatePicker, input con lista di suggerimenti, `SelectableText`, scrollbar a sinistra, nuovi fix di accessibilità. 0.10: layout RTL globale, preferenza esplicita di movimento ridotto, roving nei Tabs, `Checkbox::indeterminate`, `NumberInput` con stepper | https://api.github.com/repos/longbridge/gpui-kit/releases/tags/v0.11.0 · …/v0.10.0 · https://crates.io/api/v1/crates/gpui-kit |
| `gpui-pre` (GPUI) | **0.3.14, 2026-11-23**; `gpui` ufficiale fermo a 0.2.2 (2025-10-22) | Il 23/11 sono entrati: **cache dei nodi di layout fra i frame (#67222, in stack.md era «aperta»)**, catene di animazioni con frame cap proprio (#67371), fix panic su catene più corte (#67377), spinner che si ridisegna solo se cambia il glifo (#67261), fattore di scala dei font desktop su Linux (#66828). Il 22/11 native views su macOS (#67311, #67316). Xtask di pubblicazione su crates.io fuso il 20/11 (#67278): la pubblicazione ufficiale sta tornando | https://api.github.com/repos/zed-industries/zed/commits?path=crates/gpui · https://api.github.com/repos/zed-industries/zed/issues/67222 |
| AccessKit in GPUI | accesskit 0.25.2 (2026-10-25) | I cinque bug citati in stack.md (#66690, #66730, #67304, #67305, #66691) sono **tutti ancora aperti** il 24/11. Nessun lettore di schermo provato da me | https://api.github.com/repos/zed-industries/zed/issues/66690 (e gli altri) |
| Blur di backdrop per elemento in GPUI | non nel main | #63780 chiusa senza merge (2026-09-04), #59026 (primitiva DirectX) chiusa (2026-06-10). Resta il blur di finestra (Wayland) | https://api.github.com/repos/zed-industries/zed/issues/63780 |
| GPUI Fast | **v0.1.19, 2026-11-23** (v0.1.18 lo stesso giorno, la pubblicazione di 0.1.18 si era fermata); 678 stelle | Sync con Zed `f126950`: **riscrittura del renderer di Zed** (clipping manuale, nuovo rendering dei path, batching, depth buffer, approssimazione delle ombre di Levien), portata sui backend wgpu/Metal/DirectX; strati in cache, clip arrotondati e scroll layer restano; NativeView incluso | https://api.github.com/repos/longbridge/gpui-fast/releases/tags/v0.1.19 |
| Rune (`anomalyco/rune`) | nessuna release (si fissa una rev di `dev`); 7.895 stelle; MIT; push del 24/11 05:17; decine di commit in 24 ore (perf Linux, fallback GPU, Windows, web) | Il README mostra ora `rune-kit` (componenti), effetti (`rune-fx`, «liquid metal»), `El::backdrop_blur`; il PLAN dà `Backdrop` come **«Built»** e `UberQuad` con gradienti Oklab fino a 16 fermate come «Built». Patch di `accesskit_windows/macos/atspi_common` nel `[patch.crates-io]` obbligatorio; la PR non si accettano. **Non ho trovato in CHANGELOG nessuna menzione di accessibilità verificata con un lettore di schermo** [N] | https://raw.githubusercontent.com/anomalyco/rune/dev/README.md · …/PLAN.md · …/CHANGELOG.md · https://api.github.com/repos/anomalyco/rune/commits |
| Slint | **1.19.0 (2026-11-16), 1.19.1 (2026-11-23)** | 1.19.1: «plugin AI» (in Codex e Claude Code l'agente compila e rende il codice Slint e rivede uno screenshot), il crate `slint` include una skill per agenti, `Window.take_snapshot()` in Python, fix `Spinner`, `ListView`, input IME Qt. Licenza GPL-3.0 o commerciale/royalty-free (GitHub: NOASSERTION) | https://raw.githubusercontent.com/slint-ui/slint/master/CHANGELOG.md · https://api.github.com/repos/slint-ui/slint/releases/tags/v1.19.0 |
| egui | 0.37.0 (2026-10-15), invariata; 32,5k stelle | Qualsiasi glifo di sistema (emoji, non latino), `CompletionPopup`, **sistema sperimentale di temi** (`StyleProvider`, feature `experimental`). README: AccessKit di default in eframe, API native «su Windows e macOS» (Linux non dichiarato) | https://api.github.com/repos/emilk/egui/releases/tags/0.37.0 · https://raw.githubusercontent.com/emilk/egui/main/README.md |
| Iced | 0.14.0 (2025-12-07), invariata; 32,1k stelle | Nessuna release in 11 mesi. Accessibilità: PR #1849, #552 ancora aperte (le issue dedicate non sono chiuse) | https://crates.io/api/v1/crates/iced · https://api.github.com/search/issues?q=repo:iced-rs/iced+accessibility+in:title |
| Dioxus | 0.8.0-alpha.3 (2026-10-16), invariata | `rsx!` espanso in API builder const; Dioxus Native su Blitz 0.3.0-beta.3; fix `set_focus`/`scroll_to` | https://api.github.com/repos/DioxusLabs/dioxus/releases |
| Freya | **0.5.4 (2026-11-22)** e 0.6.0-alpha.2 (stesso giorno) | Release frequenti, AccessKit (da stack.md); dettagli non letti [N] | https://crates.io/api/v1/crates/freya |
| Xilem / Makepad / Floem | Xilem 0.4.0 (2025-10-29); Makepad `makepad-widgets` 1.0.0 su crates.io (2025-05-13) ma repo attivo (push 2026-11-22); Floem 0.2.0 (2024-11-14) | Nessuna novità di release. Xilem: push 22/11, 5,6k stelle | crates.io, api.github.com |
| Tauri | **2.12.7 (2026-11-18)**; 113k stelle | Webview di sistema: tutta la resa e l'accessibilità del browser (WebKitGTK su Linux: [I]) | https://api.github.com/repos/tauri-apps/tauri/releases |
| Web (npm, ultima) | React 19.3.1, Tailwind 4.3.5, `@radix-ui/react-dialog` 1.3.1, `@base-ui/react` 1.9.0, CLI `shadcn` 4.23.0 | Radix/Base UI: focus, roving, `Presence` e ARIA già dentro | https://registry.npmjs.org/ (per pacchetto) |

Correzioni a stack.md: (a) la cache di layout #67222 è fusa; (b) Kosmos non è più su `=0.7.0` ma su `=0.11.0` (`Cargo.toml`); (c) Slint 1.19.1 è uscita il 23/11 con le skill per agenti; (d) Rune ha oggi componenti (`rune-kit`) e `Backdrop` costruito, non solo pianificato.

## 2. Verifiche sul codice di Kosmos (`crates/kosmos/src`)

| Affermazione | Esito | Prova |
|---|---|---|
| Scala di spaziatura a token con densità | **Vera** | `tokens/space.rs`: 13 passi `s0_5…s12`, `comfortable`/`compact`. `tests/style_guard.rs::spacing_ratchet`: spaziature libere = 0 in tutti i 61 file dell'elenco; restano 272 altre misure `px(N)` (geometria, voce P-15). `sp.s` usato in 429 punti (0 sul tag 23/11) |
| Nucleo di interazione con focus | **Vera, con residui** | `components/interact/mod.rs`: `Control` sopra il `Button` di gpui-base (`track_focus`, `tab_index`, `.role(..)`, anello fuori dal layout con `focus_ring_w/gap` dei token, hover e pressione animati, disabilitato annunciato, stato forzato per le catture). 57 `Control::new` nella libreria. `tests/interact_guard.rs`: restano 23 siti grezzi (`.on_click(`, `.hover(`, `.cursor_pointer(`, `tab_index`, `.role(`, `aria_`) in 11 file. `tab_index` fuori dal nucleo: 0; `.track_focus` in 11 file (moduli, overlay) |
| Uscite animate di menu, sheet, popover, ecc. | **Vera** | `overlays/presence.rs` (sopra `gpui_kit::base::Presence`, durata e curva da `Motion`, istantaneo con movimento ridotto); `tests/presence_guard.rs` vieta `with_animation` fuori da lì (`with_animation` nella libreria: 7 usi, 19 riferimenti a presence); test headless in `overlays/*_tests.rs` e `panels/*_tests.rs` (popover, hover card, menu, sheet, context menu) |
| Tema chiaro/scuro/alto contrasto, scala del testo | **Vera su Linux** | `system.rs` legge dal portale freedesktop con `gdbus` (movimento ridotto, contrasto, scala); `presets/high_contrast.rs` con test `high_contrast_contrast`; 6 test di contrasto in `presets/tests.rs`. macOS e Windows: non coperti (nessun ramo) |
| Tipografia: titoli bilanciati, selezione, `line_clamp`, Link, Markdown | **Vera** | `components/balance.rs`, `balanced_text.rs`; `text.rs` con `SelectableText` di gpui-base; misura 0,030 ms a titolo (`MISURE.md` §P-11) |
| Spinner, Pagination, Stepper, `Button::loading` | **Vera** | `components/spinner.rs`, `pagination.rs`, `stepper.rs` |
| «Tracking» | **Falsa se letta come applicata**: è un campo del token (`TypeStyle.tracking`, `tokens/type_scale.rs:13`) ma nessun componente lo applica (nessun `letter_spacing` in `src`, `paint_glyph` non usato). Voce R-07 di F2, non fatta |
| Effetti blur, radiale, conico | **Assenti**: nessun `radial`, `conic`, `backdrop` in `src` (i 67 riscontri di `blur` sono `blur_radius` di ombre e `on_focus_out`). Non esiste `kosmos::fx` né `kosmos-core` (`ls crates` → solo `kosmos`). Esiste solo l'esempio `examples/fx_spike` |
| Accessibilità | **Parziale, non provata con un lettore di schermo** | Ruolo, etichetta e stato passano da `Control` (57 siti) e da `.role(` nel popover; ma P-06 (etichette in `Labels`, guardia, prova con AT) non è fatta, e `inspect.rs` dichiara che l'albero AccessKit di gpui si attiva solo con un client AT-SPI e copre pochi elementi. I bug aperti di GPUI (#66690, #67305…) valgono anche per Kosmos |
| Transizioni complete, scrollbar a token, layout animato | **Non fatte**: P-05, P-06, P-07, P-09, P-12, P-14 `passes: false` in `handoff/f1-fondamenta/voci.json`. `component_colors.rs` assegna i colori della scrollbar di gpui-component; `container_query`: 0 usi (P-14 bloccata) |
| Componenti dati | **Parziale**: tabella virtualizzata (`data/table.rs`), 46 tipi di grafico (`plot/`), calendario, albero (`tree/`, `Flattener`), `DataView`, `NetGraph`. **Mancano** Combobox, DatePicker, NumberInput, Radio, kanban, drop di file (P-13b, d, e, f non fatte; 0 riscontri in `src`) |
| Ergonomia per agenti | **Parziale**: `scripts/api.sh`, `kosmos::inspect` (albero JSON piatto, solo componenti strumentati), `scatta.sh`, `regressione.sh` (228 catture), 4 guardie (style, labels, interact, presence). `CATALOGO.md` 95 KB (~21,5k token, `MISURE.md` §KPI), nessun `llms.txt` né `docs/catalogo/`: A-01 è in F3 |
| Documentazione di stato | **Incoerente**: la tabella delle fasi in `PIANO.md` dice F1 «da fare», mentre 11 voci su 26 sono `passes: true` (P-01, P-02, P-02b, P-03, P-04a/b/c, P-08, P-11, P-13a, P-13c) |

KPI di `MISURE.md` §KPI fermi al 23/11 (nessuna riga dopo P-02): senza focus/ruolo 118/118, hover istantanei 33, px 658. Non rimisurati dopo P-04c, P-08, P-10: stima mia dal codice, hover istantanei fuori dal nucleo ora ≤ 14 (`grep '\.hover('`), siti `.on_click(` fuori dal nucleo 92 (di cui molti `// componente`).

## 3. Matrice per capacità (0-3)

Scala: 0 assente; 1 parziale o a mano, senza garanzia; 2 buono con lacune o non provato; 3 sistematico e garantito, al livello del meglio disponibile. Mezzi punti dove le prove sono miste.
**Kosmos** = ciò che un'app ottiene usando Kosmos senza scrivere stile (verificato nel codice). **Web** = React + Tailwind + Radix/shadcn (o Base UI). I voti dei concorrenti sono più deboli: basati su release note e README letti oggi dove citato, altrimenti **[I]**; due righe sono sicure perché verificate (a11y di Iced assente secondo Levien, riportata in stack.md; blur di Rune «Built» nel PLAN).

| Capacità | K 23/11 | **K oggi** | Web | gpui-kit 0.11 | Rune | egui | Slint | Iced |
|---|---|---|---|---|---|---|---|---|
| 1 Spaziatura a token | 0 | **3** | 3 | 1 | 2 | 1 | 2 | 1 |
| 2 Stati e transizioni | 1 | **2** | 3 | 2 | 3 | 1 | 3 | 1 |
| 3 Focus e tastiera | 1 | **2** | 3 | 2 | 2 | 2 | 2 | 1 |
| 4 Accessibilità | 0,5 | **1,5** | 3 | 2 | 1 | 1,5 | 2 | 0 |
| 5 Uscite animate | 0 | **2** | 3 | 2 | 2,5 | 0 | 1 | 0 |
| 6 Effetti (blur, gradienti, tracking) | 1 | **1** | 3 | 1 | 3 | 1 | 2 | 1 |
| 7 Componenti dati | 2 | **2** | 3 | 3 | 2 | 2 | 2 | 1 |
| 8 Tema chiaro/scuro/alto contrasto | 2 | **2,5** | 3 | 2 | 2 | 2 | 2 | 2 |
| 9 Ergonomia per agenti LLM | 2 | **2** | 3 | 2 | 3 | 2 | 2 | 1 |
| 10 Prestazioni | 2 | **2** | 1 | 2,5 | 2 | 2 | 2,5 | 2 |
| **Totale su 30** | 11,5 | **20** | 28 | 19,5 | 22,5 | 14,5 | 20,5 | 10 |

Motivazione dei voti di Kosmos (le righe dei concorrenti sono sotto, in nota):

1. **Spaziatura 0→3.** Prima ~460 letterali e nessuna scala; oggi scala `Space` con densità, guardia a cricchetto con 0 spaziature libere nella libreria. Non 3 per le app: Athena e Riftgate restano sul tag vecchio fino a F4 (1.308 catene `div` in Athena, KPI).
2. **Stati e transizioni 1→2.** Hover e pressione animati nel solo nucleo `Control`; P-07 (manopola dello Switch, ombra, ritardi dei tooltip da token) non fatta; 33 `.hover(` istantanei restavano sul tag, ora ≤ 14.
3. **Focus 1→2.** `tab_index`, anello e disabilitato in un solo punto; manca P-05 (roving in tutte le liste e menu, trappola del focus negli overlay, guardia «ogni cliccabile è raggiungibile»).
4. **Accessibilità 0,5→1,5.** Struttura presente, prova assente, bug di GPUI aperti. Web resta 3 (browser e ARIA nativi).
5. **Uscite 0→2.** Fatte per overlay; manca il layout animato (P-12: `Collapsible`, `Accordion`, riordino).
6. **Effetti 1→1.** Nessun progresso: F2 non iniziata. Il vantaggio dichiarato sul web non esiste ancora.
7. **Dati 2→2.** Pagination e Stepper aggiunti; mancano Combobox, DatePicker, NumberInput, Radio, kanban. gpui-kit grezzo ne ha di più (3) perché Kosmos non li riesporta.
8. **Tema 2→2,5.** P-10: segue il sistema, movimento ridotto, alto contrasto, scala del testo; solo Linux.
9. **Agenti 2→2.** Gli strumenti di verifica sono buoni (inspect, regressione, guardie), il catalogo è ancora un file unico da 21,5k token e senza `llms.txt`. Il web è 3 per i dati di addestramento [I] (nessuna misura pubblica, stack.md §3). Rune e Slint hanno mosso più di noi su questo punto.
10. **Prestazioni 2→2.** 1,27 ms di CPU per fotogramma (`RENDERER.md`, K-05) su lavapipe; nessuna misura su GPU vera. Web 1: RAM e avvio peggiori, ma i numeri pubblicati sono di parte (stack.md §6).

Note sui concorrenti: gpui-kit (release note 0.10 e 0.11: roving, movimento ridotto, RTL, AccessKit nel layer [V]; `gpui-base` con `Presence`; grande catalogo di componenti [V da stack.md]). Rune (README e PLAN [V]: springs, `Backdrop` e gradienti costruiti, `rune-kit`, ispettore e render headless; IME via winit incompleto e accessibilità non provata come in SPIKE-C [V]). Slint (animazioni dichiarative e stati nel DSL [I], skill per agenti [V]). egui (AccessKit di default [V]; nessuna uscita animata e stile base [I]). Iced (nessuna a11y in mainline secondo Levien [V via stack.md]; nessuna release in 11 mesi [V]). Dioxus e Tauri non hanno una riga: su resa, tema, focus, uscite e dati sono il web (3), su prestazioni 1 e su accessibilità dipendono dalla webview (Dioxus Native/Blitz è alpha). Freya (0.5.4, AccessKit), Xilem e Makepad non sono valutati nella matrice: nessun dato nuovo oggi.

## 4. Classifica

Sul totale: **Web 28 > Rune 22,5 > Slint 20,5 ≈ Kosmos oggi 20 ≈ gpui-kit 19,5 > egui 14,5 > Kosmos 23/11 11,5 ≈ Iced 10.** Kosmos è salito di 8,5 punti in un giorno, quasi tutto da F1.

**Sopra** (rispetto a ciò che c'è oggi, non a ciò che è pianificato):
- Spaziatura a token con guardia: sopra gpui-kit, Rune, egui, Slint, Iced; alla pari col web con Tailwind, e **sopra** il web perché lì le misure arbitrarie non sono vietate da una guardia [I].
- Guardie per costruzione (colori, durate, etichette, interazione, presenza) e catture di regressione: nessun concorrente letto oggi le ha pubblicate; Rune ha un linting simile solo come obiettivo del PLAN (stack.md §1).
- Su Iced e egui: accessibilità, uscite animate, coerenza fra le app.

**Alla pari:**
- gpui-kit grezzo su focus, a11y e uscite (Kosmos ci sta sopra e ne eredita i limiti); Slint su tema e uscite se si guarda solo ciò che è già misurato.

**Sotto:**
- **Web** su accessibilità, effetti, componenti dati, ergonomia per agenti, ecosistema.
- **Rune** su effetti (ha il blur di sfondo costruito e i gradienti nativi), uscite e stati continui, ergonomia per agenti (render headless, albero, `llms.txt`).
- **gpui-kit** sui componenti dati: Kosmos non riesporta Combobox, DatePicker, NumberInput, Radio.
- Slint su ergonomia per agenti (plugin AI, `take_snapshot`) e resa (gradienti nativi [I]).

## 5. Cosa manca per «superare HTML/CSS/React» (traguardi di `PIANO.md`)

Il traguardo è «superare», cioè voto ≥ 3 su tutte le capacità e batterlo dove il web non può. Oggi 20 su 30 contro 28 del web. Servono, in ordine di punti guadagnati per fatica:
1. **Chiudere F1** (+4 punti stimati): P-05 (focus completo, 2→3), P-06 (accessibilità con una prova su un lettore reale, 1,5→2,5 al massimo finché GPUI non chiude i suoi bug), P-07 (transizioni, 2→3), P-12 (layout animato, uscite 2→3), P-09 (scrollbar), P-13b/d/e/f (Combobox, DatePicker, NumberInput, Radio, kanban: dati 2→3). Il punto 4 non arriverà a 3 senza correzioni upstream: dipende da #66690, #67305 e gli altri.
2. **F2 per intero** (+2 punti): `kosmos-core`, `kosmos::fx` (gradienti radiali e conici, grana, vetro su sfondo noto), tracking applicato (R-07), pagina «Resa» con tavola contro un mockup HTML. Qui il web resta 3 e Rune è già 3: Kosmos arriva al 2,5 di «alla pari su ciò che è statico» e non oltre, perché il blur su contenuto vivo e l'opacità di gruppo sono ancora aperti (R-08, prova su GPUI Fast).
3. **F3** (+1): catalogo generato con `llms.txt`, primitive di layout, guardia riusabile dalle app, prova A/B con Sonnet e DeepSeek (traguardo 3: ≤ 10 chiamate, 0 errori da API inesistente).
4. **F4**: nulla del traguardo 4 (catene `div` sotto 1 ogni 100 righe) è misurabile finché le app non adottano 2.0.
5. **Per «superare» davvero** il web serve almeno una capacità dove vince in misura dimostrata: prestazioni e RAM (nessuna misura indipendente oggi, stack.md §6), cioè rimisurare su GPU vera (R-10) e confrontare con Tauri sulla stessa schermata. Senza questo, il massimo difendibile è «alla pari sulla resa statica, sopra nella coerenza garantita, sotto su accessibilità e ecosistema».
6. Rischio da nominare: Rune ha ritmo di decine di commit al giorno e già ora le capacità 5, 6, 9; è pre-release e non convive con GPUI (`RENDERER.md`), ma è il concorrente da rivalutare a ogni rilascio stabile (F4 lo prevede).

## 6. Le 10 cose da copiare di stack.md: stato al 24/11

| # | Cosa | Stato | Prova |
|---|---|---|---|
| 1 | Pin `gpui-kit` 0.11 | **Fatto** (S-02, 2026-11-23) | `Cargo.toml`: `=0.11.0`, ancora l'ultima su crates.io |
| 2 | `llms.txt`, un `.md` per componente, `llms-full.txt` | **Non fatto** (A-01, F3) | nessun `docs/catalogo/`, nessun `llms.txt`; `CATALOGO.md` unico da 95 KB. `scripts/api.sh` è un sostituto parziale (≤ 60 righe per simbolo) |
| 3 | Regole «non inventare API, leggi la fonte» | **Parziale** | `api.sh` e skill `usa-kosmos` esistono; la riscrittura sul catalogo nuovo è A-08 (non fatta) |
| 4 | Plugin per marketplace di Claude Code | **Non fatto** | nessun riferimento nel repo; la skill `usa-kosmos` è locale |
| 5 | Ispettore JSON, scene con fixture, rendering deterministico | **Fatto in parte** | `inspect.rs` + `scatta.sh --albero`, 228 catture di regressione, `KOSMOS_FORCE_STATE`; manca il socket, la gerarchia (nodi piatti in ordine di disegno) e i controlli non strumentati |
| 6 | Lint su movimento e bersagli sotto 44 pt | **Non fatto** (A-06) | i test di contrasto esistono (6 in `presets/tests.rs`), non quelli sui bersagli |
| 7 | Separare comportamento e stile (modello `gpui-base`) | **Fatto in gran parte** | `Control` e `Presence` poggiano su `gpui_kit::base`; cricchetto con 23 siti residui in 11 file |
| 8 | Benchmark per fotogramma come gate | **Parziale** | `KOSMOS_FRAME_STATS=1` e misure K-05 a mano; `scripts/fotogrammi.sh` (R-10) non esiste |
| 9 | Server MCP minimo sul catalogo | **Non fatto** | nessun MCP nel repo; manca anche la misura che stack.md chiedeva prima di adottarlo |
| 10 | Renderer A2UI per GPUI | **Non fatto, rinviato** | idea di lungo periodo; da verificare se A2UI abbia un renderer Rust (stack.md: nessuno all'11/11, non riverificato oggi) |

## 7. Non verificato e rischi

- Nessun test visivo o con lettore di schermo: i voti 4 sono giudizi sul codice e sulle issue aperte. Non ho eseguito `cargo test` né la vetrina.
- Voti dei concorrenti su stati, uscite, dati, ergonomia e prestazioni: in larga parte **[I]**; nessun benchmark indipendente esiste (stack.md §6). Slint (20,5) in particolare dipende da funzioni DSL che non ho riletto oggi.
- Per Tauri e Dioxus non ho verificato l'accessibilità su WebKitGTK; per Freya, Xilem e Makepad nessun dato nuovo.
- GitHub non ha mostrato il numero esatto di commit di Rune per oggi; «decine» viene dalle 25 voci lette fra le 01:40 e le 05:17.
- Il conteggio dei KPI di Kosmos dopo F1 è una mia stima da `grep`, non l'output di `scripts/kpi.py` (non lanciato: aggiunge una riga a `MISURE.md`).
- Verifica incrociata mancante: la tabella di `PIANO.md` (F1 «da fare») è in contrasto con lo stato delle voci; la correggo solo se me lo chiedi.
