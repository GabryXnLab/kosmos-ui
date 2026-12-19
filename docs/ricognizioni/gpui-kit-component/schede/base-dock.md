# Scheda: base/dock (DockArea, alberi di layout, gruppi di schede, trascinamento)

Fonte: `crates/base/src/dock/` di gpui-kit-component@370ff11, Apache-2.0 (copiabile). 12.256 righe in totale, ma circa
2/3 sono test: `dock_area.rs` 5.547 (la parte di produzione arriva a ~2.400, poi `mod tests` da :2424), `tab_group.rs`
1.938 (produzione fino a ~1.000), `state_convert.rs` 673, `layout/edit.rs` 741, `layout/normalize.rs` 532.

## Cosa fa
- Layout agganciabile: una regione centrale piu fino a tre dock (sinistro, destro, basso). Ogni regione e un albero
  di dati puro (`PaneTree`) con nodi `Split` (asse, figli, misure) e `Tabs` (pannelli, indice attivo); un pannello
  vive solo dentro un `Tabs` (`mod.rs:1-30`, `layout/node.rs`, `layout/tree.rs:52-103`).
- L'albero e la fonte di verita; gli id dei nodi (`NodeId`) sono stabili a ogni modifica, quello dei pannelli
  (`PanelId`) e l'id dell'entita (`mod.rs:14-27`, `layout/node.rs:6-21`). `DockArea` riconcilia l'albero con le entita
  (crea quelle nuove, scarta quelle sparite chiamando `on_removed`, spinge misure e indice attivo): in regime
  stabile non crea ne scarta nulla, e un trascinamento non azzera i contenitori non toccati (`mod.rs:30-50`).
- `normalize` (`layout/normalize.rs:19-60`): visita post-ordine ripetuta fino al punto fisso, idempotente, senza
  puntatori al padre. Regole: contenitore vuoto rimosso; split con un figlio sostituito dal figlio (eredita la
  misura); split dentro split dello stesso asse appiattito; indice attivo limitato; radice preservata secondo `RootKind`.
- Modifiche (`layout/edit.rs:48-110`): inserisci, rimuovi, sposta un pannello verso `InsertTarget` (in un gruppo a un
  indice, oppure accanto a un nodo con `Placement` e misura), seleziona, imposta misure. Ognuna normalizza e riporta
  solo `changed()` (`edit.rs:36-42`: i campi piu ricchi furono tolti perche costavano un clone dell'albero).
- Dock: apri/chiudi, comprimibile, misura limitata dal centro minimo e dal dock opposto (`dock_placement.rs:20-125`);
  zoom di un gruppo; blocco globale (`locked`); centro svuotabile o no (`dock_area.rs:231-280, 860-880`).
- Persistenza: `dump`/`load` su `DockAreaState` (serde), pannelli ricostruiti da un `PanelRegistry` globale per nome;
  un pannello sconosciuto diventa un segnaposto (`dock_area.rs:959-1109, 2153-2195`, `registry.rs:59-119`,
  `state_convert.rs:15-72`). I nomi scritti su disco sono contratto, non nomi di tipo (`state_convert.rs:6-9`).
- Separazione comportamento / aspetto: due trait di resa (`DockAreaRenderer` :2281, `TabGroupRenderer`
  `tab_group.rs:931`) con tutti i metodi opzionali (cornice, maniglia di divisione, barra schede, indicatore di
  rilascio, vuoto). Il renderer non vede mai eventi di trascinamento: la base li aggancia agli elementi restituiti.
  Senza renderer il dock funziona e disegna solo i pannelli (`mod.rs:52-90`, `dock_area.rs:2393`).

## Stati
Dock aperto/chiuso/in ridimensionamento (`dock_placement.rs:130-210`); gruppo attivo, compresso, zoomato, bloccato,
trascinabile, rilasciabile, chiudibile (`TabGroupContext`, `tab_group.rs:796-890`, vincoli a :62-150); pannello
visibile, chiudibile, zoomabile (`panel.rs:21-97`); bersaglio di rilascio con zona (sinistra, destra, alto, basso, centro).

## API pubblica (nomi)
- `DockArea`: new, with_renderer, set_center, set_dock, remove_dock, toggle_dock, set_dock_size, set_dock_collapsible,
  add_panel, add_panel_view, remove_panel, move_panel, select_panel, set_split_sizes, split_at, set_zoomed_in/out,
  set_locked, set_center_emptiable, set_center_min_size, load, dump, layout, panel (`dock_area.rs:128-1045`).
- `DockLayout` builder: h_split, v_split, tabs, child, panel, panel_view, active_index (`layout/builder.rs:41-114`).
- Trait `Panel` (panel_name, visible, closable, zoomable, set_active, set_zoomed, on_added_to, on_removed, dump) e
  `PanelView` per `Entity<T>` (`panel.rs:21-160`); eventi `PanelEvent` (zoom, layout cambiato) e `DockEvent`
  (`LayoutChanged`, `DragDrop`) (`dock_area.rs:39`).
- `TabGroup`: select_tab, close_panel, toggle_zoom, context; `TabGroupContext` espone i callback che il renderer invoca
  (`tab_group.rs:246-285, 878-913`). `DockSizing`, `DragPanel`, `DropIndicator`, `split_placement_at` (`drag.rs`).
- `register_panel(cx, nome, deserializza)` (`registry.rs:111`).

## Focus, tastiera, accessibilita
- Il gruppo e `Focusable` e delega al pannello attivo, con il proprio handle se vuoto (`tab_group.rs:703-706`);
  scegliere una scheda sposta il focus sul pannello (`:252, 486-490`). Chiudere un dock che contiene il focus lo passa
  a un'altra regione (`dock_area.rs:350-358, 400-415`); spostare un pannello conserva il focus se lo aveva (`:720`).
- Non ho trovato scorciatoie da tastiera ne ruoli o etichette di accessibilita nel modulo (solo `track_focus`,
  `tab_group.rs:735`): il rilascio e solo da puntatore. In Kosmos servono tutti e due, via `components/interact`.

## Prestazioni
Nessuna virtualizzazione (non serve). Il costo e nella riconciliazione: diff per id, cache di entita per `NodeId`
(`CachedSplit`, `dock_area.rs:60-85`), nessun clone dell'albero a ogni modifica (`edit.rs:36`). Il normalize ha un tetto
di 64 passate (`normalize.rs:10`). Allocazioni per fotogramma: non misurate. L'indicatore di rilascio anima solo fra
due posizioni, con `epoch` e `drag_session_id` per scartare animazioni di un trascinamento vecchio (`drag.rs:156-215`,
`tab_group.rs:566`). Le zone di rilascio sono soglie fisse 35% / 65% (`drag.rs:269-283`).

## Test
Algebra senza finestra: 12 test in `normalize.rs` (tra cui vuoti rimossi, split a un figlio, appiattimento, indice
limitato), 17 in `edit.rs`, 2 in `tree.rs`, 18 in `state_convert.rs`, 4 in `drag.rs` (geometria dei segnaposto). Con
finestra: 74 `gpui::test` in `dock_area.rs`, 30 in `tab_group.rs`, 2 in `panel.rs`; supporto in `test_support.rs`
(`TestPanel`). Il codice ha asserzioni di idempotenza (`normalize.rs:40-50`). Non eseguiti da me.

## Metodologia
- Struttura come valore, entita come proiezione: la correttezza si prova con `#[test]` puri (`mod.rs:95-125`).
- Un solo punto di collasso (`normalize`) al posto di rimozioni ricorsive verso il padre.
- Identita stabile + riconciliazione per diff; formato persistito canonico perche normalizzato.
- Seam comportamento/aspetto con default minimo per ogni gancio; contesto risolto + callback passati al renderer.
- Nomi di persistenza come contratto separato dai nomi dei tipi.

## Come starebbe in Kosmos
- Oggi: Kosmos ha `SideDock` (dock destro), `Panel` (slot di griglia), `Workbench` (banco con ispettore e console),
  `Split` e `Tabs` separati; nessun albero di pannelli riposizionabili, ne persistenza di layout, ne trascinamento fra
  gruppi (`docs/catalogo/INDICE.md`: SideDock, Workbench, Panel, Split, Tabs; `scripts/api.sh` sulle stesse voci).
  Il confronto segna tutti i simboli di `base/dock` come mancanti (`confronto.md:41-49`).
- Candidato: nucleo dati (`layout/*`, `state*`, `registry`, `drag::split_placement_at`, `DockSizing`) in un modulo
  neutro, testabile senza `App`; sopra, un `DockArea` che prende l'aspetto da Kosmos con un renderer unico (non
  un trait per app): maniglia e divisori da `Palette`/`Shape`, ombra e livelli di superficie del dock da `Elevation`,
  misure e margini da `Space`, soglie 35/65 e `PANEL_MIN` come costanti dei token o del modulo, mai px o colori scritti.
- Interazione: focus, anello, ruolo ed etichetta delle schede e delle maniglie da `components/interact`;
  aggiungere i comandi da tastiera mancanti (spostare scheda, ridimensionare con frecce, chiudere, zoom) con rilascio
  anche senza puntatore. Presenza animata dell'indicatore di rilascio e del dock che si apre da `presence`/`Motion`
  (con `KOSMOS_REDUCED_MOTION`); `presence_guard` vale per ogni overlay nuovo.
- Testi (chiudi, zoom, pannello non disponibile, vuoto) in `Labels` con una `DockLabels` (it/en), non nel componente.
- Ordine proposto: 1) albero + normalize + edit + stato (puro, ~1.500 righe con test); 2) `TabGroup` e trascinamento;
  3) `DockArea` e persistenza; 4) migrare `SideDock` come caso d'uso. Fuori scheda: resta da valutare se `Split`
  esistente di Kosmos regge le misure `Option<Pixels>` o va esteso.
- Domanda delle app: non misurata qui (vedi `confronto.md`); la persistenza e utile per Athena e Riftgate, ma solo
  se hanno davvero schermate a pannelli riordinabili.

## Licenza e strada
Apache-2.0, copiabile con attribuzione. Il codice dipende da `gpui_component` (`ResizableState`, `Theme::resizable`,
`gpui_component::dock::Panel`): le parti pure (`layout/`, `state.rs`, `state_convert.rs`, `registry.rs`, `drag.rs`,
`dock_placement.rs`) si portano quasi intatte; `dock_area.rs` e `tab_group.rs` vanno adattati ai token di Kosmos.
Attribuzione: conservare l'intestazione di copyright e la licenza Apache-2.0 sui file copiati, indicare le modifiche,
riportare il testo di `LICENSE-APACHE` della fonte; controllare se la fonte ha un `NOTICE` (nella radice non c'e) e
aggiungere una riga in `THIRD-PARTY.md` (il file non esiste ancora in Kosmos: crearlo). Strada: copia con attribuzione
per il nucleo puro, adattamento per la vista. Rischio: ~12k righe con molti test, `.rs` sotto 500 righe in Kosmos
(`dock_area.rs` e `tab_group.rs` vanno spezzati).
