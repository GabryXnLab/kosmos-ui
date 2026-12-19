# Proposte: zed-ui

Fonte: Zed rev cb38974d3f5c, `crates/ui` e `crates/picker`, **GPL-3.0-or-later**, classe `solo-idea` (`FONTE.md`).
Ingressi: `confronto.md`, `famiglie.json`, le 4 schede (`schede/picker.md`, `pulsanti.md`, `menu-avvisi.md`,
`indicatori-dati.md`). La sintesi non ha letto la fonte: ogni fatto sulla fonte viene dalle schede, ogni fatto su Kosmos e
sulle app è stato letto nei loro repo (percorsi relativi alla radice di ciascun repo).

**Strada unica: clean-room.** Nessuna riga, nessun nome interno, nessun commento della fonte entra in Kosmos; chi
implementa riceve la scheda, non il percorso della fonte, e dopo il codice esegue `somiglianza.py` (vedi «Regole comuni»).
Nessuna riga in `THIRD-PARTY.md` (nulla copiato). I nomi dei builder citati nelle schede sono fatti dell'API pubblica:
in Kosmos si scelgono nomi propri, coerenti con quelli esistenti.

## Il confronto automatico, corretto a mano

- `Side` «in-kosmos» è un **falso positivo**: in Kosmos `Side` è il lato dell'etichetta del radar
  (`crates/kosmos/src/plot/chart/radar_geom.rs:87`), nella fonte è il lato di ridimensionamento della finestra del picker.
- `Section` / `SectionHeader` combaciano per nome; nella fonte sono parti della modale, in Kosmos `SectionHeader` è
  un'intestazione generica. Non cambia nessuna proposta.
- La domanda delle app è quasi sempre «—» nel confronto. Letta con `rg` nei repo (solo i checkout principali, non le
  worktree):

| app | dove | cosa mostra |
|---|---|---|
| Athena | `apps/athena-desktop/src/screens/study/message_actions.rs:36` | azione «copia» sotto una risposta: scrive negli appunti senza riscontro visivo |
| Athena | `handoff/kosmos-2/README.md:77` (KS3-23) | «manca un `Chip` a interruttore» per `sim_panel/view.rs:167` |
| Athena | `apps/athena-desktop/src/app/palette.rs:23-24, 104` | usa `on_open_palette`, `on_palette_query`, `open_palette` |
| Riftgate | 13 file di `desktop-native/src/` con `write_to_clipboard` (es. `screens/terminal/view.rs`, `screens/vpn/new_wg.rs`, `screens/access/grants.rs`) | copia senza un componente comune |
| Riftgate | `desktop-native/src/screens/terminal/quick_panel.rs:534-616` | un selettore proprio: query, righe filtrate, sezioni, testo «vuoto», note sulle nascoste |
| Riftgate | `desktop-native/src/app/palette.rs`, `app/shell.rs` | palette di Kosmos |
| Riftgate | `desktop-native/src/screens/files/mod.rs`, `screens/terminal/view.rs` | `context_menu(` di Kosmos |
| Iris | — | nessuna domanda vista per queste famiglie |

## Valore

valore = (1 + D) × G × 100 ÷ C, con D = app con domanda vista (0-2), G = genericità (1 una sola app, 2 una famiglia di
componenti, 3 ogni vista), C = righe stimate di codice più test. Le C sono stime, non misure. Strada di tutte: clean-room;
licenza della fonte: GPL-3.0-or-later, licenza del risultato quella di Kosmos.

| # | proposta | valore | D | G | C | strada | licenza | rischio |
|---|---|---|---|---|---|---|---|---|
| 01 | **Chip a interruttore**: `Pill` (o un tipo accanto) con stato acceso/spento, ruolo e stato «premuto» da `components/interact`, fondo e bordo dal tono di `Palette`. Oggi `Pill::on_click` esiste ma senza stato (`components/badge.rs:49`), `ChipGroup` ha lo stato solo per un gruppo (`components/chip_group.rs:55`) | 8,0 | 1 | 2 | 50 | clean-room (scheda pulsanti §Come starebbe 1) | GPL → nessuna copia | basso; decidere se metodo di `Pill` o tipo nuovo (regola agy se tipo nuovo) |
| 02 | **Corrispondenze evidenziate**: `fuzzy_score` (`overlays/fuzzy.rs:26`) dà solo il punteggio; una variante che restituisce anche le posizioni (offset in **byte** UTF-8), un testo con intervalli evidenziati dai token, unione di più parti con offset sommati, e la palette che li disegna | 7,5 | 2 | 3 | 120 | clean-room (scheda picker §Metodologia, §Test) | GPL → nessuna copia | basso; test con testo non ASCII (greco, accenti: `fuzzy_score` ignora gli accenti, quindi le posizioni vanno riportate sul testo originale) |
| 03 | **CopyButton**: `IconButton` che copia un testo e per un tempo da `Motion` mostra la spunta e «Copiato» (`Labels`, it ed en), stato per id, nessuno stato nel chiamante | 7,5 | 2 | 2 | 80 | clean-room (scheda pulsanti §Cosa fa, §Metodologia) | GPL → nessuna copia | basso; componente nuovo: regola agy normale |
| 04 | **ProgressBar oltre il massimo** e **quota minima visibile**: colore d'errore di `Palette` sopra 1,0, una quota minima a valore zero misurato; `None` resta «non misurabile» com'è già (`components/progress.rs:15`) | 5,0 | 0 | 2 | 40 | clean-room (scheda indicatori §Cosa fa) | GPL → nessuna copia | basso; la quota minima non deve far sembrare misurato un `None` |
| 05 | **Test di comportamento dei menu** su `PopupMenu`/`context_menu` di Kosmos (`panels/menu.rs:207`): frecce che saltano intestazioni e separatori e vanno a capo, Home/End, Invio su voce disabilitata non esegue, destra/sinistra apre e chiude il sottomenu, Esc chiude solo il sottomenu, focus che torna all'elemento di prima, «la tastiera vince finché il mouse non si muove» | 4,0 | 1 | 3 | 150 | clean-room (scheda menu-avvisi §Focus, §Stati): solo test, nessun componente | GPL → nessuna copia | medio: `PopupMenu` è di gpui-component; un test rosso si corregge in Kosmos se si può, altrimenti è una segnalazione a monte (strada B di `docs/RENDERER.md`), mai un test indebolito |
| 06 | **CountBadge ancorato**: bollino in alto a destra del genitore, tetto «99+» come funzione di `Labels`; oggi `Button::badge` è in linea (`components/button.rs:116`) | 3,3 | 0 | 2 | 60 | clean-room (scheda pulsanti §Come starebbe 4) | GPL → nessuna copia | basso; da fare alla prima domanda |
| 07 | **Navigazione a frecce fra focalizzabili qualunque** con scorrimento fino all'elemento. `bind_navigation_keys` **non** la copre: registra `alt-left`/`alt-right` per la cronologia (`modules/navigation.rs`, `docs/catalogo/modules.md`) | 3,0 | 0 | 3 | 100 | clean-room (scheda menu-avvisi §Cosa fa, «Navigable») | GPL → nessuna copia | medio: deve passare da `components/interact` (`interact_guard`) |
| 08 | **Picker generico con delegato** in `overlays/`: contratto (conteggio, selezionato, disegno di una riga, conferma, annulla, segnaposto, «nessun risultato»), righe non selezionabili saltate in cerchio, doppio aggiornamento (subito e a calcolo finito) con conferma in sospeso, `Presence` per l'uscita; la `CommandPalette` (`overlays/palette.rs:118`) diventa il primo delegato, il selettore rapido di Riftgate il secondo possibile | 2,0 | 2 | 3 | 450 | clean-room (scheda picker intera) | GPL → nessuna copia | **alto**: cambia il nucleo della palette usata da due app; serve un contratto deciso da opus prima, e la regressione delle palette (`scripts/regressione.sh --app`) prima/dopo |
| 09 | **Facepile**: pila di `Avatar` sovrapposti con bordo del colore di superficie e «+N» (`Labels`) | 2,0 | 0 | 2 | 100 | clean-room (scheda indicatori §Come starebbe 1) | GPL → nessuna copia | basso; l'`Avatar` di Kosmos ha solo le iniziali (`components/avatar.rs:13`): l'immagine e l'indicatore di disponibilità sarebbero una voce a parte |
| 10 | **SplitButton** (azione più freccia di menu in un riquadro, raggi per lato con `Shape::inner`) | 2,0 | 0 | 2 | 100 | clean-room (scheda pulsanti §Come starebbe 3) | GPL → nessuna copia | basso; nessuna domanda: rinviata |
| 11 | **DiffStat** (conteggi aggiunte/rimozioni con separatore delle migliaia, colori di stato da `Palette`, «—» se ignoto) | 2,0 | 0 | 1 | 50 | clean-room (scheda indicatori §Cosa fa) | GPL → nessuna copia | basso; rinviata finché Riftgate non mostra diff |
| 12 | **Voci appiccicose** in `TreeView`: gli antenati della prima riga visibile restano fermi in alto, quello «in deriva» scorre via | 1,0 | 0 | 2 | 200 | clean-room (scheda indicatori §Cosa fa, solo l'algoritmo a parole) | GPL → nessuna copia | medio: `TreeView` è virtualizzato, nessuna allocazione per fotogramma; misura con `KOSMOS_FRAME_STATS` |
| 13 | **Voce di menu ricca**: azione secondaria a fine riga visibile in hover/selezione e pannello di documentazione accanto alla voce selezionata | 1,0 | 0 | 2 | 200 | clean-room (scheda menu-avvisi §Come starebbe 1-2) | GPL → nessuna copia | medio: dipende da quanto `PopupMenu` di gpui-component si lascia estendere (non verificato) |
| 14 | **Colonne a ridistribuzione** in `DataTable`: il trascinamento sposta larghezza fra vicine con minimi, doppio clic ripristina, colonne nascoste cedono la quota, **e** accesso da tastiera al divisore (la fonte non lo ha). Oggi c'è già il ridimensionamento semplice (`col_resizable(true)`, `data/table.rs:154`) | 0,8 | 0 | 2 | 250 | clean-room (scheda indicatori §Cosa fa, §Test) | GPL → nessuna copia | medio: il ridimensionamento è di `TableState` di gpui-component, la ridistribuzione andrebbe sopra |
| 15 | **ChoiceCard** (riga-scheda con radio o casella, descrizione, «non valido») | — | 0 | 2 | — | clean-room | GPL → nessuna copia | prima verificare se `RadioGroup` con descrizione la rende inutile (non verificato) |
| 16 | **Scrollbar a rivelazione** (comparsa e scomparsa animate, politica «solo scorrimento» o «anche contenuto», pollice minimo) | — | 0 | 3 | — | clean-room (scheda indicatori §Come starebbe 5) | GPL → nessuna copia | `ScrollArea` usa la scrollbar di gpui-component (`components/scroll_area.rs:157`): prima misurare cosa fa già; valore non stimato |

Ordine consigliato: 01, 02, 03 subito (domanda vista, costo basso); 04 e 05 insieme (piccoli, rafforzano ciò che c'è); 07
prima di 08 (il picker ne userebbe la navigazione); 08 solo con un contratto scritto da opus; 06, 09-16 rinviate alla prima
domanda.

### Già coperto (nessuna voce)

| idea della fonte | in Kosmos |
|---|---|
| guide di rientro dell'albero | `TreeView`, «righe di 28 px con guide di rientro» (`components/tree/render.rs:1`, `tree/flat.rs:20`) |
| angoli concentrici (raggio interno = esterno − bordo − margine) | `Shape::inner` |
| tooltip con scorciatoia a destra | `tooltip(text, shortcut)` (`components/tooltip.rs:26`); la riga «meta» attenuata no, ma nessuna domanda |
| Banner (avviso a tutta larghezza con gravità) | `Callout` (`Callout::info/success/warning/error`; `Callout::tone` è un alias, `docs/catalogo/non-esiste.md`) |
| valore ignoto della barra | `ProgressBar::new(None)` |
| spinner con rotazione e movimento ridotto | `Spinner` (`Motion::spin`, fermo col movimento ridotto) |
| menu al punto del clic destro, con uscita animata | `context_menu` (`panels/menu.rs:207`) |
| dropdown con ricerca | `Combobox` (`components/combobox.rs:26`), `menu_dropdown`, `menu_button` |
| modale, toast, kbd, schede, tabella virtualizzata, avatar, interruttori | `Dialog`, `Toast`, `Kbd`, `Tabs`, `DataTable`, `Avatar`, `Switch`, `Checkbox` (`docs/catalogo/INDICE.md`) |

Nessuna proposta coincide con un alias o una riga di `docs/catalogo/non-esiste.md` (cercati: Chip, CopyButton, Picker,
Facepile, CountBadge, Navigable, SplitButton, DiffStat). In `INDICE.md` non esistono `CopyButton`, `CountBadge`,
`Facepile`, `SplitButton`, `ChoiceCard`, `DiffStat`, `Picker` né una funzione di evidenziazione.

### Da non portare

Componenti di dominio della fonte (AI, collaborazione, aggiornamento, stato vuoto del progetto), picker ridimensionabile
con dimensione persistita, multi-selezione del picker, piede con menu di azioni, modalità vim delle scorciatoie, gruppi di
toggle con una sosta di tab per cella (meglio le frecce, già di `Segmented`/`RadioGroup`), ogni manopola di stile libera
(colori, altezze, opacità passati dal chiamante), durate e colori scritti nel componente.

## Regole comuni alle voci

- **Clean-room** (fonte GPL-3.0-or-later, `solo-idea`): l'implementatore legge **solo** la scheda indicata nella voce, mai
  il sorgente di Zed, né per «controllare un dettaglio». Nessun nome interno o commento della fonte nel codice. Test
  scritti da zero dai comportamenti della scheda. Alla fine:
  `python3 scripts/ricognizione/somiglianza.py <file> <cache>/kosmos-ricognizione/zed-ui@HEAD`, dove `<cache>` è la
  cartella `.cache` della home (qui non si scrive il percorso: la barriera vieta i percorsi di home nei documenti); deve
  uscire 0 su ogni file nuovo o cambiato.
- **Solo token**: colori da `Palette`, durate da `Motion` (zero col movimento ridotto), distanze da `Space`, raggi da
  `Shape`; focus, ruolo, etichetta, hover e pressione da `components/interact`; overlay con `presence`; testi in
  `src/labels.rs` (it ed en). Le guardie (`style_guard`, `interact_guard`, `presence_guard`, `labels_guard`) devono restare verdi.
- **Regola agy** (`CLAUDE.md`, «Fatto per una voce UI»): un componente nuovo (03, 06, 09, 10, 11, e 01 se diventa un tipo)
  nasce da `agy-ui costruisci`; agy riceve la scheda o un riassunto a parole, mai la fonte. Un'estensione di un componente
  che c'è (04, 05, 02 nella palette) la fa Claude.
- Catalogo: `python3 scripts/catalogo.py` dopo un cambio di API pubblica, riga in `CHANGELOG.md`.

## Ipotesi delle schede non verificate

- picker: l'assenza di ruoli e etichette di accessibilità nel crate è dedotta, non provata; `shape.rs` e `footer.rs` letti
  solo nelle firme; il comportamento a runtime non è stato provato.
- menu-avvisi: il comportamento di `PopupMenu` di gpui-component (sottomenu, perdita di focus, ritorno del focus) rispetto
  alla fonte non è verificato: è proprio ciò che la voce 05 misura. Ricerca per lettera e misure di prestazione non viste.
- indicatori-dati: la parte dello scrollbar oltre la riga 1000 e il rendering della tabella non letti.
- pulsanti: «nessuna domanda per SplitButton/Disclosure» è confermata dal `rg` sopra; `RadioGroup` contro ChoiceCard non verificato.
- La scheda menu-avvisi propone di confrontare `Navigable` con `bind_navigation_keys`: **verificato**, non lo copre (voce 07).
- La scheda indicatori dà «guide d'indentazione» come candidata: **verificato**, `TreeView` le ha già.

## Voci pronte

Proposte 01-05 → `RCP-zed-ui-01`…`05`; 07 → `RCP-zed-ui-06`; 08 → `RCP-zed-ui-07`. Le altre restano senza voce finché
un'app non le chiede.

```json
[
  {
    "id": "RCP-zed-ui-01",
    "descrizione": "Chip a interruttore in Kosmos (domanda: Athena KS3-23, sim_panel). Stato acceso/spento su una chip singola, come metodo di `Pill` (crates/kosmos/src/components/badge.rs) o tipo accanto se l'API lo chiede; stato premuto, ruolo e anello da components/interact; fondo e bordo dal tono di Palette, raggio da Shape, padding da Space; nessun colore o altezza dal chiamante. Strada: clean-room da docs/ricognizioni/zed-ui/schede/pulsanti.md (§Stati, §Come starebbe 1), fonte GPL-3.0-or-later solo-idea: non aprire il sorgente della fonte. Se diventa un tipo nuovo, regola agy.",
    "prova": "test: clic alterna lo stato e chiama il gestore una volta; dump di kosmos::inspect con ruolo e stato premuto; catture con scripts/scatta.sh nei due temi e mono, acceso/spento/hover/focus (KOSMOS_FORCE_STATE), a 1280 e 760 px; python3 scripts/ricognizione/somiglianza.py <file> <cache>/kosmos-ricognizione/zed-ui@HEAD esce 0 su ogni file toccato; python3 scripts/catalogo.py; scripts/agent/verify.sh verde",
    "esecutore": "sonnet",
    "dopo": [],
    "passes": false
  },
  {
    "id": "RCP-zed-ui-02",
    "descrizione": "Corrispondenze evidenziate: accanto a `fuzzy_score` (crates/kosmos/src/overlays/fuzzy.rs) una funzione che restituisce punteggio e posizioni della corrispondenza in offset di byte UTF-8 del testo originale (anche se il confronto ignora maiuscole e accenti); un testo con intervalli evidenziati (colore ed eventuale peso dai token), con unione di più parti che somma gli offset; la CommandPalette disegna le etichette evidenziate. Strada: clean-room da docs/ricognizioni/zed-ui/schede/picker.md (§Cosa fa, §Test, §Metodologia), fonte GPL-3.0-or-later solo-idea: non aprire il sorgente della fonte.",
    "prova": "test puri: posizioni su ASCII, su greco e su lettere accentate (offset in byte validi, ai confini dei caratteri); unione di due parti con offset sommati; punteggio invariato rispetto a fuzzy_score; catture della palette con una query nei due temi e mono; python3 scripts/ricognizione/somiglianza.py <file> <cache>/kosmos-ricognizione/zed-ui@HEAD esce 0; python3 scripts/catalogo.py; scripts/agent/verify.sh verde",
    "esecutore": "sonnet",
    "dopo": [],
    "passes": false
  },
  {
    "id": "RCP-zed-ui-03",
    "descrizione": "CopyButton: bottone a icona che copia un testo negli appunti e per una durata di Motion mostra la spunta (colore di successo di Palette) e il tooltip «Copiato»; stato per id, il chiamante non tiene stato; testi nuovi in src/labels.rs (it ed en); focus e ruolo da components/interact; disabilitato supportato. Domanda: Athena (message_actions, azione copia) e 13 file di Riftgate con write_to_clipboard. Componente nuovo: regola agy (agy-ui costruisci, con il riassunto a parole della scheda, mai la fonte). Strada: clean-room da docs/ricognizioni/zed-ui/schede/pulsanti.md (§Cosa fa, §Prestazioni, §Metodologia), fonte GPL-3.0-or-later solo-idea: non aprire il sorgente della fonte.",
    "prova": "test GPUI: il clic scrive il testo negli appunti e passa allo stato copiato, che torna a riposo dopo la durata (zero col movimento ridotto); due bottoni con id diversi non si influenzano; catture nei due temi e mono, riposo e copiato, a 1280 e 760 px; python3 scripts/ricognizione/somiglianza.py <file> <cache>/kosmos-ricognizione/zed-ui@HEAD esce 0; python3 scripts/catalogo.py; scripts/agent/verify.sh verde",
    "esecutore": "sonnet",
    "dopo": [],
    "passes": false
  },
  {
    "id": "RCP-zed-ui-04",
    "descrizione": "ProgressBar (crates/kosmos/src/components/progress.rs): valore oltre 1,0 disegnato pieno col colore d'errore di Palette (un metodo per chiederlo, o di default: scelta nella voce, detta nel rapporto); quota minima visibile per un valore misurato zero o quasi; `None` resta la traccia vuota «non misurabile», mai la quota minima. Strada: clean-room da docs/ricognizioni/zed-ui/schede/indicatori-dati.md (§Cosa fa, Progress), fonte GPL-3.0-or-later solo-idea: non aprire il sorgente della fonte.",
    "prova": "test: Some(0.0) mostra la quota minima, None no, Some(1.4) usa il colore d'errore; catture nei due temi e mono con 0, 0,5, 1,4 e None; python3 scripts/ricognizione/somiglianza.py <file> <cache>/kosmos-ricognizione/zed-ui@HEAD esce 0; scripts/agent/verify.sh verde",
    "esecutore": "sonnet",
    "dopo": [],
    "passes": false
  },
  {
    "id": "RCP-zed-ui-05",
    "descrizione": "Test di comportamento dei menu di Kosmos (crates/kosmos/src/panels/menu.rs, context_menu e menu con sottomenu): frecce che saltano intestazioni e separatori e vanno a capo; Home/End; Invio senza selezione chiude, su voce disabilitata non esegue; freccia destra apre il sottomenu col focus sulla prima voce, sinistra torna al padre sulla voce innesco; Esc nel sottomenu chiude solo lui; alla chiusura il focus torna all'elemento che lo aveva, se era nel menu; la tastiera vince finché il mouse non si muove. Solo test: un test rosso si corregge in Kosmos se il difetto è suo, altrimenti si annota come segnalazione a monte per gpui-component e il test resta (ignorato con il motivo), mai indebolito. Strada: clean-room da docs/ricognizioni/zed-ui/schede/menu-avvisi.md (§Stati, §Focus, tastiera, accessibilità, §Test), fonte GPL-3.0-or-later solo-idea: non aprire il sorgente della fonte.",
    "prova": "i test nuovi in crates/kosmos/tests (finestra GPUI di prova) verdi o ignorati con il motivo e la segnalazione; python3 scripts/ricognizione/somiglianza.py <file> <cache>/kosmos-ricognizione/zed-ui@HEAD esce 0; scripts/agent/verify.sh verde",
    "esecutore": "sonnet",
    "dopo": [],
    "passes": false
  },
  {
    "id": "RCP-zed-ui-06",
    "descrizione": "Navigazione a frecce su/giù fra elementi focalizzabili qualunque di una vista, nell'ordine di registrazione, con scorrimento fino all'elemento a fuoco; non è bind_navigation_keys (quello è la cronologia alt-left/alt-right). Focus e anello solo da components/interact. Strada: clean-room da docs/ricognizioni/zed-ui/schede/menu-avvisi.md (§Cosa fa, Navigable), fonte GPL-3.0-or-later solo-idea: non aprire il sorgente della fonte.",
    "prova": "test GPUI: giù e su seguono l'ordine di registrazione, l'elemento a fuoco fuori vista viene portato in vista, un elemento disabilitato si salta; python3 scripts/albero.py sulla pagina di vetrina che lo usa senza difetti nuovi; python3 scripts/ricognizione/somiglianza.py <file> <cache>/kosmos-ricognizione/zed-ui@HEAD esce 0; python3 scripts/catalogo.py; scripts/agent/verify.sh verde",
    "esecutore": "sonnet",
    "dopo": [],
    "passes": false
  },
  {
    "id": "RCP-zed-ui-07",
    "descrizione": "Picker generico con delegato in crates/kosmos/src/overlays/: prima un contratto scritto (trait del delegato con quasi tutto opzionale: conteggio, selezionato, disegno di una riga, conferma, annulla, segnaposto e «nessun risultato» da Labels, riga selezionabile sì/no), navigazione che salta le righe non selezionabili in cerchio, aggiornamento subito e a calcolo finito con conferma in sospeso, uscita animata con presence; poi la CommandPalette (overlays/palette.rs) riscritta come primo delegato, senza cambiare la sua API pubblica. Anteprima, multi-selezione e ridimensionamento esclusi. Strada: clean-room da docs/ricognizioni/zed-ui/schede/picker.md (intera), fonte GPL-3.0-or-later solo-idea: non aprire il sorgente della fonte.",
    "prova": "test con un delegato finto (righe selezionabili sì/no): la tastiera salta le non selezionabili, nessuna selezionabile non cambia nulla, clic su una non selezionabile non conferma, Invio durante un calcolo agisce sul risultato finale; i test esistenti della palette verdi; scripts/regressione.sh --app sulle palette di Athena e Riftgate prima/dopo senza pixel diversi; python3 scripts/ricognizione/somiglianza.py <file> <cache>/kosmos-ricognizione/zed-ui@HEAD esce 0; python3 scripts/catalogo.py; scripts/agent/verify.sh --full verde",
    "esecutore": "opus",
    "dopo": ["RCP-zed-ui-02", "RCP-zed-ui-06"],
    "passes": false
  }
]
```
