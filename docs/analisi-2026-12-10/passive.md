# Rivalutazione delle «feature passive» di Kosmos, 2026-12-10

Rifà `docs/analisi-2026-11-23/passive.md` (56ef5ef) e `docs/analisi-2026-11-24/passive.md` (b0dfef5) sul codice di `main` a **1b0451b** (2026-12-10 09:41, «chore(f4-richieste): voci RQ-10 e RQ-11», 420 commit dopo b0dfef5). Nel frattempo: F1 chiusa il 25/11 (`v2.0.0-alpha.4`), F3 a 20 voci su 32 (`handoff/f3-agenti`, aperte A-06, A-13, A-09a/b/c, AD-11b, AD-12b, AD-13, A-07b, A-16, A-17, REL-6), F4-richieste a 9 su 11 (aperte RQ-10, RQ-11), rilasci fino a `v2.0.0-alpha.12` (2026-12-06). F2 (resa) non è iniziata: nessun modulo `fx` in `lib.rs`, resta solo l'esempio `examples/fx_spike`.

Metodo: come il 24/11. Lettura statica con grep e letture mirate; nessuna build e nessun test lanciato; unico script eseguito `scripts/kpi.py --stampa` (non scrive `MISURE.md`). Percorsi relativi a `crates/kosmos/src/` salvo dove indicato; `tests/` = `crates/kosmos/tests/`. I test citati sono **letti, non eseguiti**: «coperto da test» vuol dire che il test esiste nel sorgente.

Legenda come nei documenti precedenti: D / P / GC / Possibile / Impossibile / NV. Freccia rispetto al **24/11**: ↑ migliorata, = uguale, ↓ peggiorata. D* = D con riserva scritta nella riga.

Riga KPI di oggi (`kpi.py --stampa`): K/100 103 (165), catene Athena 1003 (4,1 ogni 100), catene Riftgate 3162, primitive 129, vista con gpui_kit 149/173, **px 0, senza focus / ruolo 0 / 0, hover istantanei 0**, indice del catalogo 5.998 token.

## Punteggio sintetico (righe D su totale)

| Sezione | Righe | D 23/11 | D 24/11 (di cui *) | D oggi (di cui *) | Delta su 24/11 |
|---|---|---|---|---|---|
| A. Spaziatura e layout | 14 | 5 | 6 (1) | **9 (2)** | +3 |
| B. Stati interattivi | 10 | 3 | 6 (2) | **9 (3)** | +3 |
| C. Movimento | 11 | 4 | 5 (1) | **7 (2)** | +2 |
| D. Luce e profondità | 12 | 5 | 6 (2) | **6 (1)** | 0 (una riserva in meno) |
| E. Tipografia | 12 | 4 | 7 (2) | **7 (2)** | 0 |
| F. Input e accessibilità | 14 | 4 | 6 (2) | **8 (1)** | +2 |
| G. Tema | 7 | 5 | 6 (0) | **6 (0)** | 0 |
| H. Componenti dati per scontati | 17 | 8 | 8 (0) | **14 (3)** | +6 |
| I. Strumenti | 6 | 1 | 3 (0) | **3 (0)** | 0 |
| **Totale** | **103** | **39 (38 %)** | **53 (51 %), 43 pieni** | **69 (67 %), 55 pieni** | **+16 (+12 pieni)** |

Nessuna riga peggiorata. Delle 10 riserve del 24/11 ne sono cadute 5 (scala di spaziatura, focus, bordo luminoso, ordine di tab, e l'elevazione ha perso la fuga del badge ma resta con riserva); ne nascono 6 su righe promosse oggi (sticky, scrollbar, transizioni, area minima, molle, drag/upload) più una nuova su una riga già D (menu contestuale senza tastiera). Il salto è concentrato dove c'era lavoro di F1 tardivo (P-12, P-13, P-19, P-20, P-21) e nelle richieste delle app (H). Le righe ferme sono quelle di F2 (D, E: sfocatura, gradienti radiali/conici, tracking, rumore, ombre interne) e quelle di sistema non provabili su build-server (G, F: portale).

Differenza rispetto al 24/11 nel metodo: il 24/11 molte promozioni erano «meccanismo nel nucleo, comportamento parziale». Oggi le promozioni hanno quasi tutte il comportamento disegnato e un test o uno script che lo verifica (pressione: `scripts/pressione.py`; roving e trappola: `tests/focus_keys.rs`; bersaglio minimo: `scripts/albero.py`; AccessKit: `scripts/atspi.py`). La parte «solo sulla carta» si è ristretta molto (vedi §Guardie).

## Tabelle A–I

### A. Spaziatura e layout

| Voce | 24/11 | Oggi | Evidenza (codice attuale) |
|---|---|---|---|
| Scala di spaziatura a token | D* | **D** ↑ | `tokens/space.rs:27-32` (`comfortable`/`compact`, griglia fissa di 4 px dal 24/11, decisione B di `docs/f1/PIANO-SCALA.md`). Cricchetto `tests/style_guard.rs:89-127` con elenco `tests/style_guard/ratchet.rs`: 53 file, colonne (libere, misure `px(N)`, costanti nominate) = **0 / 0 / 84**; le 84 costanti hanno un commento di motivo. `px(COSTANTE)` e `px(variabile)` in una chiamata di spaziatura contano come libere (`guard/spacing.rs:97-98`, test `style_guard.rs:79`). kpi px = 0. Fuori perimetro restano `plot/` e `math_edit/` (geometria). |
| Stack, cluster, sidebar, switcher | D | **D** = | Completata: `modules/lay.rs:41-52` (`Block, Spacer, Row, Stack, Cluster, Cover, Layer, Pinned, Scroll, Reel`), `modules/boxes.rs:44` `Frame`, `:62` `Cover`, `:83` `Layer::pin`, `modules/scroll.rs:35` `Reel`, `modules/flow.rs` `Center/Sidebar/Switcher`. Le primitive inoltrano ruolo AccessKit e figli sintetici (`lay.rs:234-243`). |
| Griglia e breakpoint | D | **D** = | `modules/grid12.rs`, `modules/grid.rs`. |
| Query sul contenitore | P | **P** ↑ | `container_query` nativo adottato in `modules/master_detail.rs:348` (test `tests/container_query.rs`); 20 siti tra `container_query`/`container_width`. Restano 14 `viewport_size()` nel crate. |
| Auto-fit e wrap | D | **D** = | |
| Densità compatta/comoda | P | **P** = | `Space::compact` esiste e ha test (`tokens/space.rs:137-144`), ma entrambi i preset usano `Space::comfortable()` (`presets/athena.rs:80`, `presets/mono.rs:80`) e nessuna API cambia densità a runtime (grep `density` nel sorgente a zero). |
| Linea di base e margini ottici | Possibile | **Possibile** = | Solo costanti di «margine ottico» motivate nel cricchetto, nessun meccanismo. |
| Sticky header | Impossibile | **D*** ↑ | `components/scroll_area.rs:80` `ScrollArea::sticky_header`: intestazione ferma sopra lo scorrimento (tabelle, sezioni). Riserva: è un'intestazione fissa del contenitore, non `position: sticky` di più intestazioni di sezione dentro la lista. |
| Scroll con inerzia | NV | **NV** = | |
| Scrollbar stilizzate | P | **D*** ↑ | `ScrollArea` (`components/scroll_area.rs:1-3`: scrollbar dai token, velo sfumato di bordo dove c'è altro contenuto, test `tests/page_scroll.rs`), usata da `Page`, `MasterDetail`, `MasterDetailList`, `Console`, `Sheet`, `Board`, `ChatPanel`, `ObjectList`, cassetto di `ThreePane`. Riserva: 13 `overflow_*_scroll()` nudi senza indicatore: `overlays/palette.rs:291`, `overlays/dialog_card.rs:78`, `modules/data_view.rs:288`, `modules/three_pane.rs:238`, `modules/calendar/week.rs:297`, `modules/workbench/{steps.rs:31, render.rs:55,110, guide.rs:100, panels.rs:124}`, `components/board.rs:347,435`, `plot/chart/graph.rs:408`. |
| Ellissi e line-clamp | D | **D** = | 15 siti `line_clamp`/`text_ellipsis`. |
| Aspect ratio | Possibile | **D** ↑ | `components/media.rs:68` `Picture::aspect_ratio`, `modules/extent.rs:68`; test `tests/media.rs`. |
| Portali e z-order | D | **D** = | |
| Safe area e inset | NV | **NV** = | |

### B. Stati interattivi

| Voce | 24/11 | Oggi | Evidenza |
|---|---|---|---|
| Hover animato | D* | **D*** = | kpi hover istantanei 0; i `.hover(` residui sono nelle eccezioni motivate di `tests/interact_guard/ratchet.rs`. Riserva invariata: voci di `PopupMenu` con l'hover di gpui-component (`panels/menu.rs`, `menu_entries.rs`). |
| Pressed | P | **D** ↑ | Il nucleo disegna da sé il velo della pressione su ogni `Control` (`components/interact/mod.rs:192`, `decor.rs:11-12` `press_veil`, concentrico a `radius`), anche con Invio/Spazio (`mod.rs:255-258`). Solo 4 controlli la disegnano a modo loro con `own_press()` (`slider.rs:57`, `link.rs:62`, `checkbox.rs:63`, `panels/menu.rs:110`). 56 file usano `Control::new`. Che i pixel cambino lo prova `scripts/pressione.py` sulla pagina «Stati» (`tests/pressione_p20.rs:1-3`). |
| Focus visibile con anello | D* | **D** ↑ | `Slider` nel nucleo (`slider.rs:57`, Tab e frecce in `tests/pressione_p20.rs`); i campi usano lo stesso anello del nucleo (`interact/decor.rs` `focus_ring`, «Lo stesso del nucleo»). Il secondo anello di `Field` del 24/11 non c'è più. |
| Disabled | D | **D** = | |
| Selected | D | **D** = | |
| Loading | D | **D** = | |
| Transizione fra stati | P | **D*** ↑ | Manopola dello `Switch` che scorre e si interrompe (`switch.rs:46` `eased_level(.., "thumb", ..)`, `:69` `ml(travel * pos)`); ombra della card che si alza; test `tests/transizioni_p07.rs` (4 test: ritardo unico, ombra, manopola interrompibile). Riserva: nessuna transizione di scala; gli ingressi con `with_animation` non sono interrompibili (C). |
| Cursori | D | **D** = | |
| Area minima di clic | NV | **D*** ↑ | Token `Controls::min_target`; `scripts/albero.py:15-16,69-97` controlla su ogni pagina della vetrina (athena e mono, dentro `verify.sh --full`) il lato minimo o l'eccezione di spaziatura di WCAG 2.5.8 e esce 1. Riserva: la voce A-06 (lint su bersagli, movimento, contrasto) è aperta; le app sono coperte solo dove `albero.py --app` gira. |
| Ripple | Possibile | **Possibile** = | |

### C. Movimento

| Voce | 24/11 | Oggi | Evidenza |
|---|---|---|---|
| Curve e durate a token | D | **D** = | |
| Molle | P | **D*** ↑ | `components/motion_math.rs:37` `spring(t, bounce)`: molla smorzata vera (critica a `bounce` 0, sotto-smorzata con sorpasso), `Motion::spring_bounce` nei token (`tokens/motion.rs:62`), `Easing::Spring` (5 usi). Riserva: molla a tempo normalizzato, non fisica con velocità ereditata (un'interruzione non conserva lo slancio come `SpringAnimation`). |
| Ingresso | D | **D** = | |
| Uscita | D* | **D*** = | `tests/presence_guard.rs` ora controlla tutto il crate, non 6 file (`:27` esclude solo test e `presence.rs`), con 3 ammissioni (`:10-13`). Riserva: `panels/floating.rs:150` sparisce al `Dismiss` senza uscita («da portare su Presence»). |
| Stagger | D | **D** = | |
| Layout animato | Possibile | **D** ↑ | P-12: `components/collapse.rs` (`Collapsible`, `Accordion` sopra `GB` collapsible, altezza in `Motion::base`, interrompibile, movimento ridotto rispettato), `components/reorder.rs` (`ReorderList`, FLIP, Alt+↑/↓), test `collapse_tests.rs`, `reorder_tests.rs`. |
| Transizioni di pagina | Possibile | **P** ↑ | `modules/shell.rs:260-270`: ingresso del contenuto a ogni cambio di sezione (opacità e scostamento, fermo col movimento ridotto). Manca l'uscita della pagina vecchia e l'elemento condiviso. |
| Contatori animati | D | **D** = | |
| Skeleton | P | **P** = | `components/states.rs:232-236`: ancora respiro d'opacità `0.75 + 0.25·|cos|`, non uno shimmer che scorre. |
| Movimento ridotto | P | **P** = | 39 punti leggono `reduce_motion`; il portale resta non provato (Residui F1, P-10). |
| Interrompibilità | P | **P** ↑ | Interrompibili: `eased_level` (Switch, Collapse, Reorder, livelli del nucleo). Non interrompibili: i 6 `with_animation` (`spinner.rs:41`, `chat_message.rs:109`, `shell.rs:265`, `tour/view.rs:166`, `floating.rs:150`, `states.rs:233`), quasi tutti ingressi o cicli. |

### D. Luce e profondità

| Voce | 24/11 | Oggi | Evidenza |
|---|---|---|---|
| Ombre multistrato | D | **D** = | |
| Elevazione a livelli | D* | **D*** = | La fuga di `badge.rs` e l'ombra di `field.rs` sono sparite. Restano ombre a mano: `components/object_list/row.rs:366` (anello di selezione `accent.opacity(0.28)` come `BoxShadow`, una terza forma di anello), `modules/timeline/view.rs:154`, `modules/tool_grid/cards.rs:25`, `math_edit/paint.rs:74`. L'ammissione di `opacity(0.` ora è legata al marcatore della riga (`tests/style_guard.rs:129-155`), non più generica. |
| Glow e alone | D | **D** = | |
| Ombre interne | Possibile | **Possibile** = | Nessun `inset: true`. Voce R-05 di F2. |
| Gradienti | P | **P** = | 12 `linear_gradient`. Radiali e conici: nessuno (F2, R-04). |
| Bordi sfumati | Possibile | **P** ↑ | Velo di bordo di `ScrollArea` (gradiente lineare verso il colore del livello sotto, `scroll_area.rs:1-3, 18-28`): emula `mask-image` sui bordi di scorrimento. Maschere generali: F2. |
| Sfocatura backdrop | Impossibile | **Impossibile** = | Nessun `fx`; strada A non attuata. |
| Trasparenze | D | **D** = | |
| Rumore e texture | Possibile | **Possibile** = | |
| Bordo luminoso al focus | D* | **D** ↑ | Un solo anello (vedi B). |
| Angoli concentrici | D | **D** = | |
| Clip arrotondato | NV | **NV** = | |

### E. Tipografia

| Voce | 24/11 | Oggi | Evidenza |
|---|---|---|---|
| Scala tipografica a token | D | **D** = | Nuovo `Text::leading(ratio)` (alpha.12, richiesta Riftgate MIG-09). |
| Tracking | Impossibile | **Impossibile** = | `TypeStyle::tracking` nei token (`tokens/type_scale.rs:13`) ma nessun `letter_spacing` né posa dei glifi: R-07 di F2 non fatta. |
| Cifre tabulari | D | **D** = | 21 siti `tabular`. |
| Feature OpenType | P | **P** = | Solo `tnum` (`components/text.rs:16-18`). |
| Troncamento | D | **D** = | |
| A capo bilanciato | D* | **D*** = | Invariato (`components/balance.rs`). |
| Selezione del testo | D* | **D*** = | Riserva invariata: dipende dalla `Root` di gpui-base; non verificata in un'app reale. |
| Copia | P | **P** = | |
| Link e markdown | D | **D** = | |
| Evidenziazione ricerca | D | **D** = | |
| Font di ripiego | NV | **NV** = | |
| Resa non HiDPI | NV | **NV** = | |

### F. Input e accessibilità

| Voce | 24/11 | Oggi | Evidenza |
|---|---|---|---|
| Ordine di tab | D* | **D** ↑ | Roving (sotto) toglie i tab stop multipli; `Slider` nel nucleo. `tests/focus_keys.rs:1-3` prova l'ordine del guscio rail → contenuto → ispettore, avanti e indietro. |
| Trappola del focus nei dialog | GC | **D** ↑ | `tests/focus_keys.rs` (righe 70-104 del test): il focus resta dentro popover, menu e dialog con Tab e torna a chi ha aperto alla chiusura. |
| Frecce (roving) | P | **D** ↑ | `components/interact/group.rs` (`FocusGroup`, una fermata per gruppo, frecce, Home/Fine, a giro, salta i disabilitati, gruppi che vanno a capo); `.roving()` in `panels/tabs.rs:71`, `segmented.rs:69`, `chip_group.rs:92`, `nav.rs:61,196`, `list_row.rs:244`, `object_list/row.rs:377,430`, `board.rs:302`, `reorder.rs:216`; `RadioGroup` e `Pagination` col roving del gruppo. Test in `tests/focus_keys.rs`. |
| Scorciatoie | D | **D** = | |
| Esc | D | **D** = | |
| IME | GC | **GC** = | |
| Annulla/ripeti e appunti | GC | **GC** = | |
| Validazione con messaggi | D | **D** = | |
| Ruoli e etichette per screen reader | P | **P** ↑ | Etichetta obbligatoria nel costruttore di `Switch` e `Checkbox` (`switch.rs:22`, `checkbox.rs:25`), tutte le istanze interne la passano. Albero AccessKit vero letto da un client AT-SPI (`scripts/atspi.py`, dentro `verify.sh --full`, esce 1 su un nodo interattivo senza nome), ma **solo sulla pagina `campi`**. I ruoli statici (`Heading`, `Alert`, `Table`, `ColumnHeader`, `List`, `Image`, `Card`) sono ancora solo nel registro dell'ispettore: `Probe::new(Role::…)` in 32 punti (`text.rs`, `section_header.rs`, `callout.rs`, `toast.rs`, `data/table.rs`, `data/rows.rs`, `media.rs`, `page_header.rs`, `dialog_card.rs`, `sheet.rs`…), mentre `.role(..)` AccessKit lo mette solo il nucleo dei controlli (`interact/mod.rs:205-206`). `inspect.rs:3-7` lo dichiara. Lettore di schermo vero (Orca) non provato. |
| Contrasto verificato | D | **D** = | Più `guard/contrast.rs` riusabile dalle app. |
| Alto contrasto | D* | **D*** = | Riserva invariata: portale e app reale non provati. |
| Scala del testo utente | P | **P** = | |
| RTL | Possibile | **Possibile** = | |
| Target touch | NV | **NV** = | |

### G. Tema

Tutte le righe invariate (chiaro/scuro D, segue il sistema P per il portale non provato e l'opt-in per finestra, colori semantici D, scale derivate D, temi per app D, colori dei grafici D, colori di gpui-component D). Nessuna regressione letta.

### H. Componenti dati per scontati

| Voce | 24/11 | Oggi | Evidenza |
|---|---|---|---|
| Tooltip con ritardo | P | **D** ↑ | Un solo ritardo dai token: `theme.rs:91-93` installa `TooltipDefaults` con `Motion::hover_open/hover_close`; ogni `.tooltip(` della libreria passa `tooltip_show_delay(motion.hover_open)` (`icon_button.rs:91`, `button.rs:216`, `cell_grid.rs:341`, `tool_bar/render.rs:75,89`, `graph.rs:371`); test di guardia `tests/pressione_p20.rs:98-122`. |
| Popover e menu con flip | D | **D** = | Riserva nota nel test: il popover si apre solo col mouse (`panels/popover.rs:115` `on_mouse_down` sul div del trigger; commento in `tests/focus_keys.rs` «con Invio sul bottone-innesco non si apre (da riportare)»). |
| HoverCard | D | **D** = | |
| Menu contestuale | D | **D*** = | Riserva nuova: nessun innesco da tastiera (Maiusc+F10 / tasto menu), dichiarato in `tests/interact_guard/ratchet.rs` (`panels/context_menu.rs`). |
| Drag and drop | P | **D*** ↑ | `ReorderList` (riordino generico, FLIP), `Board` (`components/board.rs:368` `on_drop`, test `board_tests.rs:91`), Tree, calendario, `DropZone` con file esterni (`components/media.rs:220-221`, `ExternalPaths`). Riserva: riordino solo a righe di altezza uguale. |
| Ridimensionamento pannelli | D | **D** = | |
| Virtualizzazione | D | **D** = | |
| Immagini | Possibile | **D** ↑ | `components/media.rs:18` `Picture` (segnaposto, errore con `Role::Alert`, `alt`, `aspect_ratio`), test `tests/media.rs`. |
| SVG e icone | D | **D** = | |
| Stati vuoto/errore/caricamento | D | **D** = | |
| Toast | P | **P** = | `Toast` ora `Clone` (`overlays/toast.rs:17`); niente swipe per chiudere. |
| Formulari | D | **D** = | Più `SettingsForm`/`SettingsSchema` (alpha.11). |
| Date picker | Possibile | **D** ↑ | `components/date_picker.rs` (tastiera del calendario aperto). |
| Combobox e autocomplete | P | **D** ↑ | `components/combobox.rs` (`Role::Combobox`). |
| Upload di file | Possibile | **D*** ↑ | `DropZone` con `on_drop` e `on_browse` per chi usa la tastiera (`media.rs:166-181`). Riserva: il selettore di file lo apre l'app. |
| Notifiche di sistema | Possibile | **Possibile** = | Nulla in `system.rs`. |
| Altri componenti non wrappati | P | **P** ↑ | Nuovi: `RadioGroup`, `Accordion`/`Collapsible`, `NumberInput`, `DatePicker`, `Combobox`, `Picture`, `DropZone`, `ReorderList`, `Board`, `CellGrid`, `DiffView`, `ChatPanel`, `SideDock`. A zero: `ColorPicker`, `OtpInput`, `Carousel`. |

### I. Strumenti per chi sviluppa

| Voce | 24/11 | Oggi | Evidenza |
|---|---|---|---|
| Ricarica a caldo | P | **P** = | Token a caldo; per il codice il ciclo corto `scripts/pagina.sh` (~3 s), non una ricarica. |
| Ispettore degli elementi | P | **P** = | `kosmos::inspect` più `atspi.py`; nessuna gerarchia, feature `gpui/inspector` spenta. |
| Galleria | D | **D** = | |
| Test visivi/regressione | D | **D** = | Più `regressione.sh --app` (C-02) sulle schermate demo delle app. |
| Test d'interazione headless | D | **D** = | 74 voci in `tests/` (erano 42). |
| Errori di compilazione | NV | **P** ↑ | Alias e `#[deprecated(note = "usa X")]` per i nomi inventati (A-10, `tests/alias.rs`), tabella `scripts/non_esiste.py`; righe «Uso» di `MISURE.md` con E0599/E0425 su nomi Kosmos a 0-2. Messaggi di errore di Rust/GPUI non migliorabili oltre. |

## Le 15 lacune del 23/11, rifatte su oggi

| # | Lacuna | 24/11 | Oggi | Cosa resta |
|---|---|---|---|---|
| 1 | Focus da tastiera e anello | chiusa salvo Slider, due anelli, roving | **chiusa** | Popover che non si apre da tastiera; menu contestuale senza innesco da tastiera. |
| 2 | Ruoli ed etichette di accessibilità | parziale | **parziale, migliorata** | Etichette obbligatorie e AT-SPI vero in verifica; ruoli statici solo nell'ispettore; AT-SPI su una pagina sola; Orca mai provato. |
| 3 | Uscite animate | chiusa per 7 overlay | **chiusa** (guardia su tutto il crate) | `floating.rs` senza uscita; swipe del toast. |
| 4 | Transizioni sugli stati | hover sì, pressione 4/49, manopola no | **chiusa** | Scala, ingressi non interrompibili. |
| 5 | Scrollbar visibili | non chiusa | **chiusa nei moduli principali** | 13 `overflow_*_scroll` nudi (palette, dialog, DataView, Workbench, ThreePane, calendario settimana). |
| 6 | Scala di spaziatura | chiusa con 268 misure e 24 `px(COSTANTE)` | **chiusa** (0/0, 84 costanti motivate) | `plot/` e `math_edit/` fuori perimetro. |
| 7 | Segue chiaro/scuro e movimento ridotto | codice fatto, non provato | **invariata** | Portale non provato, opt-in per finestra. |
| 8 | Scale di stato derivate | chiusa | **chiusa** | 4 ombre a mano (una è un anello). |
| 9 | Selezione, link, markdown | chiusa con riserva Root | **invariata** | Root di gpui-base in un'app reale non verificata. |
| 10 | Spinner, loading, shimmer | shimmer no | **invariata** | Skeleton ancora respiro d'opacità. |
| 11 | Date picker, combobox, upload, stati vuoti | solo stato vuoto | **chiusa** | `ColorPicker`, `OtpInput`, `Carousel` (non necessari alle app oggi). |
| 12 | Layout animato | non iniziata | **chiusa** (Collapsible, Accordion, ReorderList FLIP, ingresso di pagina) | Uscita di pagina, elemento condiviso. |
| 13 | Sfocatura di sfondo per elemento | strada A in F2 | **invariata** | F2 non iniziata. |
| 14 | Tracking, a capo bilanciato, sticky | bilanciato fatto | **sticky emulato, tracking no** | R-07. |
| 15 | Gradienti radiali e conici | invariata | **invariata** | R-04/R-05. |

Le nuove del 24/11: **N1** etichetta vuota su Switch/Checkbox: **chiusa** (costruttore obbligatorio). **N2** pressione da 4 file su 49: **chiusa** (velo del nucleo). **N3** due ritardi e due anelli: **chiusa** (un `TooltipDefaults`, un `focus_ring`), salvo l'anello di selezione di `object_list/row.rs:366`. **N4** guardia «ombre e anelli» troppo larga: **chiusa** (ammissione per marcatore di riga, 23 voci).

Bilancio: delle 12 colmabili in Kosmos 8 chiuse, 1 migliorata (ruoli), 3 ferme (sistema, Root, shimmer). Delle 3 legate al renderer, 2 ferme e 1 a metà: sono tutte di F2.

## Le «guardie soddisfatte solo sulla carta» del 24/11, una per una

| Guardia del 24/11 | Esito oggi | Evidenza |
|---|---|---|
| **Pressione**: livello calcolato, disegnato da 4/49 file | **Risolta nel comportamento.** Il velo lo disegna il nucleo, non il componente; 4 `own_press` motivati. Prova di pixel con `scripts/pressione.py`. | `interact/mod.rs:192`, `decor.rs:11-12` |
| **Ruolo AccessKit ≠ ruolo dell'ispettore** | **Metà.** I controlli hanno ruolo e nome AccessKit veri e l'albero AT-SPI si legge in `verify.sh --full`; i ruoli non interattivi (titoli, avvisi, tabelle, immagini, liste) restano registro dell'ispettore; AT-SPI sulla sola pagina `campi`. È oggi la guardia più «di carta» rimasta: `albero.py` dice «ruolo e nome su ogni pagina» ma legge `Probe`, non AccessKit. | `inspect.rs:3-7`, `interact/mod.rs:205,260-283`, 32 `Probe::new(Role::…)`, `scripts/atspi.py:1-12` |
| **Roving in Tabs/Segmented** | **Risolta** e generalizzata (`FocusGroup`), con test di Home/Fine, giro e uscita con Tab. | `interact/group.rs`, `tabs.rs:71`, `segmented.rs:69`, `tests/focus_keys.rs` |
| **Etichette di Switch/Checkbox** | **Risolta**: parametro obbligatorio. Riserva: una stringa vuota passata a mano non è vietata dal tipo (nessun `debug_assert!`); la intercettano `atspi.py` (solo `campi`) e `albero.py`. | `switch.rs:22`, `checkbox.rs:25`, `interact/mod.rs:71` |
| **Guardia ignora `on_mouse_down`/`on_key_down`** | **Risolta**: `PATTERNS` ha 9 forme compresi `.on_mouse_down(`, `.on_mouse_up(`, `.on_key_down(`; l'esenzione `// componente: <Tipo>` vale solo se `<Tipo>` è un `pub struct/trait` di Kosmos nominato nel file. 35 eccezioni motivate a cricchetto. Riserva: il tipo nominato nel commento non è verificato come destinatario della chiamata. | `tests/interact_guard.rs:11-12,25-56`, `tests/interact_guard/ratchet.rs` |
| **`px(COSTANTE)` invisibile alla guardia** | **Risolta**: conta come spaziatura libera dentro una chiamata di spaziatura; terza colonna sulle costanti nominate perché non si azzeri spostando il numero in una `const`. | `guard/spacing.rs:85-103`, `tests/style_guard.rs:79-85` |

Delle altre del 24/11: kpi «senza focus/ruolo 0/0» con esenzione a commento → ora l'esenzione è controllata (sopra). `presence_guard` su 6 file → ora su tutto il crate con 3 ammissioni. Copia sotto `Root` → invariata. Dialog: trappola ora provata da test; la durata d'uscita `slow` di gpui-component non l'ho riletta.

## Traguardi del PIANO

**Traguardo 1 (passive)** — «ogni elemento cliccabile ha focus da tastiera, anello, ruolo ed etichetta, transizione di hover e pressione; zero `px(` di spaziatura fuori dai token; uscite animate su ogni overlay. Imposto da test di guardia.»

| Parte | Stato | Nota |
|---|---|---|
| Focus da tastiera | **sì** | nucleo + roving + trappola, test |
| Anello | **sì** | uno solo, da `Controls` |
| Ruolo ed etichetta | **sì per i cliccabili** | AccessKit vero sui controlli; AT-SPI solo su `campi` |
| Hover e pressione animati | **sì** | kpi hover 0, velo di pressione del nucleo |
| Zero `px(` di spaziatura | **sì** | 0/0 nel cricchetto, kpi px 0 |
| Uscite animate su ogni overlay | **quasi** | `floating.rs` senza uscita, ammesso in guardia |
| Imposto da guardie | **sì** | `interact_guard`, `style_guard`, `presence_guard`, `albero.py`, `atspi.py` (gli ultimi due solo in `--full`) |

Nella libreria il traguardo 1 è **raggiunto con due eccezioni piccole** (pannello fluttuante, popover da tastiera). Per la regola del PIANO («un traguardo si dichiara raggiunto solo con la misura sulle app») **non è ancora dichiarabile**: la guardia `kosmos::guard` è chiamata dai test delle app (AD-10 chiusa) ma le app hanno ancora 1.003 (Athena) e 3.162 (Riftgate) catene `div`, e nessuna misura dice quanti cliccabili scritti a mano nelle app restano senza focus o ruolo (`albero.py --app` esiste ma non trovo una riga di misura recente sulle app). Il traguardo 1 è anche più stretto delle feature passive: non chiede ruoli ai non interattivi, che è proprio la parte che manca.

**Traguardo 2 (resa)** — «per ogni limite della tabella esiste una strada in Rust che funziona, e una pagina "Resa" che il web non batte.»

| Limite (PIANO §Da dove si parte) | Stato |
|---|---|
| Sfocatura di sfondo per elemento | **aperto** (nessun `fx`, nessuna prova GPUI Fast) |
| Gradienti radiali e conici | **aperto** (patch solo nel ramo `wt/s11`) |
| Tracking | **aperto** (token senza applicazione) |
| A capo bilanciato | **fatto** in Rust (`balance.rs`, da F1) |
| Sticky | **emulato** (`ScrollArea::sticky_header`) |
| Pagina «Resa» con tavola di fedeltà | **assente** (R-12) |

**Non raggiunto**: 2 limiti su 5 hanno una strada in Rust, 0 su 3 di quelli che fanno «resa» (sfocatura, gradienti, tracking). F2 non è iniziata: dal 24/11 l'ordine delle fasi è F1 → F3 → F2 → F4, e il lavoro è andato in F3 e nelle richieste delle app. Le cose di resa arrivate intanto (molla vera, velo sfumato di scorrimento, layout animato, `Picture`) sono di F1 o delle richieste, non di F2.

## Cosa manca e cosa si può fare (in ordine d'impatto)

1. **Iniziare F2 dal nucleo di `fx` (R-00, R-01, R-04, R-05)**. È l'unica via al traguardo 2 e copre 6 righe ferme (sfocatura, radiali/conici, rumore, ombre interne, bordi sfumati generali, skeleton shimmer come effetto). Lo spike `examples/fx_spike` e le soglie sono già scritti. Sforzo: **grande** (4-6 voci opus/sonnet, più giorni di autopilota); serve prima chiudere o mettere in pausa F3 (12 voci aperte), perché l'ordine del PIANO mette F2 dopo F3.
2. **Tracking applicato (R-07)**. Una riga sola ma visibile su ogni titolo del preset `athena` e chiesta dal mockup approvato; ha già token e posa dei glifi di `balance.rs` da riusare. Sforzo: **medio** (una voce opus).
3. **Ruoli AccessKit per i non interattivi**. Far scrivere a `Probe` anche `.role(..)`/nome su `Heading`, `Alert`, `Table`, `ColumnHeader`, `List`, `Image` (la mappatura c'è già in `interact/mod.rs:260-283`) e allargare `atspi.py` da `campi` a tutte le pagine (come `albero.py`). Chiude la guardia più «di carta» rimasta. Sforzo: **piccolo-medio** (una voce sonnet, ~32 siti; il tempo di `--full` sale).
4. **Misura del traguardo 1 sulle app**: `albero.py --app` su tutte le schermate demo di Athena e Riftgate, con riga in `MISURE.md`, e i difetti nei loro handoff. Senza, il traguardo non è dichiarabile per regola del PIANO. Sforzo: **piccolo** (haiku collaudatore), correzioni nelle app a seguire.
5. **Residui di tastiera**: popover apribile con Invio/Spazio sull'innesco (oggi `on_mouse_down` sul div), menu contestuale con Maiusc+F10 / tasto menu, uscita animata di `floating.rs` su `Presence`. Sforzo: **piccolo** (una voce sonnet, tre file, test in `focus_keys.rs`).
6. **Scrollbar nei 13 contenitori nudi** (palette, corpo del dialog, `DataView`, Workbench, `ThreePane`, settimana del calendario): passarli a `ScrollArea` e aggiungere `overflow_*_scroll()` alla guardia a cricchetto. Sforzo: **piccolo** (sonnet, regressione dei pixel attesa sulle pagine toccate).
7. **Shimmer vero dello skeleton** (gradiente lineare che scorre, già possibile senza `fx`) e uscita della pagina nell'`AppShell` (dissolvenza incrociata). Sforzo: **piccolo** ciascuna.
8. **Anello unico anche per la selezione** in `object_list/row.rs:366` e le altre 3 ombre a mano su token di `Elevation`. Sforzo: **piccolo**.
9. **Densità a runtime** (`Theme::with_density` o simile, compatta in Mono come diceva il piano della scala) e scala del testo provata in chiaro e mono a 760. Sforzo: **piccolo-medio**, cambia pixel (nuove baseline).
10. **Prove su dispositivo** (solo il proprietario o desktop-pc): portale chiaro/scuro e movimento ridotto, Orca, `Root` della selezione in un'app, resa non HiDPI e font di ripiego. Sforzo: **piccolo** in tempo, ma serve il PC di casa; chiude 5 righe tra P, D* e NV.

Ordine consigliato per il rapporto resa/sforzo: 5, 3, 6, 4 subito (piccoli, chiudono il traguardo 1 per davvero); poi 2 e 1 (F2), che sono la parte che oggi distingue Kosmos da un'app web solo in peggio.

## Non verificato in questa rilettura

Nessuna build e nessun test eseguito: i test citati sono letti nel sorgente. Non rilette: durata d'uscita del dialog, interrompibilità di `Presence`, scala del testo, preset ad alto contrasto, `Root` nella vetrina, hover istantaneo del preset mono (`list_row_hover_instant`), esito attuale di `verify.sh --full`, `albero.py` e `atspi.py` (mi fido che siano verdi perché F1 si è chiusa con essi). Le righe NV del 24/11 restano NV salvo «area minima di clic». I conteggi `grep` coprono `crates/kosmos/src/`; per i totali di `kpi.py` mi fido dello script.
