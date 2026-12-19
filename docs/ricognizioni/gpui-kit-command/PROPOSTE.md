# Proposte: gpui-kit-command

Fonte: gpui-kit rev 370ff117f755, `crates/component/src/command/` (4010 righe Rust), Apache-2.0, classe `copiabile`
(copyright «2024 - 2026 Longbridge» in `LICENSE-APACHE` della fonte; nessun `NOTICE` nella radice, nessuna intestazione
di copyright nei file `command/`). Ingressi: `confronto.md`, `famiglie.json`, `schede/stato-palette.md`,
`schede/voci-gruppi.md`. In Kosmos: `crates/kosmos/src/overlays/palette.rs` (327 righe) e `overlays/fuzzy.rs` (255).

Il confronto per nome dà `Command`, `CommandItem`, `CommandGroup`, `CommandState` come «in-base»: esistono già in
gpui-component 0.11, che Kosmos eredita. Adottarli così come sono non conviene: disegnano con `cx.theme()` (state.rs:1024,
1051, 1063, 1073) e numeri scritti (`SEPARATOR_ROW_HEIGHT = 9.`, state.rs:36; `py(px(4.))`, state.rs:1072), fuori da
`interact`, `Space` e `Labels`. Le proposte portano **regole e piccole funzioni** nella `CommandPalette` di Kosmos.

## Domanda delle app (letta nei repo, non nel confronto automatico, che dava 0)

| app | dove | cosa mostra |
|---|---|---|
| Athena | `apps/athena-desktop/src/app/palette.rs:41` | comandi dinamici con `.disabled(!enabled)`: oggi le frecce si fermano su voci non eseguibili |
| Athena | `apps/athena-desktop/src/app/palette.rs:44-58` | risposta asincrona del servizio: «compare alla modifica successiva della query (Kosmos non rilegge il provider da solo)» |
| Riftgate | `desktop-native/src/app/palette.rs:14-19, 56` | palette propria, non di Kosmos: ogni comando è un `Box<dyn Action>` con icona e gruppo; un comando dinamico in testa (connessione rapida) |

## Valore

valore = (1 + D) × G × 100 ÷ C, con D = app con domanda vista (0-2), G = genericità (1 una sola app, 2 palette,
3 ogni lista di Kosmos), C = righe stimate di codice più test. Le stime di costo sono stime, non misure.

| # | proposta | valore | D | G | C | strada | licenza | rischio |
|---|---|---|---|---|---|---|---|---|
| 04 | Ruolo `ListBox` per la lista e `ListBoxOption` per le voci in `components/interact` (oggi `Role::ListItem`, palette.rs:215); la base lo usa già (state.rs:1209, 1339) | 10,0 | 0 | 3 | 30 | clean-room (mappatura di ruoli GPUI: un fatto, nessuna riga copiata) | — | basso: `albero.py` e i dump dell'ispettore cambiano ruolo; baseline dell'albero da aggiornare |
| 01 | Selezione che non si ferma sulle voci disabilitate: dopo ogni query la prima abilitata, nessuna se tutte disabilitate; frecce che saltano le disabilitate con giro (palette.rs:145, 158-165) | 6,7 | 1 | 3 | 90 | copia con attribuzione di `select_by` (state.rs:644-669) e `reset_selection` (state.rs:505-513), adattate a `shown`/`selected` | Apache-2.0 | basso: `selected` diventa `Option<usize>`; `run_selected` e il render da adattare |
| 05 | Esc a due tempi: con query non vuota la svuota, poi chiude (palette.rs:273-276, 281) | 6,7 | 0 | 2 | 30 | clean-room (comportamento descritto in scheda, state.rs:691-704) | — | medio: cambia l'uso già noto di Athena e Riftgate; **decisione del proprietario** prima di farla |
| 03 | `Command::action(Box<dyn Action>)` opzionale accanto all'`id`: alla conferma si spedisce l'azione; `Clone` col `boxed_clone`; scorciatoia mostrata ricavata dal binding reale se `shortcut` manca | 5,5 | 1 | 3 | 110 | copia con attribuzione dell'impl `Clone` di `CommandItem` (item.rs:21-33) e del ramo di `confirm` che spedisce l'azione (state.rs:715-720); resto clean-room | Apache-2.0 | medio: API pubblica nuova (catalogo, `INDICE.md`, CHANGELOG); sblocca la migrazione della palette di Riftgate, che resta una voce di Riftgate |
| 02 | Provider rileggibile e stato di attesa: `overlays::refresh_palette(cx)` rilancia il provider sulla query corrente; `set_palette_loading(bool)` mostra lo `Spinner` di Kosmos nel campo e nasconde «nessun risultato» finché non arriva la risposta | 5,0 | 1 | 3 | 120 | clean-room (idea di `set_loading`, state.rs:370, e del vuoto nascosto, state.rs:1271-1416; il meccanismo di Kosmos è diverso: provider sincrono) | — | medio: palette aperta come entità da raggiungere dall'esterno; testo nuovo in `Labels` (it, en) |
| 06 | Il passaggio del mouse sposta la selezione senza scorrere (oggi due evidenze diverse: hover e selezione, palette.rs:234); niente `scroll_to_item` a ogni render, solo dopo un passo da tastiera (palette.rs:243) | 5,0 | 0 | 2 | 40 | clean-room (state.rs:622-640 descritto: la riga tagliata sotto il cursore causerebbe un ciclo hover-scorri) | — | basso; catture dei due temi |
| 07 | `Command::checked(bool)`: spunta `IconName::Check` a destra, nascosta se c'è `shortcut` | 5,0 | 0 | 2 | 40 | clean-room (regola state.rs:1233) | — | basso: nessuna domanda vista; da fare solo con la prima app che lo chiede |
| 08 | Evidenziazione dei caratteri trovati nell'etichetta (`highlight_matches`) | 2,0 | 0 | 2 | 100 | clean-room; il punteggio fuzzy di Kosmos (fuzzy.rs:110-114) dovrebbe restituire le posizioni | — | medio: tocca `fuzzy.rs`; rinviata |
| 09 | Separatori espliciti con rimozione degli orfani dopo il filtro (state.rs:435-438) e `CommandGroup` come struttura | 1,7 | 0 | 2 | 120 | già coperto in parte: il `group` stringa raggruppa (palette.rs:185-189, fuzzy.rs:126-143) | — | rinviata finché un'app non lo chiede |
| 10 | Lista virtualizzata per migliaia di voci (state.rs:1370-1410, misure per riga) | 1,2 | 0 | 3 | 250 | clean-room su una lista virtuale di Kosmos ad altezza fissa (`Shape::control_h`): niente misure per riga | — | alto rispetto al guadagno; prima misurare quante righe dà la ricerca rapida di Athena |
| — | Filtro a sottostringa senza maiuscole (`contains_ignore_case`, item.rs:178-191) | — | — | — | 0 | già coperto: il fuzzy con punteggio di Kosmos è più ricco | — | — |
| — | Comandi dinamici in testa (connessione rapida di Riftgate) | — | — | — | 0 | già coperto: `on_palette_query` e `arrange` (fuzzy.rs:117-121) | — | — |
| — | `CommandState` intero come entità | — | — | — | 0 | non portare: dipende da `InputState`, `v_virtual_list`, `Scrollbar` e dal `Theme` di gpui-component | — | — |

Ordine consigliato per l'esecuzione (domanda prima del valore puro): 01, 03, 02, 04, poi 05 se il proprietario la
approva; 06 e 07 con la prima occasione sulla palette; 08-10 rinviate.

## Regole comuni alle voci

- **Solo token**: colori da `Palette` (selezione `hover` e barra `accent`, disabilitato `fg3`, spunta `accent`), durate
  da `Motion`, distanze da `Space` (`s1`..`s4`), raggi da `Shape`; nessun `rgb(`, `px(N)` o `Duration::from_millis(`
  nel componente (`style_guard`). Focus, ruolo, etichetta, hover e pressione solo da `components/interact`
  (`interact_guard`). Testi per l'utente solo in `src/labels.rs` (`PaletteLabels`, it ed en; `labels_guard`).
- **Copia con attribuzione** (voci 01 e 03): in testa al file che riceve il codice, un commento «Parti derivate da
  gpui-kit (https://github.com/longbridge/gpui-kit, rev 370ff117f755, `crates/component/src/command/<file>.rs`),
  Copyright 2024 - 2026 Longbridge, Apache License 2.0; modificato per Kosmos (token, interact, modello di
  `CommandPalette`)»; e la riga corrispondente in `THIRD-PARTY.md` nella radice di Kosmos, da creare con la prima voce
  di copia (colonne: componente Kosmos, file Kosmos, fonte, rev, file della fonte, licenza, copyright, «modificato»).
  Il testo della licenza Apache-2.0 c'è già in `LICENSE-APACHE` di Kosmos (licenza del progetto: MIT OR Apache-2.0; le
  righe derivate restano soggette agli obblighi di Apache-2.0, e `THIRD-PARTY.md` lo dice).
- **Clean-room** qui non è obbligatoria (fonte `copiabile`); vuol dire solo che non si copia nessuna riga e non serve
  attribuzione. `somiglianza.py` non è richiesto.
- Nessun componente nuovo: sono modifiche a `CommandPalette`, quindi niente `agy-ui costruisci`; catture con
  `scripts/scatta.sh` nei due temi per le voci che cambiano l'aspetto (03 se mostra il tasto, 02, 06, 07).
- Specifica dei test: i 36 test GPUI di state.rs (da riga 1417) come elenco di casi, riscritti sul modello di Kosmos:
  tutte disabilitate (2281), frecce con salto e giro (2352), prima abilitata dopo lo scroll (2650), salto delle
  disabilitate (2612), spunta (2458).

## Voci pronte

```json
[
  {
    "id": "RCP-gpui-kit-command-01",
    "descrizione": "CommandPalette (crates/kosmos/src/overlays/palette.rs): la selezione non si ferma mai su un comando disabilitato. `selected: Option<usize>`; dopo ogni cambio di query e all'apertura va al primo comando abilitato di `shown`, `None` se tutti disabilitati; `step` salta i disabilitati con giro (da `None`: giù va al primo abilitato, su all'ultimo). Strada: copia con attribuzione di `select_by` (state.rs:644-669) e `reset_selection` (state.rs:505-513) di gpui-kit rev 370ff117f755, Apache-2.0, Copyright 2024 - 2026 Longbridge: commento in testa a palette.rs con fonte, rev, licenza e «modificato per Kosmos», e creazione di THIRD-PARTY.md nella radice con la riga relativa. Logica di selezione in una funzione pura testabile (anche in `fuzzy.rs` o in un file suo se palette.rs supera 500 righe). Solo token, `interact` invariato. Domanda: Athena apps/athena-desktop/src/app/palette.rs:41.",
    "prova": "test unitari sulla funzione pura: tutti disabilitati → None; primo disabilitato → seconda voce; giro su/giù con salto; query che cambia → prima abilitata; test GPUI in tests/palette_ctrl_k.rs o accanto: Invio con selezione None non esegue; THIRD-PARTY.md presente con la riga; scripts/agent/verify.sh verde",
    "esecutore": "sonnet",
    "dopo": [],
    "passes": false
  },
  {
    "id": "RCP-gpui-kit-command-02",
    "descrizione": "Palette con provider rileggibile e stato di attesa. `overlays::refresh_palette(cx)` rilancia il provider di `on_palette_query` sulla query corrente della palette aperta (nessun effetto se chiusa); `overlays::set_palette_loading(cx, bool)` mostra lo `Spinner` di Kosmos nel campo e, finché vale, al posto di «nessun risultato» il testo nuovo `PaletteLabels::loading` (it «Ricerca in corso…», en «Searching…»). La selezione resta sulla stessa voce se c'è ancora, altrimenti la regola di RCP-gpui-kit-command-01. Strada: clean-room (idea di `set_loading` di gpui-kit, nessuna riga copiata), nessuna attribuzione. Solo token: distanze da `Space`, colori da `Palette`, testo da `Labels`. Domanda: Athena apps/athena-desktop/src/app/palette.rs:44-58 (oggi la risposta del servizio compare solo alla battuta successiva); dopo la voce, Athena può chiamare `refresh_palette` all'arrivo della risposta (voce di Athena, non di questa).",
    "prova": "test GPUI: provider che cambia risposta, `refresh_palette` → righe nuove senza battute; con loading il messaggio vuoto non c'è e c'è lo spinner; `labels_guard` verde con le due lingue; catture con scripts/scatta.sh nei due temi e a 760 px della palette in attesa; docs/catalogo rigenerato (python3 scripts/catalogo.py) e CHANGELOG; scripts/agent/verify.sh verde",
    "esecutore": "sonnet",
    "dopo": ["RCP-gpui-kit-command-01"],
    "passes": false
  },
  {
    "id": "RCP-gpui-kit-command-03",
    "descrizione": "`Command::action(impl Action)` opzionale: alla conferma, se c'è un'azione la palette la spedisce con `window.dispatch_action` e chiama comunque `on_run` con l'id; `Command` resta `Clone` con `boxed_clone` dell'azione. Se `shortcut` manca e c'è l'azione, il `Kbd` mostra il primo binding reale dell'azione. Strada: copia con attribuzione dell'impl `Clone` di `CommandItem` (item.rs:21-33) e del ramo di `confirm` che spedisce l'azione (state.rs:715-720), gpui-kit rev 370ff117f755, Apache-2.0, Copyright 2024 - 2026 Longbridge: commento di attribuzione con «modificato» e riga in THIRD-PARTY.md. Solo token. Domanda: Riftgate desktop-native/src/app/palette.rs:14-19 ha una palette propria con `Box<dyn Action>`; la migrazione di quella palette è una voce di Riftgate, non di questa.",
    "prova": "test GPUI: conferma di un comando con azione → l'azione arriva a un listener registrato e `on_run` riceve l'id; clone che sopravvive all'originale; comando senza shortcut con binding → Kbd col tasto; catture della palette nei due temi; docs/catalogo rigenerato e CHANGELOG; scripts/agent/verify.sh verde",
    "esecutore": "sonnet",
    "dopo": ["RCP-gpui-kit-command-01"],
    "passes": false
  },
  {
    "id": "RCP-gpui-kit-command-04",
    "descrizione": "Ruoli di accessibilità da lista di scelta in `components/interact`: `Role::ListBoxOption` (mappato al ruolo GPUI omonimo, che gpui-component 0.11 usa già) per le voci della palette al posto di `Role::ListItem`, e ruolo lista sul contenitore `palette-list` con nome da `Labels`. Valutare gli altri usi di liste di scelta (Select, Combobox) solo come elenco nel rapporto, senza cambiarli. Strada: clean-room (mappatura di ruoli, nessuna riga copiata). Solo `interact`, niente ruoli scritti a mano nel componente.",
    "prova": "test di `interact` sulla mappatura; python3 scripts/albero.py sulle pagine con la palette senza difetti nuovi; scripts/agent/verify.sh verde",
    "esecutore": "sonnet",
    "dopo": [],
    "passes": false
  },
  {
    "id": "RCP-gpui-kit-command-05",
    "descrizione": "SOLO DOPO IL SÌ DEL PROPRIETARIO (cambia un comportamento già usato da Athena e Riftgate): Esc a due tempi nella CommandPalette, con query non vuota la svuota (e rilegge il provider), con query vuota chiude (palette.rs:273-276 e 281, i due rami devono restare coerenti). Strada: clean-room, nessuna attribuzione.",
    "prova": "test GPUI: query «ab» + Esc → query vuota, palette aperta; secondo Esc → DismissEvent; scripts/agent/verify.sh verde",
    "esecutore": "sonnet",
    "dopo": ["RCP-gpui-kit-command-01"],
    "passes": false
  },
  {
    "id": "RCP-gpui-kit-command-06",
    "descrizione": "Mouse e selezione unificati nella CommandPalette: il passaggio del mouse su una voce abilitata la seleziona senza scorrere; lo scorrimento verso la voce selezionata avviene solo dopo un passo da tastiera o un cambio di query, non a ogni render (oggi palette.rs:243). Una sola evidenza visiva (quella della selezione, `hover` + barra `accent`). Strada: clean-room (regola descritta in schede/stato-palette.md), nessuna attribuzione. Solo token e `interact`.",
    "prova": "test GPUI: hover su una voce → selezionata, offset di scroll invariato; freccia → scroll alla voce; catture nei due temi con KOSMOS_FORCE_STATE=hover; scripts/agent/verify.sh verde",
    "esecutore": "sonnet",
    "dopo": ["RCP-gpui-kit-command-01"],
    "passes": false
  },
  {
    "id": "RCP-gpui-kit-command-07",
    "descrizione": "`Command::checked(bool)`: spunta `IconName::Check` a destra della voce, colore `Palette::accent`, taglia dalla scala icone, nascosta se la voce ha `shortcut`; etichetta di accessibilità con stato scelto via `interact`. Strada: clean-room, nessuna attribuzione. Da eseguire solo quando un'app la chiede (nessuna domanda vista il 2026-12-19).",
    "prova": "test: voce checked con e senza shortcut; catture nei due temi e mono; docs/catalogo rigenerato e CHANGELOG; scripts/agent/verify.sh verde",
    "esecutore": "sonnet",
    "dopo": [],
    "passes": false
  }
]
```
