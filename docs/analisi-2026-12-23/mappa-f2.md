# Mappa `file:riga` per la fase F2 `f2-resa` (2026-12-23)

Codice letto: `main` a `64106a42` (124 commit dopo `v2.0.0-alpha.18`). Serve da base a R-01 e agli agganci di R-04…R-11
(`docs/PIANO.md` §F2). Percorsi relativi a `crates/kosmos/src/` se non detto altrimenti. Sola lettura: nessuna build.
I comandi si lanciano da `crates/kosmos`. «Candidato» vuol dire che il testo non nomina GPUI: che compili senza GPUI lo
dice solo il compilatore (R-02, R-03).

## 1. R-01 (a): file senza GPUI

`rg --files-without-match -g '*.rs' gpui src | wc -l` → **80 file**; `… | xargs wc -l | tail -1` → **10.819 righe**
(la base attesa nel PIANO, 61 file e 8.678 righe, è superata). Non sono tutti portabili così come sono.

| Gruppo | File | Nota |
|---|---|---|
| Da escludere: disegnano o collegano | `modules/boxes.rs`, `modules/flex.rs` (macro `primitive` di `lay.rs`), `lib.rs`, i `mod.rs` di `instruments`, `math_edit`, `components/object_list`, `components/symbol_keyboard`, `components/tree`, `modules`, `plot`, `plot/chart/net`, `presets` | il filtro testuale li prende per errore |
| Bloccati da `Theme` | `text_scale.rs:1-84`, `guard/contrast.rs` | vanno dopo i token (R-02) |
| Bloccati da un modulo vicino con GPUI | `overlays/fuzzy.rs` (usa `Command`, `overlays/palette.rs:60`), `plot/decimate.rs` e `plot/chart/geom.rs` (usano `plot/series.rs:5`), `plot/chart/band_geom.rs` (tramite `geom`), `plot/chart/net/scene.rs` (usa `model.rs:4`, `label_place.rs:4`) | si sbloccano col tipo stringa e `Color`, §2 |
| Restano nel crate, senza vantaggio a spostarli | `guard/{mod,ratchet,spacing}.rs` | leggono sorgenti, le app li chiamano da `kosmos::guard` |
| Candidati diretti: albero e liste | `components/{balance,motion_math}.rs`, `components/tree/{drop,flat,nav,select,unfold}.rs`, `components/object_list/state.rs` | |
| Candidati diretti: dati e strumenti | `data/{format,selection,sort}.rs`, `instruments/{history,numeric}.rs`, `panels/hover_machine.rs` | |
| Candidati diretti: moduli | `modules/calendar/{date,geom}.rs`, `modules/canvas_workspace/logic.rs`, `modules/history.rs`, `modules/tour/flow.rs` | |
| Candidati diretti: formule | `math_edit/{cursor,debug,delete,latex,layout,measure,measure_shapes,place,plain,scroll}.rs` | `math_edit/edit.rs:3` importa `gpui_kit::*`: da leggere prima, il modello dipende da lui |
| Candidati diretti: grafici | `plot/ticks.rs`, `plot/chart/{arcs,bars_geom,ends_geom,gaps,graph_geom,heat_geom,radar_geom,spark_geom}.rs` | |
| Candidati diretti: grafo di rete | `plot/chart/net/{camera,layout,lod,minimap,modes,obstacles,pipeline_geom,quad,rate,seed,tiers}.rs` | |

I test (`math_edit/tests*.rs`, `components/tree/tests.rs`, `modules/calendar/geom_tests.rs`, `plot/chart/net/*_tests.rs`,
`plot/chart/net/tests.rs`) seguono il file che provano.

### 1b. File che usano solo tipi di misura, colore o testo

**31 file, 5.623 righe** importano da GPUI soltanto `Pixels, Point, Size, Bounds, Hsla, Rgba, FontWeight, SharedString`
(script Python: raccoglie gli `use gpui_kit::{…}` ed esclude i glob). Di questi **16 usano `SharedString`**:

`components/{cell_grid_logic,symbol_keyboard/model,tag_logic,tree/section}.rs`, `modules/calendar/drag.rs`,
`modules/master_detail_tree.rs` (e i suoi test), `modules/timeline/logic.rs`, `modules/tool_grid/plan.rs` (e test),
`plot/series.rs`, `plot/state.rs`, `plot/chart/net/{group,model,state,tree_tests}.rs`.

Solo misura o colore: `components/tool_bar/logic.rs:5`, `modules/workbench/plan.rs:3`, `plot/chart/net/label_place.rs:4`,
`plot/svg.rs:5`, più token e preset (§2).

**Conseguenza che il PIANO non dice**: il nodo di R-03 è `SharedString`, non `Pixels`. Senza un tipo stringa in
`kosmos-core` restano fuori `Series`, il modello e lo stato di `NetGraph`, e a catena `decimate`, `geom`, `scene`.
Strade: `Arc<str>` proprio con conversione, oppure il crate `gpui-pre-shared-string` (già nel registro alla 0.3.14):
non è GPUI, ma viola il criterio «`cargo tree -p kosmos-core` senza righe `gpui`». Va deciso prima di R-02.

## 2. R-01 (a): tipi GPUI in token, preset, etichette

`rg -ow <Tipo> src/tokens src/presets src/labels.rs src/theme.rs --no-filename | wc -l` (test compresi):

| Tipo | Totale | token | preset | `labels.rs` | Numero in `RENDERER.md` |
|---|---|---|---|---|---|
| `Hsla` | 76 | 63 | 13 | 0 | 47 |
| `Pixels` | 71 | 68 | 0 | 0 | 123 |
| `App` | 15 | 0 | 0 | 3 | — |
| `FontWeight` | 13 | 6 | 7 | 0 | 27 |
| `BoxShadow` | 10 | 10 | 0 | 0 | 4 |
| `Animation` | 4 | 4 | 0 | 0 | 4 |
| `SharedString` | 4 | 0 | 0 | 4 | — |

I numeri di `RENDERER.md` vengono da un perimetro non scritto: si usano questi. Punti d'ingresso:

| File | Import | Cosa serve in `kosmos-core` |
|---|---|---|
| `tokens/palette.rs:3` | `BoxShadow, Hsla, black, point, px` | `Color`, un'ombra propria; costruttori a `:121` (`halo`), `:127` (`shadow`), `:151` (`shadow_lift`), `:177` (`shadow_side`) |
| `tokens/mod.rs:18` | `Hsla, Rgba, rgb, rgba, transparent_black` | conversioni e contrasto |
| `tokens/controls.rs:3`, `shape.rs:3`, `space.rs:4`, `type_scale.rs:3` | `FontWeight, Pixels, px` | `Px`, peso numerico |
| `tokens/motion.rs:5` | `Animation, Pixels` | la costruzione di `Animation` resta in `kosmos` |
| `presets/athena.rs:6`, `mono.rs:6`, `high_contrast.rs:5` | `FontWeight, Hsla, px` | solo costruttori |
| `labels.rs:8` | `App, Global, SharedString` | `impl Global` a `:399`: resta in `kosmos` |
| `theme.rs:51` | `impl Global for Kosmos` | resta; `Kosmos::get` a `:63` |

## 3. R-01 (c): effetti nei mockup

`rg -o --no-filename '<proprietà>' docs/anteprima.html docs/mockup -g '*.html' -g '*.css' | wc -l` dalla radice:

| Proprietà | Occorrenze | Dove |
|---|---|---|
| `radial-gradient` | **5** | solo `docs/anteprima.html` (4 righe) |
| `conic-gradient` | **0** | — |
| `backdrop-filter` | **0** | — |
| `mask`, `mask-image` | **0** | — |
| `letter-spacing` | **774** (711 nei file tracciati) | 45 file; 13 in `docs/anteprima.html` |

| Riga di `anteprima.html` | Effetto | Chi lo deve rendere | Oggi |
|---|---|---|---|
| `:60` | due aloni `--desk-a`, `--desk-b` sullo sfondo dell'app | `AppShell` (`modules/shell.rs:237`, `:310`) | tinta piatta `p.bg` |
| `:160` | alone d'accento della card hero | `Card` con aura (`components/card.rs:161`), usata da `modules/dashboard.rs:233` | gradiente **lineare** verticale |
| `:288` | alone colorato della card materia | `Card` con aura (`components/card.rs:161`) | lineare |
| `:312` | alone sul retro della scheda | `FlipCard` (`components/flip_card.rs:107`) | `mix(surface, accent, 0.1)` piatto |

Nessun token porta `--desk-a` e `--desk-b`: `tokens/palette.rs:11` ha solo `desk`, e `AppShell` non lo usa.
**Conico, vetro e maschere non hanno un mockup che li chieda**: li introduce R-12 (`docs/mockup/resa.html`).

## 4. R-01 (d): opacità animata su un contenitore

`rg -n '\.opacity\(' src` → 100 righe in 49 file; quasi tutte schiariscono un colore. Su un **elemento** sono queste:

| Punto | Cosa sfuma | Sotto c'è |
|---|---|---|
| `panels/popover.rs:146`, `context_menu.rs:93`, `hover_card.rs:97` | pannello con ombra e figli | contenuto vivo |
| `overlays/toast.rs:157` | avviso con ombra | contenuto vivo |
| `overlays/host.rs:76` | strato intero della palette | contenuto vivo |
| `overlays/fullscreen.rs:138` | vista a schermo intero | contenuto vivo |
| `panels/floating.rs:150` | ingresso del pannello fluttuante, senza uscita | contenuto vivo |
| `overlays/sheet.rs:150`, `modules/three_pane_drawer.rs:146` | solo il velo | un rettangolo: nessun errore di gruppo |
| `components/enter.rs:59` | ingresso a cascata | livello noto |
| `modules/shell.rs:268` | ingresso della pagina | livello noto (`bg`) |
| `modules/tour/view.rs:168` | scheda del tour | contenuto vivo |
| `components/flip_card.rs:106-107` | due facce sovrapposte in dissolvenza | livello noto: caso peggiore |
| `components/tree/render.rs:138`, `modules/master_detail_columns.rs:313` | riga o colonna che si apre | livello noto |
| `components/states.rs:236`, `chat_message.rs:112` | scheletro, puntini | un quad: nessun errore |
| `components/check_list.rs:195-196`, `object_list/row.rs:371` | comandi al passaggio, salto 0 → 1 | non animati |

## 5. R-01 (e): cosa riusare di `examples/fx_spike/` (520 righe)

| Pezzo | Riga | Destino |
|---|---|---|
| `Buf`, `from_fn`, `crop` | `fx.rs:39-61` | core; `Px` dello spike è un colore premoltiplicato: cambiare nome, `RENDERER.md` usa `Px` per la misura |
| `radial`, `conic`, `noise`, `feather` | `fx.rs:79`, `:88`, `:108`, `:120` | core; `radial` ha due soli colori, R-04 ne vuole di più |
| `box_radii`, `box_rows`, `blur_box3` | `fx.rs:180-209` | core |
| `blur_gauss` | `fx.rs:152` | **scartare** (criterio di R-04), al più oracolo nei test |
| `to_image` | `fx.rs:66` | `kosmos::fx`; `image` oggi è solo `dev-dependency` (`Cargo.toml:32`): passa fra le dipendenze |
| `px(Hsla)` | `fx.rs:12` | da riscrivere su `Color` |
| `bench::run`, `median` | `bench.rs:10-39` | base della misura in release |
| `Cache`, `regenerate` | `main.rs:24`, `:46` | solo riferimento: rigenera nel thread principale |

## 6. Agganci per voce

**R-04, dove nasce la cache.** Modulo nuovo `src/fx/`: `rg 'mod fx|RenderImage|drop_image' src` trova solo la
riesportazione in `prelude.rs:20`. La cache è per finestra, quindi non un `Global` come `theme.rs:51`. Invalidazione:
`install` (`theme.rs:83`), `install_tokens` (`:98`), `set_dark` (`:106`), `set_accessibility` (`:115`), `set_dark_all`
(`:130`), `replace_theme` (`:151`). Esempio di lavoro fuori dal thread principale: `system.rs:87` (`install_system`).
Token d'effetto accanto a `glow` e `aura` (`tokens/palette.rs:49-51`); da aggiungere anche a `dev_tokens.rs:21`.

**R-05, componenti toccati.**

| Effetto | Punti |
|---|---|
| sfondo di scena e grana | `modules/shell.rs:237`, `:310`; `overlays/fullscreen.rs:127`; `modules/canvas_workspace/mod.rs:229`, `:327` |
| aloni | `components/card.rs:161`, `flip_card.rs:107`, `avatar.rs:41` |
| luce sul bordo | `components/card.rs:145` (`top_highlight`, un filetto dritto) |
| gradiente di superficie | `components/card.rs:235`, `field.rs:161` |
| ombre interne | nessun `inset: true` in `src`; costruttore in `tokens/palette.rs:128` |
| riempimento conico | `components/progress.rs:120` (`ProgressRing`, tracciato a `:195`); `plot/chart/round.rs:186`, `rounds.rs:279-287`, `:382-389` |
| anello che ruota | `components/spinner.rs:41` (rotazione SVG del renderer) |

**R-06, superfici flottanti** (`.bg(p.float)`): `components/overlay_card.rs:48`, `nav.rs:261` (dock),
`tour_card.rs:137`; `panels/floating.rs:142`; `overlays/dialog_card.rs:103`, `palette.rs:264`, `toast.rs:168`. Stanno
tutte su **contenuto vivo**: con lo sfondo noto non c'è oggi nessuna superficie, useranno il ripiego. Le carte di vetro
sono un caso nuovo, da creare.

**R-07, dove si disegna il testo.** `tracking` compare solo in `tokens/type_scale.rs:13`, `:89`, `:108`.
Ruoli sopra la soglia di 0,25 px (|tracking| × corpo):

| Preset | Sopra soglia | Sotto |
|---|---|---|
| athena | eyebrow 0,69; title 0,285; heading 0,48; display 0,75; hero 1,14 | body 0,07; lead 0,17 |
| mono | eyebrow 0,42; heading 0,285; display 0,44; hero 0,70 | title 0,16; lead 0,07 |

Tre strade portano al testo, e `Text` è solo una:
1. `components/text.rs:354-356`: `SelectableText` (gpui-base), `BalancedText`, stringa nuda. Con un elemento proprio la
   selezione di gpui-base non vale più: serve una scelta per i testi selezionabili.
2. `components/balanced_text.rs:86` (misura), `:115` (pittura): il punto più facile, già modella con `shape_line`.
3. `TypeStyled::type_style` (`components/text.rs:31`), che stila un `div` e lascia la stringa al renderer. **47 punti in
   28 file** usano così un ruolo sopra soglia (regex multi-ruolo, minimo): tra gli altri `modules/page_header.rs:94-96`,
   `overlays/sheet.rs:122`, `dialog_card.rs:66`, `components/section_header.rs:25`, `:89`, `data/rows.rs:186`,
   `modules/calendar/week.rs`, `timeline/view.rs`. Vanno portati a `Text` prima, o il titolo di pagina resta senza
   tracking.

**R-09, presenza.** `overlays/presence.rs:13` (`sample`) è il punto unico; chiamanti `overlays/{host:72,toast:125,
sheet:106,fullscreen:136}`, `panels/{popover:141,context_menu:68,hover_card:93}`, `modules/three_pane_drawer.rs:96`.
`KOSMOS_MOTION_AT` non esiste: va letto lì e in `components/motion.rs:52` (`hover_level`), `:71` (`eased_level`), `:88`
(`press_level`), `enter.rs:44`. Fuori portata restano gli 8 `with_animation`: `floating.rs:150`, `shell.rs:265`,
`tour/view.rs:168`, `states.rs:233`, `chat_message.rs:109`, `spinner.rs:41`, `net/link_diagram.rs:153`,
`net/pipeline.rs:174`.

**R-10a, fotogrammi.** `KOSMOS_FRAME_STATS` è solo negli esempi: `examples/vetrina/main.rs:36` e `:130`,
`examples/fx_spike/main.rs:125`; misura in `examples/vetrina/frame_timer.rs:47-72`. Limiti da correggere nella voce:
- non conta GPU né soluzione del layout (dichiarato in `frame_timer.rs:2`);
- `KOSMOS_MOTION_LOOP` è letto da due pagine sole, `movimento.rs:26` e `layout_animato.rs:55`: sulle altre non
  arrivano fotogrammi e `report` dice «troppo pochi». Serve un ridisegno forzato;
- `scripts/fotogrammi.sh` non esiste; l'aggancio in `scripts/agent/verify.sh:83` (`--full`), accanto ad `albero` e `atspi`.
  Le pagine in baseline sono 54 (`ls docs/baseline/athena-scuro-1280 | wc -l`).

**R-11, preset.** `presets/athena.rs:39-45` (scuro) e `:71-77` (chiaro): `scrim`, `gradient_top`, `top_highlight`, `glow`
0,38/0,36, `aura` 0,22. `presets/mono.rs:43-45`, `:75-77`: tutti a zero, resta piatto. `presets/high_contrast.rs:54`
deve spegnere anche gli effetti nuovi. Contrasto in `presets/tests.rs:41-48`: il minimo di `fg3` è **3,0** in athena e 4,5
in mono; «test AA verdi» non è vero oggi per il testo `fg3` di athena.

## 7. Voci di F2 invecchiate

| Voce | Cosa dice | Cosa è vero oggi |
|---|---|---|
| tutte | base `gpui-kit =0.11.0` | uscite 0.12, 0.13, 1.0.0 (14/12) e **1.1.0 (21/12)** (crates.io); dalla 1.0 il motore di default è `gpui 0.3.0` ufficiale. Il salto va deciso **prima** di R-04, R-07 e R-08, o si rifanno le misure |
| R-00 | rev di Rune di novembre | riferimenti nuovi `PopupBackdrop::frosted` e `ScrollFade` (`docs/analisi-2026-12-10/stack.md` §6, N4) |
| R-01 | 61 file, 8.678 righe | 80 e 10.819 a testo, con 14 file circa da escludere; più 31 file e 5.623 righe con soli tipi di misura, colore e testo |
| R-02 | tipi `Color` e `Px` | manca il tipo stringa (§1b); la guardia è in `tests/it/`, non più in `tests/` |
| R-03 | logica «senza GPUI» | non basta senza `SharedString`: `Series` e il modello di `NetGraph` restano fuori |
| R-04 | nucleo di `fx` | `image` va promossa a dipendenza; `radial` dello spike ha due colori |
| R-05 | «aloni» fra gli effetti | manca il token dei colori di scena, e `AppShell` non disegna `desk` |
| R-06 | overlay e carte di vetro insieme | le 7 superfici `float` stanno su contenuto vivo: nelle app il vetro vero non si vedrebbe. O nasce una superficie su sfondo noto, o la voce vale solo per la vetrina |
| R-07 | elemento di testo per i ruoli | 47 punti saltano `Text`; manca la scelta sulla selezione. Dalla 0.3.16 i glifi stanno in `ShapedGlyphs`: `position` resta pubblico, l'accesso cambia |
| R-08 | prova sulla versione di novembre | in `Cargo.lock` c'è 0.1.19, l'ultima è 0.1.24 (21/12). Nei suoi sorgenti, cercate per nome, non ci sono opacità di gruppo né sfocatura di sfondo; `paint_layer` ora prende i limiti (`window.rs:5496`) |
| R-10a | rimisura «alla prossima `gpui-kit`» | ne sono uscite quattro; la cache di zed #67222 va cercata nella versione scelta, non attesa |
| R-10 | `paint_animated_svg` come via d'uscita | è `pub(crate)` (`gpui-pre-0.3.14/src/window.rs:5469`): ci si arriva solo con l'elemento `svg` |
| R-12 | mockup di resa | conferma: nessun mockup esistente usa conico, vetro o maschere |
| R-13 | proposte a `zed-industries/zed` | GPUI ora sta in `zed-industries/gpui`: la patch di `wt/s11` va portata lì. Il ramo c'è, locale e su `origin` |
| R-14 | regressione | baseline a 54 pagine × 3 temi × 2 larghezze (324 PNG); `CLAUDE.md` dice 38 |

Mancano in F2 e servono ai 17 assi: memoria e avvio (nessuna voce li misura) e la scena 3D chiesta da Talos
(`richieste/2026-12-22-talos-scene-3d.md`, aperta), che userebbe lo stesso percorso `paint_image` di R-04.
