# Audit di Kosmos sui 17 assi (2026-12-23)

Codice: `main` a `64106a42`, 124 commit dopo `v2.0.0-alpha.18`. Scala ed etichette di `CRITERI.md`. Percorsi relativi a
`crates/kosmos/src/` se non detto altrimenti. Lettura statica: nessuna build, nessun test lanciato (solo
`python3 scripts/catalogo.py --controlla`, esce 0). Mappa dei punti da toccare per F2: `mappa-f2.md`.

## Verdetto

**30 su 68.** Nessun 4: non c'è una misura testa a testa con un altro stack. Un solo 3 pieno. Kosmos è solido dove ha
guardie nei test (spaziatura, stati, focus) e nei componenti per le app che lo usano. È lontano da «pronto per un uso
serio» su cinque fronti: scene 3D, memoria, effetti, piattaforme, maturità. Quattro di questi non dipendono da limiti di
GPUI: mancano perché nessuna voce li ha affrontati.

## Voti

| # | Asse | Voto | Evidenza | Cosa manca per il voto sopra |
|---|---|---|---|---|
| 1 | Spaziatura e layout | **3** | [V] `tokens/space.rs:25-32` (due densità), `modules/lay.rs`, `boxes.rs`, `grid12.rs`, guardia `tests/it/style_guard.rs`; [M] 0 `px(` di spaziatura (`MISURE.md` §KPI, 19/12) | misura contro un altro stack; densità scelta dall'app solo sostituendo `theme.space` |
| 2 | Stati e transizioni | **2,5** | [V] `components/motion.rs:52-88` (interrompibili), velo di pressione in `interact/mod.rs:221`; molla in `motion_math.rs` | la molla non eredita la velocità; 8 `with_animation` non interrompibili (`shell.rs:265`, `floating.rs:150`…) |
| 3 | Focus e tastiera | **2,5** | [V] `interact/group.rs` (roving), anello solo da tastiera (`interact/mod.rs:174`), `tests/it/focus_keys.rs` | il popover si apre solo col mouse (`panels/popover.rs:115`); menu contestuale senza Maiusc+F10 (0 riscontri); scorciatoia della palette fissa su `ctrl-k` (`overlays/palette.rs:22`) |
| 4 | Accessibilità | **1,5** | [V] ruolo AccessKit solo da `interact/mod.rs:234` e `popover.rs:147`; titoli, tabelle e avvisi hanno solo `Probe` (31 punti), che il lettore non vede; [M] AT-SPI su **una** pagina, 65 nodi (`MISURE.md` §P-21) | nessun lettore vero provato; nessuna live region (0 riscontri), quindi un toast non si annuncia; testo statico non esposto da GPUI ([P] issue #224, stato al 10/12) |
| 5 | Uscite e layout animati | **2** | [V] `overlays/presence.rs:13` con guardia, `collapse.rs`, `reorder.rs` (FLIP) | pagina che entra ma non esce (`modules/shell.rs:265`); nessun elemento condiviso; riordino solo a righe uguali; `floating.rs` senza uscita |
| 6 | Effetti | **1** | [V] ombre (`tokens/palette.rs:127`) e 12 gradienti lineari; 0 radiali, conici, sfocature, maschere, grana, ombre interne | tutta F2 |
| 7 | Componenti dati | **2,5** | [V] tabella con `uniform_list` (`data/rows.rs:202`), 46 tipi di grafico (conteggio del 10/12), `NetGraph`, albero, `Board`, `DiffView`, `MathField` | ordinamento su una colonna sola (`data/sort.rs:32`), niente righe o colonne bloccate; niente editor di codice o testo ricco, `ColorPicker`, `TimeField`; chat non virtualizzata (`chat_panel.rs:109`) |
| 8 | Tema | **2,5** | [V] chiaro, scuro, alto contrasto derivato con testo ≥ 7 (`presets/high_contrast.rs`), segue il sistema (`system.rs:23`) | contrasto, scala e movimento solo dal portale Linux via `gdbus` (`system.rs:51`), mai provato dal vivo; `fg3` di athena a 3,0 e non 4,5 (`presets/tests.rs:41`); palette scritta a mano, non derivata da un seme |
| 9 | Agenti e documentazione | **2,5** | [V] `llms.txt`, indice generato, `non-esiste.md`, `api.sh`, 7 scheletri; [M] 0 API inventate e 0 stile a mano su **una** schermata completa (`handoff/f3-agenti/PROVA.md:97`) | ≤ 10 chiamate **non raggiunto** (47 e 35); nessun MCP; skill `usa-kosmos` solo locale; ispettore senza gerarchia né socket |
| 10 | Prestazioni di fotogramma | **2** | [M] release, lavapipe, 24/11: media ~1,95 ms su Movimento (p95 2,17 ms sulla base dello stesso giorno); 12/11: nessun fotogramma oltre 8 ms (`MISURE.md` §K-05) | mai su GPU vera; tre pagine su 54; il timer esclude GPU e soluzione del layout (`frame_timer.rs:2`); consumo a riposo dedotto, non misurato |
| 11 | Memoria e peso | **0,5** | [M] un dato di passaggio: RSS 171-241 MB in debug (`MISURE.md:361`) | nessuna misura di RSS, binario release, avvio; nessuno script, nessuna voce di piano |
| 12 | Testo e tipografia | **1,5** | [V] a capo bilanciato (`balance.rs`), cifre tabulari, selezione via gpui-base (`text.rs:9`) | `tracking` dichiarato e mai applicato (`type_scale.rs:13`); bidi, emoji, font variabili e subpixel mai provati |
| 13 | IME e immissione | **1,5** | [V] campi di gpui-component; `MathField` ha un suo gestore, ma mette i candidati sotto l'intero campo (`math_edit/field_input.rs:44`) e non risponde a `character_index_for_point` (`:49`) | nessuna prova con un IME vero o tasti morti; niente penna né tocco |
| 14 | Scene 3D | **0** | [N] nessun codice; richiesta aperta `richieste/2026-12-22-talos-scene-3d.md` | tutto; Talos intanto usa Bevy |
| 15 | Piattaforme | **1** | [V] `Cargo.toml:13` accende solo `x11`; `README.md`: Wayland non attivo, macOS e Windows non provati | Wayland nativo; Windows (4 voci in `handoff/windows`, nel ramo `windows-handoff`, nessuna fatta); macOS |
| 16 | Prove e strumenti | **2,5** | [V] 1.039 funzioni di test a conteggio testuale, 324 immagini di baseline, `inspect.rs`, token a caldo | **nessuna CI**: in `.github/workflows` c'è solo `public-sync.yml`; codice a caldo scartato (13-19 s, `MISURE.md` §S-08); grafo di rete non deterministico fra catture |
| 17 | Maturità | **1** | [V] licenza MIT o Apache-2.0, `CHANGELOG.md`, `MIGRAZIONE-2.md`, 3 app vere | alpha; `version` ferma ad **alpha.4** (`Cargo.toml:6`) con tag alpha.18; nessuna politica semver; un solo manutentore; app tutte dello stesso autore |

**Differenze dall'analisi del 10/12**, dovute a più severità e non a regressioni: accessibilità 2 → 1,5 (i ruoli statici
non arrivano al lettore), uscite 2,5 → 2, dati 3 → 2,5 (la scala ora chiede «senza lacune note»). Una correzione nel
senso opposto: l'anello di focus solo da tastiera **c'è**, il rapporto del 10/12 lo dava mancante.

## Lacune in ordine d'impatto

1. **Base indietro di quattro rilasci.** `gpui-kit =0.11.0`; sono uscite 0.12, 0.13, 1.0.0 (14/12) e 1.1.0
   (21/12) [V, crates.io]. Dalla 1.0 il motore è `gpui 0.3.0` ufficiale. La ricognizione del 19/12 consiglia di non
   saltare ora, contando solo i componenti. Con F2, Windows e il 3D davanti, tutti legati al renderer, il conto cambia:
   costruirli sulla 0.11 vuol dire rifare prove e misure. Costo stimato lì: 2-3 sessioni. Decide il proprietario.
2. **Nessuna misura che permetta di dire «meglio».** Memoria, avvio, peso e GPU non sono mai stati misurati, e nessun
   confronto usa lo stesso contenuto su due stack. Senza un banco comune ogni 4 è impossibile. È anche il lavoro che
   costa meno: la stessa schermata in Kosmos, Tauri e uno stack nativo, con RSS, avvio, p95 e consumo a riposo.
3. **Effetti: F2 mai iniziata.** È il divario visibile più grande con il web. Le voci sono da correggere prima di
   partire (`mappa-f2.md` §7).
4. **Scene 3D assenti**, con un'app che le aspetta. La prova di L1 (rendering fuori schermo e `paint_image`) dice se la
   strada regge; condivide il percorso delle immagini con R-04.
5. **Windows e Wayland.** Il requisito Windows è del 23/12 e nessuno ha ancora compilato. Il codice ha poco di Unix:
   `gdbus` in `system.rs:51`, che senza portale restituisce valori neutri, e le scorciatoie `ctrl` fisse. Wayland è una
   riga di feature più una prova, e oggi le app passano da XWayland.
6. **Accessibilità non dimostrabile.** Portare i 31 ruoli di `Probe` ad AccessKit, aggiungere la live region (la
   ricognizione la stima in 120 righe, voce 05), estendere `atspi.py` a tutte le pagine, provare Orca e NVDA.
7. **Nessuna CI e versione che mente.** Un clone non sa se `main` è verde; ogni `Cargo.lock` dice `alpha.4` qualunque sia
   il tag. La versione si corregge in un quarto d'ora con un test di guardia.
8. **60 commit di codice non rilasciati**, quasi tutti correzioni di panico o di perdita di dati (§ sotto). Le app girano
   senza.
9. **Testo**: tracking (R-07), più una pagina di prova con arabo, emoji composte, cinese e font variabile. Oggi non
   sappiamo cosa succede.
10. **Componenti mancanti**: editor di codice (gpui-component ne ha uno, dietro le feature `tree-sitter`), `ColorPicker`,
    `TimeField`, tabella con più ordinamenti e colonne bloccate, chat virtualizzata.

## Funzioni mancanti per un uso serio

Conteggi: `rg -w <Nome> src`.

| Area | Stato | Nota |
|---|---|---|
| `ColorPicker`, `TimeField`, `OtpInput`, `Carousel`, `CopyButton` | 0 riscontri | `CopyButton` è già una proposta (`ricognizioni/zed-ui`, 03) |
| Editor di codice, testo ricco | assente | `Markdown` è solo lettura; `MathField` copre solo le formule |
| Finestre multiple, notifiche di sistema, vassoio | niente in `system.rs`; `panels/detached.rs` dà il guscio di una finestra staccata | il resto lo fa l'app |
| Stampa | assente | nessun percorso, nemmeno verso PDF |
| Esportazione | solo `plot/svg.rs:20` (`to_svg`, serie di `Plot`) | niente PNG, CSV, né gli altri grafici |
| Lingue | italiano e inglese in `labels.rs` | plurali e altre lingue a carico dell'app |
| Formati | `data/format.rs:4`, `:10`: separatore decimale | niente migliaia, valute, date o ore per lingua |
| Destra-sinistra | 0 riscontri per `rtl` e `bidi` | il layout usa `left` e `right` fisici |
| Memoria | mai misurata | regola aperta: F2 aggiunge fino a 32 MiB per finestra |
| IME | mai provato con uno vero | vedi asse 13 |
| Windows | nessuna compilazione | piano in `handoff/windows`, solo nel ramo |
| macOS | nessuna compilazione, nessuna voce | zoom di `Plot` solo con Ctrl (`plot/render.rs:104`), palette su `ctrl-k`; `workbench/bar.rs:94` invece distingue |
| Documentazione pubblica | README inglese e `llms.txt`; catalogo e ricette **in italiano** | barriera per chi arriva dal mirror `kosmos-ui` (0 stelle il 23/12) |
| Sito, galleria navigabile | assenti (`homepage` vuota, niente Pages) | le 324 catture ci sono già |
| Guida per contribuire, sicurezza | mancano `CONTRIBUTING` e `SECURITY` | |
| crates.io | `publish = false`; il nome **`kosmos` è occupato** (client per Cosmos, 0.1.1, 2020) | `kosmos-ui` e `kosmos-core` risultano liberi; anche F2 usa quel nome |
| Politica semver | assente | serve: cosa è pubblico, quanto dura una deprecazione, quale `gpui-kit` per quale versione |

## Stato delle app

`rg` sui `Cargo.toml` e `Cargo.lock` di `~/repos`, esclusi target e worktree.

| Repo | Kosmos | Commit di ritardo | Nota |
|---|---|---|---|
| Athena (`~/repos/athena`, collegamento a `[new project]`) | tag `v2.0.0-alpha.18` (`Cargo.toml:156`) | 124 | allineata all'ultimo tag |
| Riftgate `desktop-native` | tag `v2.0.0-alpha.18` (`Cargo.toml:43`) | 124 | `ds/net` sceso a 14 file e 1.917 righe (2.519 il 17/12) |
| Iris (`~/repos/iris/desktop`) | rev `d646c3c` del 26/11 (`Cargo.toml:14`) | **331** | nessun tag |
| iris-ui (`~/repos/iris-ui/desktop`) | rev `d646c3c` | 331 | copia di Iris, ultimo commit 13/12 |
| iris-keryx (`~/repos/iris-keryx/desktop`) | rev `d646c3c` | 331 | altra copia, ramo `lavoro`; non era nell'audit del 17/12 |
| Talos | nessuna | — | Bevy 0.20 facoltativo in `crates/talos-vista`; aspetta il 3D |
| Atlas, Morphe | nessuna | — | nessuna dipendenza da stack grafici trovata nei `Cargo.toml` |
| altri repo | nessuna | — | nessun altro riscontro |

- `Cargo.lock` di Athena e Riftgate fissano entrambi `5fdc3f19`: nessuna divergenza di tipi. Iris è il caso aperto,
  peggiorato da 166 a 331 commit in sei giorni.
- Worktree interne: Athena 11 con cinque tag diversi (quattro ancora a `v1.4.0`), Riftgate 10, Iris 15.
- Catene a mano: Athena 1.003, ferma dal 13/12; Riftgate da 2.845 a 111 in sei giorni (`MISURE.md:581-582`). Un calo
  così netto va ricontrollato: può venire dalla conversione o dal modo di contare.
- F3 è a 46 voci su 49: restano AD-13, A-16, A-17, in attesa di Athena.
- Tipi pubblici mai usati dalle app: 153 su 437, il 35% (19/12).

### Commit non rilasciati dopo alpha.18

124 commit, di cui **60 toccano `crates/`** (merge esclusi). Per cartella, un commit può contare in più di una:

| Famiglia | Commit | Contenuto |
|---|---|---|
| `components` | 26 | bacheca (tastiera, fuoco, trascinamento), albero, `CellGrid`, combobox, riordino, slider, `Rail::footer` |
| `modules` | 11 | `MasterDetail`, calendario, tour, `Frame::fill_h` |
| `plot` | 8 | tema e lingua nelle cache, tacche, tratteggi, ridisegno solo se serve |
| `overlays` | 4 | palette: Invio doppio, fuoco, rotella |
| `math_edit` | 4 | composizione IME, selezione, panico |
| `instruments`, `guard` | 2 + 2 | panico su NaN, eccezioni orfane |
| `panels` | 1 | `HoverCard` dopo Esc |
| `data`, `tokens` | 0 | — |

Più struttura dei test (binario unico, doctest spenti). Tra le correzioni ci sono panici (`input_insert`, titoli con a
capo, `math_field`) e modifiche salvate sulla riga sbagliata (`CellGrid`, `9e31d1cc`): bastano per un alpha.19.

## Cosa non ho verificato

- Nessun test, build, cattura o app aperta. «C'è» vuol dire letto nel codice. I test sono contati a testo, non eseguiti.
- I voti sono di un modello che legge lo stesso repo che valuta: ±0,5 non è una differenza.
- Issue di GPUI e stato di Rune: ripresi dal 10/12, non riletti. Di gpui-kit 1.1 ho visto versioni e dipendenze, non le note.
- Nelle feature di gpui-kit 0.11 ho letto solo `x11`; che Wayland si accenda dalla piattaforma sottostante
  (`gpui-pre-platform` ha la feature `wayland`) è letto, non provato.
- Numeri di prestazioni e KPI: quelli di `MISURE.md`, non rimisurati.
- Comportamento dei campi di gpui-component con IME, bidi, emoji: non letto nel sorgente.
- Nomi liberi su crates.io: risposta 404 il 23/12, non una prenotazione.
