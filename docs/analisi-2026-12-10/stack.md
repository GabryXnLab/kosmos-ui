# Dove ci collochiamo: Kosmos tra gli stack UI, aggiornamento del 2026-12-10

Rifà la parte «Collocazione di Kosmos» di `~/repos/kosmos/docs/analisi-2026-11-24/stack.md` con gli stessi criteri (10 capacità, scala 0-3, mezzi punti). Nessun file di Kosmos modificato (sola lettura: `git grep`, nessun `cargo`, nessun `kpi.py` perché aggiunge righe a `MISURE.md`).
Convenzioni: **[V]** letto alla fonte oggi (API crates.io, `gh api`/api.github.com, registry npm, raw README e CHANGELOG, sorgente di Kosmos al commit `1b0451b`, tag `v2.0.0-alpha.12`); **[I]** inferenza o conoscenza generale; **[N]** non trovato.
«Kosmos 24/11» = commit `b0dfef5` (F1 a metà). «Kosmos oggi» = `1b0451b` (10/12). Sono passati 16 giorni e 328 commit.

## 1. Novità degli stack dal 24/11 al 10/12 (fonti)

| Stack | Versione e data [V] | Novità del periodo | Fonte |
|---|---|---|---|
| `gpui-kit` / `gpui-component` (stesse release) | **0.13.0, 2026-12-07** (0.12.0 il 30/11); Kosmos è fermo a `=0.11.0` | **Focus/tastiera**: roving in `RadioGroup`, Dialog che prende e restituisce il focus, Shift+F10 per il menu contestuale, `SidebarMenu` con un solo Tab stop, anello di focus solo da tastiera su bottoni e toggle. **A11y**: `LiveRegion`, nome e numerazione in `PopupMenu`, Dialog con nome dal titolo, `accessibility_label` su grafici e menu, disabilitati marcati in menu/accordion/breadcrumb/Calendar/Stepper, contrasto dei bordi di Checkbox e Radio, dipende da AccessKit 0.25.2. **Dati**: `DataTable` con ordinamento multi-colonna, righe congelate, `Slider` con scale non lineari, `SettingSection`. **Uscite**: tooltip con `with_move_transition(false)`, popup che escono dalla finestra con GPUI Fast. **Agenti**: plugin Claude Code con le skill di GPUI Kit (0.11); nessun `llms.txt` [N]. **Blur/gradienti**: nulla [N]. **Rotture**: `open_window` asincrono (restituisce `Task`), `open_dialog` restituisce `DialogId`, `gpui-pre` diventa feature, Rust 1.100 (Kosmos ha `rust-toolchain.toml` 1.99.0), tree-sitter 0.27 | https://github.com/longbridge/gpui-component/releases/tag/v0.12.0 · …/v0.13.0 · https://crates.io/api/v1/crates/gpui-kit |
| `gpui-pre` e **`gpui` ufficiale** | gpui-pre **0.3.16, 2026-12-07** (0.3.15 il 30/11); **crate `gpui` 0.3.0, 2026-12-09** (prima 0.2.2 del 22/10/2025) | **Novità di rilievo**: GPUI ha un repo proprio, `zed-industries/gpui` (3.846 stelle, docs anche in Markdown, skill per agenti); il commit Zed #68052 del 9/12 passa Zed a usarlo. Le issue GPUI sono state trasferite lì. Su `crates/gpui` di Zed 36 commit dal 24/11: BoundsTree con SIMD (#67446), cache dei glifi per finestra (#67917), perdite dell'atlas corrette (#67659), benchmark `realistic_ui`/`dashboard_table`, layout misurati mantenuti tra i frame (#67223), troncamento per grapheme (#66282), glifi colore (#67539), RTL su DirectWrite (#67281), catene di animazioni con frame cap (#67371), creazione finestra asincrona (#66285) | https://crates.io/api/v1/crates/gpui · https://github.com/zed-industries/gpui · https://api.github.com/repos/zed-industries/zed/commits?path=crates/gpui |
| AccessKit in GPUI | accesskit 0.25.2 | I cinque bug citati sono **tutti ancora aperti il 9-10/12** e ora si chiamano `zed-industries/gpui` #200 (#66690: viste dalla cache perdono i nodi e il focus torna alla finestra), #201 (#66691, macOS), #204 (#66730, elementi ritagliati risultano visibili), #223 (#67304, frame senza bounds su Linux), #224 (#67305: **il testo statico non espone l'interfaccia AT-SPI Text**, la modalità lettura salta tutto ciò che non è un controllo; vale anche per Kosmos su Linux). Nessun lettore di schermo provato da me | https://github.com/zed-industries/gpui/issues/200 (e 201, 204, 223, 224) |
| Blur di backdrop per elemento in GPUI | non nel main | Invariato: #59026 (DirectX, chiusa 11/06 «no staff buy-in») e #63780 (chiusa 04/09) senza merge; nessun commit del periodo lo introduce. Resta il blur di finestra | https://api.github.com/repos/zed-industries/zed/issues/63780 · …/59026 |
| GPUI Fast | **0.1.22, 2026-12-07** (0.1.20 il 30/11) | 0.1.20: layout retained propri (`fast::layout`), confronto headless su 65 scenari: -1,53% di istruzioni per frame in mediana, nessuno scenario peggiore di +0,30%; fix a11y (click solo dove il nodo è visibile #189, rollback nodi #184, tab stop doppi #188). 0.1.22: sync con Zed 344bcda, `gpui-fast-d3d11`, popup oltre la finestra adattati allo schermo, fix Wayland #231, cache per viste senza stato. Blur di backdrop: nessun cenno [N] | https://github.com/longbridge/gpui-fast/releases/tag/v0.1.20 · …/v0.1.22 |
| Rune (`anomalyco/rune`) | nessuna release né tag; **10.159 stelle**; push 10/12 08:49; **2.468 commit su `dev` dal 24/11** (`gh api …/commits?since=…`, ultima pagina) | Il ritmo è raddoppiato (7.895 stelle il 24/11). **Agenti**: ogni app gira headless, rende PNG, esporta l'albero e riceve input scriptato; `AGENTS.md`, `CLAUDE.md`, `REACT.md`, CLI `rune new/dev/check/doctor`; oggi `--inspect-socket`, cattura con display occluso e registrazione video (#5309, #5338, #5378); `llms.txt` 404, nessun MCP. **A11y**: AccessKit con adapter vendorizzati (VoiceOver, UIA, AT-SPI, TalkBack), heading per Orca, `TableCell`, contrasto AA dei placeholder (#5345); **prova con lettori di schermo veri [N]**. **Effetti**: `PopupBackdrop::frosted(sigma, alpha)`, blur progressivo ai bordi di `ScrollFade` (#5286). **rune-kit**: ColorPicker, TimeField, DateField con griglia ARIA, Combobox virtualizzato, DiffView, TabStrip con drag, palette accessibili in OKLab (`Kit::from_palette`). IME e popup per 4 OS. «We don't take pull requests» | https://raw.githubusercontent.com/anomalyco/rune/dev/README.md · …/CHANGELOG.md · …/PLAN.md · https://api.github.com/repos/anomalyco/rune |
| Slint | **1.19.1, 2026-11-24** (corregge la data del 23/11 dell'analisi precedente); nulla dopo | Invariata dal 24/11. Resta: plugin AI (in Codex, Claude Code e Copilot l'agente compila, rende e rivede uno screenshot), il crate `slint` porta la skill per agenti, `Window.take_snapshot()` Python; `slint.dev/llms.txt` risponde 200 | https://raw.githubusercontent.com/slint-ui/slint/master/CHANGELOG.md · https://crates.io/api/v1/crates/slint |
| egui | **0.38.0, 2026-12-01** | `EmbeddedView` (viste native o webview dentro egui), `focused_via` (da quale direzione è arrivato il focus), `TableStyle`, `GridStyle`, tabelle con linee e angoli arrotondati, evidenziazione di hover con ritardo e dissolvenza su scrollbar e linee di ridimensionamento. A11y: non riletta [N] | https://api.github.com/repos/emilk/egui/releases/tags/0.38.0 |
| Iced | 0.14.0 (2025-12-07), **ancora l'ultima**; 32.251 stelle, push 9/12 | 6 commit dal 24/11, nessuna release in 12 mesi | https://crates.io/api/v1/crates/iced · https://api.github.com/repos/iced-rs/iced |
| Dioxus | **0.8.0-alpha.4, 2026-11-27** | Faccia `dioxus-core` indipendente dal renderer, **pointer capture** (slider, color picker, drag), `onresize` in Dioxus Native, Native su Blitz 0.3.0-beta.6. 0.7.11 solo CLI | https://api.github.com/repos/DioxusLabs/dioxus/releases |
| Freya | 0.5.4 (22/11), **0.6.0-alpha.3 (29/11), 0.6.0-alpha.4 (06/12)** | Dettagli non letti [N] | https://crates.io/api/v1/crates/freya |
| Xilem / Makepad / Floem | **Xilem 0.5.0, 2026-12-03**; Makepad `makepad-widgets` 1.0.0 (2025-05-13) ma push 9/12 e 7.651 stelle; Floem 0.2.0 (2024-11-14), push 24/09 | Xilem 0.5: *subwindows* (menu, tooltip), **cascata di proprietà** (stili diversi per hover/focus/click, base per i temi), nuovo layout «alla CSS» (Flex/Grid), test con Vello CPU. Makepad e Floem: nessuna release | https://api.github.com/repos/linebender/xilem/releases/tags/v0.5.0 |
| Tauri | **2.13.0, 2026-11-28** (3.0.0-alpha.6 il 06/11) | Webview di sistema: resa e accessibilità del browser; `v2.tauri.app/llms.txt` risponde 200 | https://api.github.com/repos/tauri-apps/tauri/releases |
| Web | React **19.3.1** (14/10, invariato; canary 8/12), Tailwind **4.3.5** (06/11, invariato), `@radix-ui/react-dialog` **1.3.4 (07/12)**, `@base-ui/react` **1.9.0** (09/10, invariato), CLI `shadcn` **4.24.1 (04/12)** | shadcn ha pagina «Skills» per gli assistenti, MCP server (da 08/2025), `llms.txt` (200); anche `base-ui.com` e `react.dev` hanno `llms.txt` (200), Tailwind e Radix no (404). Changelog shadcn: ultime voci 10/2026 (Trace, Code Block, AI Elements) | https://registry.npmjs.org/ · https://ui.shadcn.com/docs/skills · https://ui.shadcn.com/llms.txt |

Correzioni all'analisi del 24/11: (a) Slint 1.19.1 è del 24/11; (b) il tracker di GPUI non è più quello di Zed: gli URL `zed-industries/zed/issues/66690…` sono redirect o chiusi, vanno seguiti i numeri nuovi; (c) `gpui-kit` 0.11 non è «l'ultima» da 17 giorni: Kosmos è due release indietro; (d) il «Pin gpui-kit 0.11» (n. 1 delle 10 cose) è oggi un debito, non un traguardo.

## 2. Verifiche sul codice di Kosmos (`crates/kosmos/src`, commit `1b0451b`)

Dimensione: 343 file `.rs`, 57.246 righe in `src` (RENDERER.md il 23/11 diceva 274 file e 45k), 710 funzioni di test, 70 file in `tests/`, catalogo 232 simboli in `components` e 227 in `plot`. Kosmos è a `v2.0.0-alpha.12` (06/12). Fasi (`PIANO.md`): F0 e F1 fatte, **F2 (resa) non iniziata**, F3 ferma a `STATO: decisione` (20 voci su 32), F4-richieste 9 su 11.

| Capacità / affermazione | Esito [V] | Prova |
|---|---|---|
| Spaziatura a token | **Confermata, invariata** | `tokens/space.rs`, `style_guard`, KPI «px di spaziatura» 0 dal 25/11 (`MISURE.md` §KPI). Le app non sono ancora migrate: ultima riga KPI (26/11) Athena 1.329 catene `div` (5,5 ogni 100 righe), Riftgate 5.688 (7,9 ogni 100); non rimisurate (non ho lanciato `kpi.py`) |
| Stati e transizioni | **Fatto in F1**: P-07 (`tests/transizioni_p07.rs`), P-20 pressione (`tests/pressione_p20.rs`), KPI «hover istantanei» 33 → 0 | `components/motion.rs`, `components/interact/`. 65 `Control::new` (erano 57). Residuo: `interact_guard` tiene un cricchetto di siti grezzi (94 corrispondenze `.on_click(/.hover(/.cursor_pointer(` in `src`, di cui una parte nel nucleo) |
| Focus e tastiera | **Fatto in F1** (P-05) | `roving` in 10 file, `focus_trap` in 4, `tests/focus_keys.rs`, `navigation_keys.rs`, `keyboard_target.rs`; KPI «senza focus / senza ruolo» 118/118 → 0/0 |
| Accessibilità | **Migliorata ma non provata con un lettore vero** | P-06/P-21: `scripts/atspi.py` legge l'albero AccessKit via D-Bus su `campi` (65 nodi, 0 difetti dopo la correzione dello slider), `albero.py` 88 dump e 6.859 nodi con 0 difetti (chiusura F1), `tests/a11y_names.rs`. `MISURE.md` §P-21: «Non provato: lettore di schermo vero (Orca); una sola pagina campione; azioni e focus via AT-SPI». I 5 bug upstream (§1) sono aperti. Kosmos non ha `LiveRegion` (gpui-kit 0.12 sì) |
| Uscite animate e layout animato | **Fatto** (P-08, P-12) | `overlays/presence.rs`, `presence_guard`, `components/collapse.rs` (`Collapsible`, `Accordion`), `reorder.rs`, `enter.rs`, test headless `*_tests.rs`. Non fatti: transizione fra pagine, elemento condiviso (non cercati oltre) |
| **Effetti** (blur, radiale, conico, tracking) | **Assenti, nessun progresso** | `git grep -E 'radial_gradient\|conic\|backdrop'` in `src`: 0 file; `letter_spacing\|tracking`: solo il campo `TypeStyle.tracking` (`tokens/type_scale.rs:13`) e la sua costruzione, mai applicato; `mod fx` / `kosmos::fx`: 0; `crates/` contiene solo `kosmos` (`kosmos-core` non esiste); `scripts/fotogrammi.sh` non esiste. R-00…R-13 tutte aperte |
| Componenti dati | **Fatto in gran parte** (P-13) | Presenti: `Combobox`, `DatePicker`, `NumberInput`, `RadioGroup`, `Board` (kanban con drop e mossa da tastiera), `Pagination`, `Stepper`, `Spinner`, `Skeleton`, `DropZone`, `DiffView`, `CellGrid`, `ChatPanel`, `SettingsForm` + `SettingsSchema`, `MasterDetail` con righe dell'app/selezione multipla/menu, `NetGraph` (fixed, livelli, minimappa), tabella virtualizzata, 46 grafici. Mancano `ColorPicker` e `TimeField` (0 riscontri; Rune-kit li ha) |
| Tema | **Invariato**: Linux sì, macOS/Windows no | `system.rs` (portale freedesktop via `gdbus`: movimento ridotto, contrasto, scala), `presets/high_contrast.rs`; `cfg(target_os` in `src`: 0 |
| Ergonomia per agenti | **Molto avanzata** | `llms.txt` (1.869 B) con indice; `docs/catalogo/INDICE.md` 24.321 B (~5.998 token su un tetto di 6.000, `PROSSIMO.md`) + un `.md` per famiglia (19) + `non-esiste.md`; `scripts/api.sh`; `nuova-schermata.sh`; primitive di layout (A-02), prelude (A-03), codemod `catene.py`/`riscrivi.py`, scheletri; skill `usa-kosmos` (locale); hook. **Non fatto**: prova d'uso A-09 sulle app (A-09a/b/c aperte), `llms-full.txt`, un `.md` per componente, MCP, plugin installabile, albero via socket |
| Prestazioni | **Invariata, non rimisurata** | 1,27 ms di CPU per fotogramma (K-05, lavapipe); R-10a (soglia sui fotogrammi e GPU vera) non fatta. Kosmos è su gpui-kit 0.11 e quindi non ha le cache e il BoundsTree SIMD di gpui-pre 0.3.15-0.3.16 né GPUI Fast |
| Adozione nelle app | **In ritardo** | Athena su `alpha.10` (`kosmos-2` 36/39), Riftgate su `alpha.12` (verificato in `desktop-native/Cargo.toml:43`; `handoff/f3-agenti/PROSSIMO.md` del 05-06/12 diceva ancora `alpha.5`). Traguardi 3 (agenti, misurati sulle app) e 4 (riuso) non misurabili finché le app non migrano |
| Documentazione di stato | **Coerente** (a differenza del 24/11) | La tabella fasi in `PIANO.md` è aggiornata. Residui noti: `CATALOGO.md` è cresciuto da 95 a 124 KB; `labels.rs` oltre 500 righe |

## 3. Matrice per capacità (0-3)

Scala e criteri come il 24/11. **K 24/11** è il voto di allora (nell'analisi precedente); **K oggi** è il voto di oggi. **Web** = React + Tailwind + Radix/shadcn (o Base UI). I voti dei concorrenti sono più deboli: letti dalle note di release di oggi dove citato in §1, altrimenti **[I]**. Il voto di Kosmos è mio, sul codice: ha un bias favorevole (giudico me stesso con più dati di quanti ne ho sugli altri); ±0,5 non è una differenza.

| Capacità | K 24/11 | **K oggi** | Web | gpui-kit 0.13 | Rune | egui 0.38 | Slint | Iced |
|---|---|---|---|---|---|---|---|---|
| 1 Spaziatura a token | 3 | **3** | 3 | 1 | 2 | 1 | 2 | 1 |
| 2 Stati e transizioni | 2 | **2,5** | 3 | 2 | 3 | 1,5 | 3 | 1 |
| 3 Focus e tastiera | 2 | **2,5** | 3 | 2,5 | 2 | 2 | 2 | 1 |
| 4 Accessibilità | 1,5 | **2** | 3 | 2,5 | 1,5 | 1,5 | 2 | 0 |
| 5 Uscite animate | 2 | **2,5** | 3 | 2 | 2,5 | 0 | 1 | 0 |
| 6 Effetti (blur, gradienti, tracking) | 1 | **1** | 3 | 1 | 3 | 1 | 2 | 1 |
| 7 Componenti dati | 2 | **3** | 3 | 3 | 2,5 | 2 | 2 | 1 |
| 8 Tema chiaro/scuro/alto contrasto | 2,5 | **2,5** | 3 | 2 | 2,5 | 2 | 2 | 2 |
| 9 Ergonomia per agenti LLM | 2 | **2,5** | 3 | 2,5 | 3 | 2 | 2,5 | 1 |
| 10 Prestazioni | 2 | **2** | 1 | 2,5 | 2 | 2 | 2,5 | 2 |
| **Totale su 30** | 20 | **23,5** | 28 | 21 | 24 | 15 | 21,5 | 10 |

Motivazione dei movimenti di Kosmos (+3,5 in 16 giorni):

1. **Spaziatura 3 → 3.** Nulla da aggiungere alla libreria; manca la prova sulle app (catene `div`).
2. **Stati 2 → 2,5.** P-07 e P-20 fatte, hover istantanei 0. Non 3: tooltip/hover card e il cricchetto di siti grezzi non misurati dopo alpha.4; nessuna verifica visiva nuova.
3. **Focus 2 → 2,5.** P-05 fatta (roving, trappola, guardia). Non 3: gpui-kit 0.13 ha cose che Kosmos non ha (anello solo da tastiera, Tab stop unico del menu laterale) perché è fermo a 0.11.
4. **Accessibilità 1,5 → 2.** Struttura e prova con un client AT-SPI su una pagina; non provata con Orca; bug upstream tutti aperti. Il tetto per Kosmos finché GPUI non chiude #200/#224 è 2,5. Web 3 (browser).
5. **Uscite 2 → 2,5.** `Collapsible`, `Accordion`, riordino, `Presence`. Non 3: nessuna transizione di pagina né elemento condiviso.
6. **Effetti 1 → 1.** F2 non toccata: è la capacità che pesa di più sul divario (2 punti) e non si è mossa.
7. **Dati 2 → 3.** Combobox, DatePicker, NumberInput, RadioGroup, Board, DiffView, CellGrid, SettingsSchema, MasterDetail, NetGraph arrivati. Manca ColorPicker/TimeField: piccola lacuna, non abbassa il voto.
8. **Tema 2,5 → 2,5.** Nessun lavoro.
9. **Agenti 2 → 2,5.** `llms.txt`, indice a ≤ 6.000 token, famiglie, non-esiste, `api.sh`, scheletri, codemod. Non 3: la prova A-09 (≤ 10 chiamate, 0 errori da API inesistente) non è stata eseguita e senza una misura sulle app il voto resta un'inferenza.
10. **Prestazioni 2 → 2.** Nessuna misura nuova; Kosmos perde terreno relativo perché non sfrutta ciò che è arrivato in gpui-pre/GPUI Fast.

Concorrenti: **gpui-kit 19,5 → 21** (focus +0,5, a11y +0,5, agenti +0,5 per il plugin di skill; note 0.12/0.13). **Rune 22,5 → 24** (componenti +0,5, a11y +0,5 per gli adapter vendorizzati ma non provati, tema +0,5 per OKLab, uscite +0,5; ergonomia già 3). **Slint 20,5 → 21,5** (agenti +1: plugin AI con render e screenshot, skill nel crate, `llms.txt`; già noto il 24/11 ma allora valutato 2). **egui 14,5 → 15** (stati +0,5 per le dissolvenze di hover; 0.38). **Iced 10 → 10**. **Web 28 → 28**. Dioxus, Tauri: web per resa/tema/focus/uscite/dati, 1 su prestazioni, a11y dalla webview. Freya, Xilem (0.5: cascata di proprietà e layout CSS-like), Makepad, Floem: non valutati in matrice.

## 4. Classifica

Totale: **Web 28 > Rune 24 ≈ Kosmos oggi 23,5 > Slint 21,5 ≈ gpui-kit 21 > egui 15 > Iced 10**. Il 24/11: Web 28, Rune 22,5, Slint 20,5, Kosmos 20, gpui-kit 19,5, egui 14,5, Iced 10. Kosmos passa da 4° a 3° e a mezzo punto da Rune (differenza dentro il margine di errore); il distacco dal web scende da 8 a 4,5 punti.

**Sopra** (di ciò che c'è oggi, non di ciò che è pianificato):
- Spaziatura a token con guardia, colori di stato derivati, anello e presenza imposti dai test: nessun concorrente letto oggi ha guardie equivalenti [I per Rune e Slint].
- Componenti dati per un'app desktop tipo Athena/Riftgate (kanban, diff, grafo di rete, impostazioni da schema, master-detail con righe dell'app) a un livello che né gpui-kit né Rune offrono: sono estensioni nate dalle richieste delle app.
- Su Iced ed egui in tutto.

**Alla pari:** Rune su dati e uscite; gpui-kit su focus e a11y (Kosmos eredita da 0.11, lui ha già 0.13); Slint su ergonomia per agenti, finché la prova A-09 non misura.

**Sotto:**
- **Web** su effetti (-2), accessibilità (-1), 0,5 su ciascuna di stati, focus, uscite, tema, agenti.
- **Rune** su effetti (-2), agenti (render + albero + socket + `AGENTS.md` in un ciclo unico), stati continui.
- **gpui-kit 0.13** su focus e a11y: è la parte più facile da recuperare.

## 5. Quanto manca per eguagliare o superare il web (facilità per un agente e resa)

Il web vale 28 e Kosmos 23,5; in più Kosmos è già sopra su prestazioni (2 contro 1). Il divario è 5 punti lordi:

| Capacità | Divario | Cosa lo chiude | Dipende da |
|---|---|---|---|
| Effetti | 2 | F2: `kosmos-core`, `kosmos::fx` (radiale, conico, grana, vetro su sfondo noto), tracking, prova GPUI Fast per il blur su contenuto vivo | Kosmos; per il blur vivo, upstream |
| Accessibilità | 1 | gpui-kit 0.13 (LiveRegion, nomi, disabilitati), prova con Orca, atspi su tutte le pagine; poi **chiudere #200/#224 di GPUI** | in parte upstream |
| Stati, focus, uscite, tema | 0,5 + 0,5 + 0,5 + 0,5 | gpui-kit 0.13, transizioni di pagina, tema su macOS/Windows (se serve) | Kosmos |
| Agenti | 0,5 | Prova A-09 sulle app, `llms-full.txt`, plugin installabile, un ciclo «render + albero» come Rune | app migrate |

**Per un agente la facilità d'uso è già vicina al web per ciò che si legge (indice, errori noti, scheletri) ma non è provata:** i traguardi 3 e 4 del piano si misurano sulle app, Riftgate è su `alpha.12` ma A-09 non è stata fatta, Athena è a `alpha.10`. Finché A-09 non gira, «Kosmos è più facile del web per Sonnet o DeepSeek» è un'inferenza. Il web resta 3 per i dati di addestramento [I] e per l'ecosistema (shadcn ha skills, MCP e `llms.txt`).

**Per la resa** eguagliare il web su ciò che è statico richiede F2 (4-6 voci pesanti con opus). Superarlo ha senso solo dove il web non può: prestazioni e RAM contro Tauri sulla stessa schermata (non misurato da nessuno, `stack.md` 23/11 §6) e la coerenza garantita da guardie. Il massimo difendibile oggi, a dichiararlo: «alla pari sui componenti, sopra sulla coerenza, alla pari o poco sotto sull'ergonomia per agenti (da provare), sotto su effetti e accessibilità».

Stima: con aggiornamento gpui-kit + chiusura del giro delle app + F2 statico, Kosmos arriva a ~27-27,5 su 30 (effetti 2,5; a11y 2,5; focus, stati, uscite 3; agenti 3 se A-09 passa). Il 28 del web è raggiungibile solo con le correzioni upstream sull'accessibilità e con un blur su contenuto vivo; senza, il tetto è 27,5.

### Cosa si può fare, in ordine d'impatto

1. **Chiudere il giro delle app e fare A-09**: sbloccare `STATO: decisione` di F3 (Riftgate `alpha.12`, MIG-09 e MIG-03; Athena KS3-24 e `alpha.11+`), poi A-09a/b/c e REL-6. È l'unico modo di dimostrare «facile per un agente» (voto 9, traguardi 3-4) e costa meno di F2; il blocco oggi è l'attesa delle app.
2. **F2 per intero, in questo ordine**: R-00 (leggere Rune, ora con `PopupBackdrop::frosted` e blur progressivo di `ScrollFade` come riferimenti nuovi), R-10a (soglia dei fotogrammi su GPU vera), R-02/R-04 (`kosmos-core` e `kosmos::fx`), R-05, R-06, R-07. Vale +1,5 o più sulla capacità 6 e sul traguardo 2.
3. **Aggiornare `gpui-kit` 0.11 → 0.13 e `gpui-pre` 0.3.16 (e Rust 1.99 → 1.100)**: guadagna a11y e focus gratis (+0,5 ciascuno), riduce il debito e sfrutta cache e BoundsTree. Costo: rotture (`open_window` asincrono, `DialogId`, `gpui-pre` come feature, `jiff`), regressione da 264 catture da riconfermare (`regressione.sh`). Va fatto prima di F2 per non costruire gli effetti su una base che cambia.
4. **Accessibilità provata e contribuita**: Orca su un lettore vero, `atspi.py` su tutte le pagine, `LiveRegion` per i toast, e un contributo a `zed-industries/gpui` #224 (testo statico senza AT-SPI Text) e #200 con riproduzione minima: è un tetto per Kosmos, non solo per noi. Seguire il nuovo repo `zed-industries/gpui` e aggiornare i riferimenti.
5. **Ciclo per agenti allo stato dell'arte**: plugin/skill installabile (la skill `usa-kosmos` è locale), `llms-full.txt` e un `.md` per componente, un comando unico «scatta + albero» (Rune ha `--inspect-socket`, Slint `take_snapshot`), MCP minimo solo dopo la misura di A-09.
6. **Prestazioni come punto di vantaggio**: R-10 (`fotogrammi.sh`) e una misura Kosmos contro Tauri sulla stessa schermata; prova di GPUI Fast 0.1.22 (R-08) che ora ha anche layout retained e layer per righe visibili.
7. **Piccole lacune**: `ColorPicker` e `TimeField` (Rune-kit li ha), `LiveRegion`, anello di focus solo da tastiera (egui 0.38 `focused_via`, gpui-kit 0.13), tema macOS/Windows.

## 6. Le «10 cose da copiare» del 24/11: stato al 10/12, e le nuove

| # | Cosa (24/11) | Stato al 24/11 | **Stato al 10/12** | Prova |
|---|---|---|---|---|
| 1 | Pin `gpui-kit` 0.11 | Fatto | **Fatto, ma ora è un debito**: ultima è 0.13.0 (07/12) | `Cargo.toml:13` `=0.11.0`; crates.io |
| 2 | `llms.txt`, un `.md` per componente, `llms-full.txt` | Non fatto | **Fatto in parte**: `llms.txt`, indice ≤ 6.000 token, un `.md` per **famiglia** (19); manca per componente e `llms-full.txt` | `llms.txt`, `docs/catalogo/`, `ls llms-full.txt` assente |
| 3 | Regole «non inventare API, leggi la fonte» | Parziale | **Fatto**: `api.sh`, `non-esiste.md`, alias deprecati (A-10), A-08 | `docs/catalogo/non-esiste.md`, handoff F3 |
| 4 | Plugin per marketplace di Claude Code | Non fatto | **Non fatto** (la skill è locale in `.claude/skills/`, ed è per Claude Code locale) | `ls .claude/skills`; gpui-kit e Slint hanno già il loro |
| 5 | Ispettore JSON, scene con fixture, rendering deterministico | In parte | **Fatto in gran parte**: `inspect.rs`, `albero.py`, `atspi.py`, `regressione.sh` 264 catture; manca il socket e la guida in background (Rune `--inspect-socket`) | `scripts/`, `MISURE.md` §P-21 |
| 6 | Lint su movimento e bersagli sotto 44 pt | Non fatto (A-06) | **Parziale**: contrasto (`guard_contrast`, `theme_contrast`), `min_target` nella barra strumenti e nel test; A-06 resta aperta | handoff F3: A-06 non passata |
| 7 | Separare comportamento e stile (`gpui-base`) | Fatto in gran parte | **Fatto**: `Control`, `Presence`, cricchetto `interact_guard` | `components/interact/`, `tests/interact_guard.rs` |
| 8 | Benchmark per fotogramma come gate | Parziale | **Non cambiato**: nessun `fotogrammi.sh`, R-10a aperta | `ls scripts/fotogrammi.sh` assente |
| 9 | Server MCP minimo sul catalogo | Non fatto | **Non fatto**: shadcn ha MCP da 08/2025; Rune e gpui-kit no | `git grep -i mcp` fuori dai documenti di analisi: 0 |
| 10 | Renderer A2UI per GPUI | Non fatto, rinviato | **Non fatto, rinviato**; non riverificato | — |

**Nuove, in ordine d'impatto:**

| # | Cosa copiare | Da | Perché |
|---|---|---|---|
| N1 | Fermate/anelli di focus **solo da tastiera**, Tab stop unico per i menu laterali, roving in `RadioGroup`, `LiveRegion`, disabilitati marcati | gpui-kit 0.12/0.13, egui `focused_via` | Si prende aggiornando; tolgono lavoro a P-05/P-06 |
| N2 | Ciclo chiuso «render PNG + albero + input scriptato» con un socket di ispezione in background | Rune `--inspect-socket`, Slint `take_snapshot` e plugin AI | L'agente verifica da solo; oggi in Kosmos serve `scatta.sh` + `albero.py` a mano |
| N3 | Skill/plugin **che viaggia con il crate** e `llms.txt` pubblicato | Slint (skill nel crate `slint`), shadcn Skills, gpui-kit (plugin) | La skill `usa-kosmos` oggi sta solo nella home del proprietario |
| N4 | Blur di popup a tetto per fotogramma (`PopupBackdrop::frosted`) e blur progressivo ai bordi di scorrimento (`ScrollFade`) | Rune | Riferimento diretto per R-06/R-08; letto solo in superficie |
| N5 | Palette accessibili derivate in OKLab da pochi colori, con test AA | Rune-kit `Kit::from_palette` | Alternativa a mantenere a mano i due preset; test di contrasto già in Kosmos |
| N6 | Componenti `ColorPicker`, `TimeField`, tabella con ordinamento multi-colonna e righe congelate | Rune-kit, gpui-kit 0.13 | Lacune residue sui dati |
| N7 | Layout retained e layer per righe visibili, cache dei glifi, BoundsTree SIMD | GPUI Fast 0.1.20-0.1.22, gpui-pre 0.3.15-16 | Tengono la promessa di prestazioni; richiedono l'aggiornamento (#3) |
| N8 | Cascata di proprietà (stili per hover/focus/pressione dichiarati una volta) e layout alla CSS | Xilem 0.5 | Conferma la direzione di `Controls`/`HoverStyle` (P-15); nulla da copiare subito |
| N9 | Pointer capture per slider e drag | Dioxus 0.8.0-alpha.4 | Già gestito da GPUI/`Slider` di Kosmos [I]; da verificare con il drag di `Board` e `MasterDetail` (RQ-10) |

## 7. Non verificato e rischi

- Nessun `cargo test`, nessuna build, nessun lettore di schermo: i voti di accessibilità sono giudizi sul codice e sulle issue. I KPI delle app (catene `div`, uso) sono quelli di `MISURE.md` fermi al 26/11; non li ho rimisurati (`kpi.py` scrive in `MISURE.md`).
- Il voto di Kosmos è autovalutato e più informato di quello dei concorrenti: ±0,5 su ogni riga, quindi la posizione 2°/3° fra Rune e Kosmos non è decisa. I voti di Rune, Slint, egui, Iced su stati, uscite, dati e prestazioni restano in gran parte **[I]**: nessun benchmark indipendente.
- Rune: il numero 2.468 è la paginazione di `commits?sha=dev&since=2026-11-24` (include refactor e commit automatici, non segnala qualità). A11y con lettori veri: [N]. Rune non ha release: ciò che è «Built» nel PLAN può cambiare.
- GPUI: i corpi dei commenti delle issue di Zed non erano più raggiungibili dopo il trasferimento; gli stati (aperto, aggiornati il 9/12) sono letti dal repo `zed-industries/gpui`. Non ho verificato se #63780/#59026 siano state scartate o fuse altrove.
- Freya, Makepad, Floem: nessun dettaglio di release letto; egui 0.38: accessibilità non riletta.
- La nota del gpui-kit sul plugin Claude Code è in 0.11 (23/11) e non è stata riletta nel dettaglio; una soglia di `gpui-kit` 0.13 su Rust 1.100 viene dalle note di release, non da `Cargo.toml` del crate.
- Rischi da nominare: (1) più Kosmos aspetta a salire a 0.13, più la migrazione costa; (2) F2 costruita su 0.11 va rifatta se 0.13 cambia la resa (la baseline di 264 catture dovrebbe segnalarlo); (3) il cambio di repo di GPUI può cambiare la politica di pubblicazione di `gpui-pre`: da seguire prima di una scelta di lungo periodo; (4) Rune a questo ritmo (e con 3 funzioni su 10 già al massimo) è il concorrente da rivalutare, come previsto per F4.
