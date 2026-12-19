# Piano di Kosmos (v2)

Rifacimento deciso dal proprietario il 2026-11-23 dopo l'analisi critica della libreria. Il piano precedente (voci K0-K9,
tutte chiuse o assorbite qui) sta nella storia di git (`git log -- docs/PIANO.md`).

## Direttive del proprietario

- **2026-11-09** — UI belle e complesse facili da costruire anche per Sonnet o DeepSeek: tre livelli (token → componenti →
  moduli di schermata), default già belli, API senza manopole di stile, documentazione per agenti. Ogni componente o
  pattern generico vive qui; nelle app resta solo ciò che dipende dai loro dati.
- **2026-11-23** — Lo scopo è il riuso: a ogni schermata nuova devono servire **meno** componenti dedicati. L'obiettivo di
  resa è **superare** ciò che si fa con HTML/CSS e React, comprese le feature «passive» che sul web si danno per scontate
  (distanze, focus, transizioni, glow, sfocature).
- **2026-11-23** — **Il vincolo è Rust, non GPUI.** GPUI non deve essere una limitazione: vanno bene più approcci, anche
  ricostruire parti del renderer come fa Rune (anomalyco/rune). «GPUI non lo fa» non chiude più una voce.
- **2026-11-23** — **Qualità e risultato finale prima del costo di sviluppo**: l'investimento di ora si ripaga con uno
  strumento migliore e più facile da estendere.
- **2026-11-24** — «L'autopilota di miglioramento Kosmos è autorizzato a modificare e aggiornare sia Athena che
  Riftgate»: il piano si porta a termine per intero anche aggiornando le due app, che sono il banco di collaudo della
  qualità e dell'efficienza agentica di Kosmos. Sostituisce «durante F0-F3 i repo delle app non si toccano». Come ci
  si lavora: §Adozione continua e `scripts/agent/autopilota-nota.md` §APP. Rimisura che lo motiva:
  `docs/analisi-2026-11-24/`.
- **2026-12-17** — Kosmos è la fonte di verità e si aggiorna per primo; le app (Riftgate, Athena, Iris, Atlas) lo
  seguono. Nuova funzione: la **ricognizione** (modalità agentica: un agente analizza un progetto GPUI open source e
  propone componenti e metodologie da portare in Kosmos, con le licenze rispettate; `docs/ricognizioni/METODO.md`). Riftgate
  si migra **per intero** con arrotondamenti ammessi (`riftgate:handoff/kosmos-2`, MIG-11..13); ordine in
  `handoff/f3-agenti/README.md` «Ripianificazione del 2026-12-17».

## Da dove si parte (misure del 2026-11-23, in `docs/analisi-2026-11-23/`)

| Cosa | Misura | File |
|---|---|---|
| Costo marginale di una schermata | da 14,1k a 6,8k token per riga (prima di Kosmos → vault) | `token.md` §4 |
| Costo totale della UI | +48% per riga netta di app; il 44% della spesa dopo il 9/11 è sviluppo di Kosmos | `token.md` §1, §5 |
| Dove va la spesa | 59% rilettura del contesto; 965 catture e revisioni; 60 tag e 43 bump in 14 giorni | `token.md` §5, §6 |
| API inventate dagli agenti | 64 blocchi d'errore su 106 sono E0599/E0425; 5.599 `rg` esplorativi | `token.md` §2, §3 |
| Bisogno di componenti nuovi | righe di Kosmos ogni 100 di Athena: 271 → 158 → 71 → 120 (non cala) | `riuso.md` §5 |
| Impaginazione a mano nelle app | 1.313 catene `div()/flex` contro ~35 usi delle primitive; 633 spaziature libere | `riuso.md` §1, §2 |
| Moduli mai usati dalle app | `MasterDetail`, `CardGrid`, `SettingsForm`, `DataView`; 33 tipi di grafico su 46 | `riuso.md` §4 |
| Feature passive | scala di spaziatura assente (~460 `px(` letterali); zero `tab_index`, zero `aria_label`; uscite animate assenti; 34 hover istantanei; scrollbar assenti | `passive.md` |
| Strato sotto | Kosmos usa `gpui-component` in 39 punti e riscrive il resto come `div`, perdendo focus e ruoli; `gpui-kit` è alla 0.11, qui `=0.7.0` | `passive.md`, `stack.md` §2 |
| Limiti del renderer attuale | niente sfocatura di sfondo per elemento, gradienti radiali/conici, tracking, a capo bilanciato, sticky | `passive.md` §D, §E; `stack.md` §5 |

## Traguardi (si misurano con `scripts/kpi.py` e `scripts/uso.py`; riga in `docs/MISURE.md` a ogni rilascio di gruppo)

1. **Passive**: ogni elemento cliccabile ha focus da tastiera, anello, ruolo ed etichetta di accessibilità, transizione di
   hover e pressione; zero `px(` di spaziatura fuori dai token; uscite animate su ogni overlay. Imposto da test di guardia.
2. **Resa**: per ogni limite della tabella sopra esiste una strada in Rust che funziona (voce di fase F2), e una pagina
   «Resa» della vetrina che il web non batte: tavola di fedeltà contro un mockup HTML che usa sfocatura e gradienti.
3. **Agenti** (misurato **sulle app**): la prova d'uso A-09 su schermate vere di Athena e Riftgate, con i transcript
   misurati da `scripts/uso.py` (metodo di `docs/analisi-2026-11-24/riuso-token.md` §2): ≤ 10 chiamate per schermata,
   zero E0599/E0425 su nomi di Kosmos, zero righe di stile a mano, zero `rg`/`sed` sui sorgenti di Kosmos (base
   23/11: 283 e 100 in mezza giornata, `api.sh` 0 usi); l'indice del catalogo sta in ≤ 6.000 token ed è generato.
4. **Riuso** (misurato **sulle app**): catene `div()/flex` sotto 1 ogni 100 righe di vista in Athena (oggi 5,5) e in
   Riftgate (5.043 catene, da misurare per 100 righe); righe aggiunte in Kosmos ogni 100 di app sotto 50 e stabili;
   ogni tipo pubblico nuovo ha un uso in una schermata vera o il motivo scritto (oggi 45% mai usati).
5. **Ciclo**: build calda di una pagina < 3 s; un rilascio per gruppo di voci, mai per voce; nessuna cattura guardata «a occhio» dove basta un
   confronto automatico.

## Strategia per il renderer (direttiva «Rust, non GPUI»)

Tre strade, non esclusive. Le prova la fase F0 e le sceglie, limite per limite, l'ADR `docs/RENDERER.md` (voce S-13).
**Esito (2026-11-23)**: A per ciò che è statico, B solo via upstream e in prova su GPUI Fast (nessun fork di `gpui-pre`),
C resta riferimento. Le voci sono in §F2.

| Strada | Cos'è | Quando si sceglie |
|---|---|---|
| **A. `kosmos::fx`** | effetti calcolati in Rust (raster in cache) e dipinti come immagine dal renderer attuale: gradienti radiali e conici, rumore, maschere, sfocatura di uno sfondo noto | l'effetto è statico o cambia di rado e il costo misurato per fotogramma è ≤ 1 ms |
| **B. Patch del renderer** | fork di `gpui-pre` via `[patch.crates-io]` con primitive nuove negli shader: sfocatura di sfondo per elemento, opacità di gruppo, tracking, gradienti nativi | l'effetto è dinamico (segue ciò che sta sotto) e la manutenzione contro gli snapshot settimanali è sostenibile (misurata in S-11) |
| **C. Renderer alternativo** | Rune o un renderer proprio per tutta la libreria o per alcune superfici | copre campi di testo con IME, accessibilità, X11 e Wayland, liste virtualizzate, con ms per fotogramma ≥ parità; altrimenti resta un riferimento da cui copiare |

Vale in ogni caso, qualunque strada vinca:
- **`kosmos-core` senza renderer**: token (tipi propri di colore e misura), `Labels`, e tutta la logica pura già testata
  (piani di layout, geometria dei grafici, calendario, `NetGraph`, `Flattener`, modello di `math_edit`) in un crate che
  non dipende da GPUI. Rende possibile cambiare renderer e accorcia i test.
- **Le app non importano il renderer**: `kosmos::prelude` riesporta ciò che serve; l'impaginazione passa dalle primitive
  di Kosmos. Meno accoppiamento, meno token, renderer sostituibile.
- Se l'ADR conclude per la strada C su **tutta** la libreria, l'autopilota si ferma con «STATO: decisione» e porta al
  proprietario le misure: cambia la rotta di anni. Gli esiti A, B o misti proseguono senza chiedere.

## Fasi

Una fase = un handoff in `handoff/<id>/` (README, `voci.json`, `PROSSIMO.md`), chiuso = cancellato, rilasci di gruppo
(§Adozione continua). L'handoff di una fase lo scrive la sessione di transizione da questa pagina e dalle evidenze, con
mappa `file:riga`. **L'ordine d'esecuzione è l'ordine delle righe** (la transizione prende la prima non fatta): dal
2026-11-24 F3 viene prima di F2, perché i traguardi 3 e 4 si muovono solo con le app sulla v2 e con catalogo,
primitive e guardia; la resa non sblocca misure sulle app e, fatta dopo, si collauda su schermate vere.

| Fase | Handoff | Contenuto | Criterio di fine | Stato |
|---|---|---|---|---|
| F0 | `f0-strumenti` (chiuso, cancellato) | strumenti del ciclo, `gpui-kit` aggiornato, tre spike sul renderer, ADR | `scripts/agent/verify.sh` verde, baseline di regressione nel repo, `docs/RENDERER.md` deciso | **fatta** 2026-11-23, tag `v2.0.0-alpha.1`: `verify.sh --full` esce 0 (75 s a caldo), `regressione.sh` esce 0 su 228 catture (nessuna differenza oltre 0,005%), `RENDERER.md` «Stato: deciso», 14 voci su 14 |
| F1 | `f1-fondamenta` (chiuso, cancellato; resti in `docs/f1/`) | feature passive; **adozione v2 nelle app**; catalogo generato, alias, hook; guardie di comportamento | traguardo 1, guardie verdi, nessuna ALTA aperta; Athena e Riftgate sul tag alpha di chiusura con la loro verifica verde; riga «Uso» di base | **fatta** 2026-11-25, tag `v2.0.0-alpha.4` (56cbf23), 47 voci su 47. Rimisura alla transizione: `verify.sh --full` esce 0, `regressione.sh` esce 0 su 264 catture, `albero.py` 88 dump e 6.859 nodi con 0 difetti, `kpi.py` px di spaziatura 0, senza focus / senza ruolo 0 / 0, hover istantanei 0, indice del catalogo 5.850 token; nessuna ALTA aperta (una lasciata al proprietario, §Residui); Athena (b5f688e1) e Riftgate (818395bfd) dichiarano il tag, verifica delle app verde alla chiusura (P-18: Athena 6.321 test e il solo rosso già presente `plan_edit`, Riftgate desktop-native 311+6+3), non rieseguita alla transizione; righe KPI e Uso «chiusura F1» in `MISURE.md` |
| RQ | `f4-richieste` (chiuso, cancellato; resti in `docs/f4-richieste/`) | fuori dall'ordine delle fasi, su decisione del proprietario (2026-12-05): tutte le richieste aperte delle app a Kosmos (Riftgate, Atlas, Athena), RQ-01..RQ-17; non è la F4 di chiusura | nessuna richiesta `stato: aperta`, Athena e Riftgate sul tag di chiusura con la loro verifica verde, `scripts/agent/verify.sh` verde | **fatta** 2026-12-13, tag `v2.0.0-alpha.15` (eb3a500), 17 voci su 17. Rimisura alla transizione: 12 richieste, tutte `stato: risposta`; `scripts/agent/verify.sh` esce 0 (clippy e test); `Cargo.lock` di Athena (8436a843) e di Riftgate (94fb84ce0) fissano eb3a500; Riftgate `desktop-native` su master 51ab0b20f: `cargo build` esce 0, lib 419 test verdi, solo rosso `kosmos_guard` (4 violazioni di cricchetto nel codice dell'app, già rosso prima del bump); Athena non rieseguita alla transizione (RQ-16, 2026-12-11: 6.935 test verdi e gli stessi 7 rossi di prima del bump, clippy verde). `verify.sh --full` esce 1 per 4 difetti di `albero.py` nati prima (voce C-05 di F3). Righe KPI e Uso «chiusura f4-richieste» in `MISURE.md` |
| RC | `ricognizione` (chiuso, cancellato; metodo in `docs/ricognizioni/METODO.md` e `FORMATO.md`) | fuori dall'ordine delle fasi, su decisione del proprietario (2026-12-17): modalità agentica di ricognizione dei progetti GPUI altrui (CLI, skill, agente `ricognitore`, barriera delle licenze, vigilanza mensile), RC-00..RC-07; propone, non implementa | primo caso misurato (`MISURA.md`), `PROPOSTE.md` del caso grande, caso GPL oltre la barriera, vigilanza in cron | **fatta** 2026-12-19, nessun tag (niente in `crates/`, app non toccate), 8 voci su 8. Rimisura alla transizione: `python3 -m unittest discover -s scripts/ricognizione/test` 33 test verdi; `docs/ricognizioni/gpui-kit-command/MISURA.md`, `gpui-kit-component/PROPOSTE.md` e `zed-ui/PROPOSTE.md` presenti; `barriera.py docs/ricognizioni/zed-ui` esce 0; crontab `0 5 1 * *` con `vigila.sh`; `scripts/agent/verify.sh` alla chiusura (commit della transizione) |
| F3 | `f3-agenti` | censimento delle catene, primitive di layout, prelude, guardia per le app, codemod, scheletri, migrazione delle schermate a zero pixel, prova d'uso | traguardi 3, 4, 5 misurati sulle app | in corso: 20 voci su 38 (handoff del 2026-11-25, residuo ripianificato il 2026-12-13 con le voci AD-11c, A-18, A-19, C-03, C-04, C-05) |
| F2 | `f2-resa` | lettura di Rune, soglia dei fotogrammi, `kosmos-core`, `kosmos::fx`, tracking, GPUI Fast, pagina «Resa» | traguardo 2; le app sul tag col preset aggiornato, fotogrammi sotto soglia | da fare |
| F4 | `f4-chiusura` | `v2.0.0`, guida di migrazione finale, app su `v2.0.0`, misura finale | Athena e Riftgate su `tag = "v2.0.0"` con verifica verde; traguardi 1-5 in `MISURE.md` con `kpi.py`, `uso.py` e A-09 | da fare |

### Adozione continua (dal 2026-11-24, vale in ogni fase)

- **Rilasci di gruppo**: un `v2.0.0-alpha.N` per gruppo di voci (i gruppi li fissa il README dell'handoff; in F1 sono
  tre), mai per voce. La voce di rilascio (`REL-N`, o l'ultima della fase) fa tag, bump di Athena e di Riftgate, la
  verifica di ciascuna app verde, riga KPI e riga «Uso».
- **Chiusura di una voce di componente**: una voce che crea o cambia un componente pubblico ha `passes: true` solo se
  il componente è usato in una schermata vera di un'app (`nota` con `uso: <app>:<file>`), oppure la `nota` dice
  perché no (`uso: nessuno, perché …`). L'uso può arrivare col bump del gruppo: la voce resta aperta fino a lì.
- **Lavoro lungo di schermata** (migrazioni a ondate): si consegna come handoff `handoff/kosmos-2/` nel repo
  dell'app, eseguito dal suo autopilota; Kosmos ne legge l'esito e corregge la libreria dove gli agenti sbagliano.
- **Instradamento**: `cargo`, catture, regressione e bump sono di haiku o sonnet (subagenti), mai turni
  dell'orchestratore opus (16% del costo il 24/11); `agy-ui revisione` una volta per gruppo sulle pagine toccate, non
  per voce, salvo componenti nuovi.
- Regole per scrivere nei repo delle app: `scripts/agent/autopilota-nota.md` §APP.
- **Consumatori** (2026-11-24): Athena, Riftgate desktop-native e **Iris** (`iris-desktop`, gestore di pacchetti, fase F33
  di Iris; poi forse la dashboard web). Iris non è nel perimetro §APP: contribuisce a Kosmos con la procedura della skill
  `usa-kosmos` (worktree di Kosmos, `push origin HEAD:main` fast-forward, app su `rev = <commit>` fino al rilascio).
  Chi integra in Kosmos (autopilota o sessione) prima di pushare fa `git fetch` e `git merge --no-edit origin/main`, poi
  verifica e push: i contributi esterni arrivano su origin/main mentre main locale si muove, e senza il merge il push
  non è fast-forward. Le baseline si rigenerano solo dopo quel merge (conflitto binario sui PNG altrimenti).

### F0 — Strumenti e decisione sul renderer

Fatta il 2026-11-23 (voci S-01…S-14, rilascio `v2.0.0-alpha.1`; l'handoff è nella storia di git, `git log -- handoff/f0-strumenti`).
Cosa ha lasciato e dove sta:

| Cosa | Dove |
|---|---|
| `gpui-kit =0.11.0` (rotture, correzioni, differenze visive spiegate pagina per pagina) | `docs/f0/S-02.md`, tavole in `docs/f0/tavole/diff/`; tempi in `docs/MISURE.md` §S-02 |
| `scripts/api.sh`, `regressione.sh` con `docs/baseline/` (228 PNG), `kpi.py`, `pagina.sh`, `collega.sh`, `kosmos::inspect` e `scatta.sh --albero` | `CLAUDE.md` §Comandi; misure in `docs/MISURE.md` §S-04, §S-07, §KPI; ispettore in `docs/CATALOGO.md` (S-05) |
| Ricaricamento a caldo del codice: non adottato (13-19 s a patch contro la soglia di 2 s) | `docs/MISURE.md` §S-08 |
| Tre spike sul renderer, con catture e misure grezze | `docs/f0/SPIKE-A.md`, `SPIKE-B.md`, `SPIKE-C.md` e cartelle `spike-a/`, `spike-b/`, `spike-c/`; esempio `fx_spike`; `spikes/rune/` |
| Decisione sul renderer e voci di F2 | `docs/RENDERER.md`, §F2 qui sotto |

### F1 — Fondamenta passive

Esecutore di norma `sonnet` con mappa; `opus` dove è indicato. Ogni voce porta la sua guardia e la pagina di vetrina.

**Piano di fase (2026-11-23): `handoff/f1-fondamenta/`, cancellato alla chiusura; contratti e piano della scala in `docs/f1/`.** Strategia «garantito per costruzione»: quattro fondamenta,
ognuna in un modulo solo e con una guardia che vieta la forma grezza altrove: spaziatura (`Space`, griglia di 4 px con i
nomi delle utility di GPUI), colori di stato derivati e opachi, interazione sopra i primitivi senza stile di `gpui-base`
(focus, anello, ruolo, etichetta, hover e pressione animati), presenza degli overlay. Contratti in `CONTRATTI.md`, 26
voci con dipendenze e prove in `voci.json`. La tabella sotto resta il contenuto; il piano divide P-02 (token e guardia)
da P-02b (ondata), P-04 in a (nucleo, `Button`, pagina «Stati», stati forzati per le catture), b (gli altri controlli),
c (ogni altro clic della libreria), P-13 in sei lotti a…f, e aggiunge P-18. Misure che correggono la tabella: le
spaziature libere sono 455 (92 `px(N)` e 363 utility numeriche come `.gap_2()`, che il conteggio di prima non vedeva);
gli `opacity(0.` sono 100 in tutto il crate, di cui 20 in `component_colors.rs` (`MAPPA.md` §K1, §K2).
**2026-11-24**: 14 voci nuove (adozione v2 nelle app, catalogo generato anticipato da F3, alias, hook, guardie di
comportamento: `docs/analisi-2026-11-24/`) e tre rilasci di gruppo: alpha.2 (REL-2), alpha.3 (REL-3), alpha.4 (P-18).

| Voce | Contenuto | Esecutore |
|---|---|---|
| P-01 | Mappa `file:riga` di: `px(` letterali per famiglia, 34 hover istantanei, controlli senza focus, 61 `opacity(0.` di stato, punti dove `gpui-base` offre già il comportamento (`Presence`, `focus_trap`, `Scrollbar`, `selectable_text`, roving) | haiku |
| P-02 | **Scala di spaziatura** `Space` nei token (passi, densità compatta/comoda per preset), sostituzione dei letterali in componenti e moduli, `style_guard` che vieta `px(` di spaziatura fuori dai token con elenco chiuso delle misure di layout ammesse | opus |
| P-03 | **Scale di stato derivate**: `Palette::hover_of/press_of/soft_of/disabled_of` al posto degli `opacity(0.xx)` sparsi; test di contrasto sugli stati | sonnet |
| P-04 | **Comportamento da `gpui-base`**: i controlli di Kosmos (Button, IconButton, Switch, Checkbox, Segmented, Slider, Tabs, ListRow, Pill cliccabile, Card cliccabile) poggiano sui comportamenti dello strato sotto invece che su `div` nudi; stile solo dai token | opus |
| P-05 | **Focus**: ordine di tabulazione, anello a token su ogni controllo, roving con le frecce in schede, segmenti, liste, menu; trappola e ritorno del focus negli overlay; guardia «ogni cliccabile è raggiungibile» | opus |
| P-06 | **Accessibilità**: ruolo, etichetta e stato (AccessKit) su ogni componente; etichette in `Labels`; guardia; prova con un lettore di schermo o con il dump dell'albero di S-05 | opus |
| P-07 | **Transizioni**: hover e pressione animati ovunque, manopola dello `Switch`, ombra e livello, ritardi di tooltip e hover card dallo stesso token, interrompibilità | sonnet |
| P-08 | **Uscite animate** (`Presence`): toast (con pausa in hover), palette, popover, menu, dialog, sheet, hover card | sonnet |
| P-09 | **Scorrimento**: scrollbar a token in `Page`, `MasterDetail`, `Console`, tabelle; ombra di bordo quando c'è altro contenuto; intestazioni fisse (emulazione di sticky) | sonnet |
| P-10 | **Sistema**: seguire chiaro/scuro e movimento ridotto del sistema (portale su Linux), scala del testo dell'utente, variante ad alto contrasto dei preset con test | sonnet |
| P-11 | **Testo**: selezione e copia nei contenuti, `Link`, markdown (oggi Athena usa `TextView` scavalcando Kosmos in 7 file), a capo bilanciato per titoli calcolato in Kosmos, troncamento a più righe | opus |
| P-12 | **Layout animato**: espansione in altezza (`Collapsible`, `Accordion`, albero), riordino di liste, transizione fra pagine, elemento condiviso dove il renderer lo consente | opus |
| P-13 | **Componenti dati per scontati**: `Spinner`, `Button::loading`, shimmer, `DatePicker`, `Combobox`, `NumberInput`, `Radio`, `Pagination`, `Stepper`, immagine con segnaposto ed errore, rilascio di file, bacheca kanban (oggi in Athena `vault/board.rs`), cassetti di `ThreePane`, `Toast: Clone` | sonnet (un lotto per famiglia) |
| P-14 | `container_query` nativo al posto della sonda `canvas`; `Page` misura il contenitore | sonnet |
| P-15 | `Controls` da ~150 campi opzionali a pochi token da cui le varianti derivano; i due preset restano identici a schermo (regressione) | opus |
| P-16 | Incoerenze elencate in `passive.md` §Incoerenze interne (badge, toast, tooltip, legend chip, kbd); il tracking non applicato è la voce R-07 di F2 | sonnet |
| P-17 | Collaudo di fase: regressione, tavole, `agy-ui revisione` su ogni pagina, traguardo 1 misurato | collaudatore |
| P-18 | Rilascio di chiusura della fase: `v2.0.0-alpha.4` con bump di Athena e Riftgate, righe KPI e Uso, `CLAUDE.md` allineato | sonnet |
| REL-2 | Rilascio di gruppo `v2.0.0-alpha.2`: ciò che è su main e verde | sonnet |
| AD-01 | Mappa di adozione delle due app (errori per codice e file con `collega.sh`, in worktree dell'app) | haiku |
| AD-02 | Athena su `gpui-kit =0.11.0` e sul tag alpha, verifica e catture | sonnet |
| AD-03 | Riftgate `desktop-native` da `v0.20.0` alla v2, un solo merge verde | sonnet |
| A-12 | `scripts/uso.py` (metodo di `riuso-token.md` §2) e riga base «Uso» | sonnet |
| A-01 | (da F3) Catalogo generato: `docs/catalogo/INDICE.md` ≤ 6.000 token, file per famiglia, `llms.txt`, icone | opus |
| A-10 | Nomi inventati dagli agenti → alias o `#[deprecated(note = "usa X")]`; tabella «non esiste → usa» | sonnet |
| A-11 | Hook nelle app: `rg`/`sed` sui sorgenti di Kosmos → «usa `api.sh`»; CLAUDE.md, brief e skill allineati | sonnet |
| P-19 | Guardie estese: `on_mouse_down`/`on_key_down`, esenzioni verificate, `px(COSTANTE)`, tutti gli overlay, ombre | sonnet |
| P-20 | Pressione dal nucleo su ogni controllo, `Slider` nel nucleo, etichetta mai vuota, un anello e un ritardo | opus |
| P-21 | `albero.py`: ruolo ed etichetta obbligatori su ogni pagina; tentativo sull'albero AccessKit vero | sonnet |
| REL-3 | `v2.0.0-alpha.3` con bump delle app | sonnet |
| AD-04 | I tipi nuovi di F1 usati in schermate vere delle app, o il motivo | sonnet |
| AD-05 | Collaudo d'adozione di fase sulle app | haiku |

### F2 — Resa oltre il web

Decisione e misure in `docs/RENDERER.md`: strada A (`kosmos::fx`) per ciò che è statico, nessun fork di `gpui-pre`, GPUI
Fast in prova per ciò che segue il contenuto vivo. Le voci con componenti o pagine nuove passano da `agy-ui piano` e
`revisione`. Le misure sono in release su build-server e vanno in `docs/MISURE.md`; una misura che smentisce una soglia
la corregge nella stessa voce, con il numero. `fable` non esegue nessuna voce.

| Voce | Contenuto | Esecutore | Dopo | Criterio di fine |
|---|---|---|---|---|
| R-00 | **Lettura di Rune** prima degli effetti: come `anomalyco/rune` fa `Backdrop`, `UberQuad` e i gradienti Oklab a 16 fermate (rev annotata); cosa copiare in `kosmos::fx`; correzioni a R-04 e R-06 se la lettura le smentisce | haiku (esploratore) | — | `handoff/f2-resa/RUNE.md` con file:riga e rev; ogni soglia di R-04/R-06 confermata o corretta col motivo |
| R-10a | **Soglia dei fotogrammi prima degli effetti**: `scripts/fotogrammi.sh` in release su ogni pagina, fallisce oltre soglia, dentro `verify.sh --full`; misura su GPU vera (desktop-pc); rimisura alla prossima `gpui-kit` (cache dei nodi di layout, zed #67222) | sonnet | R-01 | tabella in `MISURE.md`, p95 ≤ 4 ms o pagina elencata; R-10 resta la correzione dopo gli effetti |
| R-01 | **Mappa** `file:riga` in `handoff/f2-resa/MAPPA.md`: (a) file senza GPUI da portare in `kosmos-core` e, per token, preset e `labels.rs`, ogni uso di tipi di GPUI; (b) file «geom» che usano solo `Pixels` e `Point`; (c) nei mockup (`docs/anteprima.html`, `docs/mockup/`) ogni `radial-gradient`, `conic-gradient`, `backdrop-filter`, `mask`, `letter-spacing` con il componente che lo deve rendere; (d) i punti che animano `opacity` su un contenitore; (e) cosa riusare di `examples/fx_spike/` | haiku | — | ogni conteggio ha il comando `rg` che lo riproduce; base attesa per (a): 61 file, 8.678 righe |
| R-02 | **`kosmos-core`, primo passo**: crate senza GPUI con `Color`, `Px`, token, preset, test di contrasto, `Labels`; `kosmos` lo riesporta e converte; guardie sui percorsi nuovi (confini in `RENDERER.md` §`kosmos-core`) | opus | R-01 | `cargo tree -p kosmos-core` senza righe `gpui`; `cargo test -p kosmos-core` verde; `scripts/regressione.sh` con 0 pixel diversi su ogni pagina nei tre temi; `style_guard` e `labels_guard` verdi; in `components/`, `panels/`, `modules/` il diff tocca solo gli `use` |
| R-03 | **`kosmos-core`, secondo passo**: la logica pura della mappa (a) e (b) con i suoi test | sonnet | R-02 | i file della mappa stanno in `kosmos-core`; il numero totale dei test non cala; tempo a freddo di `cargo test -p kosmos-core` scritto in `MISURE.md` accanto a quello di `cargo test -p kosmos`; regressione a 0 pixel |
| R-04 | **Nucleo di `fx`**: in `kosmos-core` i rasterizzatori (radiale e conico a più fermate, rumore, maschere e anelli SDF, sfocatura box×3, dithering); in `kosmos::fx` la cache (chiave: effetto, misura, scala, tema), generazione fuori dal thread principale con l'immagine vecchia stirata nel frattempo, risoluzione ridotta per ciò che è sfocato, `drop_image` allo sfratto, tetto di memoria; contratto dei token d'effetto del preset | opus | R-00, R-02 | in release: nessun fotogramma oltre 16 ms con `KOSMOS_FX_RESIZE=1` (spike: 63-148 ms); pannello 1280×800 a 2x generato in ≤ 100 ms per ogni effetto (spike: 92-445); a regime ≤ +0,1 ms per fotogramma contro la tinta unita; dopo 100 ridimensionamenti le immagini vive sono quante gli effetti visibili; un test prova il tetto di 32 MiB per finestra; nessuna gaussiana vera |
| R-05 | **Effetti nei componenti**, senza manopole: sfondo di scena, aloni, grana, bordo sfumato e luce sul bordo, ombre interne dai token, riempimento conico per anelli e indicatori, anello che ruota a fotogrammi pre-generati; pagina «Effetti» della vetrina | sonnet | R-04, R-10a | pagina «Effetti» catturata nei tre temi a 1280 e 760; `style_guard` verde; con gli effetti spenti nel preset 0 pixel diversi dalla baseline; `agy-ui revisione` senza ALTA; catalogo aggiornato |
| R-06 | **Vetro su sfondo noto**: una copia sfocata dello sfondo di scena, le superfici ne mostrano il ritaglio (`paint_image`); dove lo sfondo non è noto (overlay su contenuto vivo) la stessa superficie ripiega da sola sul velo `float` con grana e luce di bordo | opus | R-00, R-05 | pagina con 6 carte di vetro che scorre: 0 rigenerazioni durante lo scorrimento e ≤ +0,2 ms per fotogramma contro la tinta unita; tavola contro un mockup con `backdrop-filter: blur(18px)` ≤ 5% di pixel diversi a soglia 0,2 (Rune: 3,41%); catture a 1x e 2x, chiaro e scuro; test del ripiego |
| R-07 | **Tracking applicato**: elemento di testo di Kosmos che posa i glifi (`shape_line`, `paint_glyph`) per i ruoli in cui tracking × corpo vale almeno 0,25 px in valore assoluto, con misura della larghezza, troncamento e l'a capo di P-11. Se la strada non regge: patch di `letter_spacing` alle regole di `RENDERER.md` §Fork | opus | R-01 | test: larghezza con tracking meno larghezza senza = glifi × tracking × corpo ± 0,5 px; nella tavola il titolo hero è largo come in Chromium ± 1 px; ≤ +0,05 ms per fotogramma sulla Dashboard; nella regressione cambiano solo le pagine con quei ruoli, differenze elencate |
| R-08 | **Prova di GPUI Fast** (misura, non adozione), in una worktree e con `df -h` prima: feature `gpui-fast` di `gpui-kit`; regressione e albero di S-05 contro il backend attuale; CPU per fotogramma su Movimento, Grafici, Dati; prototipo di opacità di gruppo sui suoi strati e studio della sfocatura di sfondo sullo stesso meccanismo; ricambio dei file toccati nelle ultime quattro versioni di `gpui-fast` | opus | R-01 | `handoff/f2-resa/PROVA-FAST.md` con le misure e le righe di `RENDERER.md` aggiornate. **Soglia per adottare**: differenze di regressione tutte spiegate, fotogrammi non peggiori della base (1,27 ms), opacità di gruppo in ≤ 200 righe, ricambio dei file toccati < 15%. Passa: la voce apre le voci di adozione. Non passa: «STATO: decisione» con misure e alternative (fork solo Linux, attesa di upstream, emulazione definitiva) |
| R-09 | **Dissolvenze di gruppo senza renderer**: `KOSMOS_MOTION_AT=<0..1>` ferma ogni transizione a una frazione; caso di prova nella pagina «Effetti» (carta con ombra e figli sovrapposti, su livello noto e su contenuto vivo) con mockup HTML a `opacity: .5`; `Presence` e le dissolvenze tengono l'errore sotto soglia (superfici opache interpolate verso il livello sotto, ombra su curva propria) | opus | R-05 | su livello noto ≤ 2% di pixel diversi dal mockup a soglia 0,05 nel riquadro del gruppo; su contenuto vivo l'errore è misurato e scritto in `RENDERER.md` (serve a giudicare R-08); a riposo 0 pixel diversi dalla baseline |
| R-10 | **Fotogrammi**: `scripts/fotogrammi.sh` misura in release ogni pagina della vetrina (`KOSMOS_FRAME_STATS=1 KOSMOS_MOTION_LOOP=1`) e fallisce oltre soglia; le pagine che la superano passano a ciò che il renderer anima senza rieseguire la vista (`paint_animated_svg`, fotogrammi di `fx`) o tolgono lavoro dal `render`; misura su una GPU vera (desktop-pc) | sonnet | R-05, R-06, R-07 | tabella di tutte le pagine in `MISURE.md`; p95 ≤ 4 ms di CPU su ogni pagina, con il prima e il dopo di ogni pagina corretta; la misura su GPU vera è registrata oppure dichiarata «non provata» con il motivo |
| R-11 | **Preset**: `athena` riceve gli effetti del riferimento (aloni radiali, grana, luce di bordo, vetro dove il mockup approvato lo prevede); `riftgate_mono` resta piatto; contrasto del testo su vetro e gradienti nel caso peggiore | sonnet | R-05, R-06, R-07 | `riftgate_mono`: 0 pixel diversi dalla baseline salvo il tracking di R-07; `athena`: ogni differenza elencata con la causa; test di contrasto AA verdi sul fondo peggiore; tavole di `docs/anteprima.html#oggi` nei due temi con percentuale non peggiore di prima |
| R-12 | **Pagina «Resa»** della vetrina e mockup `docs/mockup/resa.html` che usa `backdrop-filter`, `radial-gradient`, `conic-gradient`, `mask-image`, `letter-spacing` e grana: è la prova del traguardo 2 | sonnet | R-09, R-11 | catture nei tre temi a 1280 e 760, e a 2x; tavole in `docs/fedelta/kosmos/resa-<tema>.png` con ≤ 5% di pixel diversi a soglia 0,2 per `athena`; `agy-ui revisione` senza ALTA |
| R-13 | **Proposte upstream pronte, non inviate**: gradienti radiali e conici per zed (patch del ramo `wt/s11` portata sul main di zed, Metal e HLSL scritti e dichiarati non provati), `letter_spacing` se R-07 lo indica, opacità di gruppo per `gpui-fast` se R-08 passa, segnalazione a Rune; una scheda per proposta in `docs/upstream/` (testo in inglese, patch, catture) | sonnet | R-07, R-08 | ogni patch passa `git apply --check` sul commit upstream annotato nella scheda; nulla è inviato; `PROSSIMO.md` chiede al proprietario la conferma all'invio, proposta per proposta |
| R-14 | **Collaudo di fase**: regressione, tavole, `agy-ui revisione` su ogni pagina toccata, traguardo 2 e fotogrammi misurati, catalogo | haiku (collaudatore) | tutte | traguardo 2 in `MISURE.md` con `scripts/kpi.py`; nessuna ALTA aperta; ogni riga di `RENDERER.md` §Decisione per limite porta lo stato («fatto», «in prova», «aperto») e la misura |

Il ramo `wt/s11` (fork di `gpui-pre` dello spike B) si conserva fino a R-13: la patch dei gradienti sta solo lì.

### F3 — Ergonomia per gli agenti e riuso

**Piano di fase (2026-11-25): `handoff/f3-agenti/`.** Strategia «la strada giusta è la più corta»: quattro pezzi nella
libreria (vocabolario di layout ricavato da un censimento delle catene delle app, `kosmos::prelude` che non riesporta
`div`, `kosmos::guard` a cricchetto chiamata dai test delle app, scheletri compilati per ricetta) e due cicli misurati
sulle app (migrazione col codemod provata a zero pixel dalla regressione delle schermate demo; prova d'uso A-09 in al
più tre giri). Contratti in `CONTRATTI.md`, 38 voci (27 alla stesura) con dipendenze e prove in `voci.json`. La tabella sotto resta il
contenuto; il piano aggiunge A-00 (censimento, `scripts/catene.py`), A-14 (codemod), C-01 (ciclo corto rimisurato),
C-02 (`regressione.sh --app`), A-16 (collaudo) e A-17 (rilascio di chiusura), divide A-02 in a (nucleo, opus) e b
(resto e pagina «Layout», sonnet), A-07 in a (i 5 tipi morti, deepseek) e b, A-09 in tre voci, AD-11 e AD-12 in a
(handoff nell'app) e b (esito), e fissa tre rilasci: alpha.5 (REL-5), alpha.6 (REL-6), alpha.7 (A-17). Misura che
orienta il piano (`handoff/f3-agenti/MAPPA.md` §5): Riftgate scrive `.gap(px(` 1.551 volte, `.border_` 748, `.bg(` 392,
`.rounded` 327, cioè molte sue catene sono superfici disegnate a mano, che spettano ai componenti e non alle primitive.

| Voce | Contenuto | Esecutore |
|---|---|---|
| A-01 | (anticipata e fatta in F1) | — |
| A-02 | **Primitive di layout complete** (riga, colonna, inserto, spaziatore, copertina, cornice, nastro, oltre a `Stack`/`Cluster`/`Grid`) così che una schermata non scriva mai `div().flex().gap_N()` | opus |
| A-03 | `kosmos::prelude` unico; le app non importano il renderer | sonnet |
| A-04 | **Guardia riusabile dalle app** (`kosmos::guard`, da chiamare in un test): vieta colori, raggi, durate **e** spaziature libere e catene di `div` oltre una soglia; sostituisce le guardie scritte a mano in Athena e Riftgate | sonnet |
| A-05 | Attriti d'API noti (`MISURE.md` §K-16): tipi di data, `None::<Button>`, `DashSection` con `AnyElement`, id in lista, elenco delle icone; da AD-04 (2026-11-25): `NumberInput` senza valore vuoto (Riftgate add_form, device_console), `Stepper` senza i nomi dei passi (Riftgate StepView), `DatePicker::today` scomodo senza orologio nell'app | sonnet |
| A-06 | Lint: bersagli minimi, movimento, contrasto degli stati | sonnet |
| A-07 | Moduli e tipi che nessuna app usa: provarli su una schermata reale con un esecutore economico; restano se la prova riesce, altrimenti si correggono o si tolgono (i 5 tipi senza riferimenti si tolgono) | sonnet + ds |
| A-08 | Ricette e skill `usa-kosmos` (fonte in `~/repos/agent-skills`) riscritte sul catalogo nuovo e su `scripts/api.sh` | sonnet |
| A-09 | **Prova d'uso sulle app**: Sonnet e DeepSeek rifanno dallo scheletro due schermate vere per app (Athena: Oggi e una vista dati del vault; Riftgate: Host master-detail e una vista dati), in worktree dell'app; `scripts/uso.py` sui transcript contro la riga base di A-12 e contro K-16; si corregge la libreria dove sbagliano e si ripete finché il traguardo 3 è misurato | haiku (collaudatore) + ds |
| A-13 | **Scheletri di schermata**: `scripts/nuova-schermata.sh <ricetta> <app>` genera una schermata che compila, da riempire coi dati, per ogni ricetta di `docs/ricette/`; sostituisce la scelta dei moduli a zero usi (`MasterDetail`, `CardGrid`, `SettingsForm`, `DataView`) | sonnet |
| AD-10 | Guardia A-04 chiamata dai test di Athena e Riftgate al posto delle loro guardie a mano, a cricchetto | sonnet |
| AD-11 | Athena: catene `div` → primitive di A-02, a ondate per cartella; handoff `handoff/kosmos-2` per il suo autopilota | haiku (mappa) + autopilota di Athena |
| AD-12 | Riftgate: `ds/net` → `NetGraph` (~2.600 righe doppie), moduli di schermata, catene → primitive; handoff `handoff/kosmos-2` | haiku (mappa) + autopilota di Riftgate |
| AD-13 | Doppioni locali di `riuso-token.md` §1.3 (helper `TextTone`, `legend`, `stack`/`row`, `chip`, `board.rs`) e `SettingsForm` nelle Impostazioni vere | sonnet |

### F4 — Chiusura

| Voce | Contenuto | Esecutore |
|---|---|---|
| Z-01 | `docs/MIGRAZIONE-2.md` completa (vecchio → nuovo, `sed` dove è meccanico), `CHANGELOG.md` | sonnet |
| Z-02 | Rilascio `v2.0.0`; Athena e Riftgate su `tag = "v2.0.0"`, verifica di ciascuna verde, test invariati | sonnet |
| Z-03 | Misura finale: `kpi.py`, `uso.py`, A-09 ripetuta sulla `v2.0.0`; traguardi 1-5 in `MISURE.md`, ciascuno «raggiunto» o «non raggiunto» col numero | haiku (collaudatore) |
| Z-04 | Residui per il proprietario, Rune in osservazione (strada C rivalutata a ogni suo rilascio stabile), CLAUDE.md delle tre repo allineati | sonnet |

## Residui per il proprietario

Ciò che le fasi chiuse lasciano a chi decide o a chi può provare su un dispositivo. Una riga si toglie quando è risolta.

**Da ricognizione (2026-12-19)** (nessuna blocca altro lavoro)

- **gpui-kit 1.0**: salto ora o no (raccomandazione: non ora), numeri in `docs/ricognizioni/gpui-kit-component/PROPOSTE.md`.
- **Regola agy per i componenti di porting** (nati da una proposta, copiati o clean-room): li crea agy o Claude li porta
  dalla scheda? Catture e tavola restano in ogni caso.
- **Esc a due tempi della palette** (RCP-gpui-kit-command-05).
- **Proposte zed-ui**: avviare 01 (chip a interruttore, domanda di Athena) e 03 (`CopyButton`)? Il Picker generico (08)
  cambia il nucleo della palette: da pianificare con opus.
- **Non misurato**: costo e durata della sintesi opus di zed-ui; le ipotesi delle schede Zed su accessibilità del picker
  e `PopupMenu` (le misura RCP-zed-ui-05).
- **`.pyc` tracciati per errore**: `scripts/ricognizione/__pycache__/` e altri 22 `.pyc` sono in git e si rigenerano a ogni
  esecuzione; da togliere con `git rm --cached` e una riga `__pycache__/` in `.gitignore` (oggi solo `scripts/__pycache__/`).

**Da f4-richieste (2026-12-13)**

- **Decisioni che aspettano in Riftgate** (`riftgate:handoff/kosmos-2/PROSSIMO.md`, `STATO: decisione`): D4, il layout
  nuovo della schermata Host su `MasterDetail` (se serve un elenco più largo nasce una richiesta `MasterDetail::ratio`);
  D5, come chiudere le «superfici» di MIG-09 (parte meccanica finita, catene 3.150 → 2.845). Da lì dipende AD-12b di F3.
- **Athena, `handoff/kosmos-2` fermo**: `STATO: fatto` con KS3-24 aperta (Impostazioni su `SettingsForm`: i controlli
  sono nel tag da alpha.11) e fuori dalla lista del cron. Catene a 4,1 ogni 100 righe contro il traguardo sotto 1: la
  voce AD-11c di F3 scrive lì la seconda serie di ondate e lo rimette in giro, salvo indicazione contraria.
- **`RadialBar` con l'etichetta sotto la soglia `centre_small_fits`** (Novità 1.1.4 (a)): mostrare o no l'etichetta è una
  scelta d'aspetto, deriva precedente a RQ-01.
- **`kosmos_guard` di Riftgate rosso su master** (51ab0b20f): 4 file dell'app sopra il cricchetto (`app/gate.rs`,
  `screens/hosts/iris_hub_channels.rs`, `screens/hosts/iris_packages/progress.rs`, `screens/vpn/mesh/mod.rs`), saliti con
  lavoro di altre sessioni di Riftgate. Il rilascio di chiusura di F3 lo chiede verde.
- **Rossi già presenti in Athena** (RQ-16): `athena-cloud` 3 e `athena-evals` 4 (manca
  `evals/tutor_ricerca/query_bench.json`); il suo `verify.sh --full` si ferma al primo binario rosso sotto carico
  (`athena-agent sta_nel_tempo`), quindi il conteggio intero prima e dopo il bump non è confrontato.
- **Non provato**: trascinamento col mouse nell'albero di `MasterDetail` e cattura dello stato di rilascio dopo le
  correzioni di RQ-15 (provati i tasti); gesti della schermata Host di Riftgate a schermo; `scripts/agent/verify.sh` di
  Riftgate (rimisurati solo build e test di `desktop-native`); `agy-ui mockup` col modello nuovo (RQ-14).
- **Punti MEDIA e BASSA delle revisioni** non corretti: elenco in `docs/f4-richieste/NOTE-APP.md`, voce A-19 di F3.
- **Disco a 18 GB liberi** (91%) dopo la build di collaudo di Riftgate, sotto la soglia di 40 GB delle regole §APP: le
  target rigenerabili vanno ripulite prima della prossima build di un'app.
- **Ricetta `ottimizza-claude`**: `CLAUDE.md` dichiara la rev. 2026-11-25.2; le 2026-11-26.1 e 2026-12-05.1 sono da
  applicare a un punto di pausa.
- **File non tracciati di un'altra sessione** nel checkout: `docs/mockup/athena-vault/{agy-va73,albero.html,esercizi.html,tabella.html}`.
- **Piccoli, senza voce**: `labels.rs` a 531 righe; pagina del grafo di rete non deterministica fra catture (1-4% di
  pixel); indice del catalogo a 5.996 token su 6.000.

**Da F1 (2026-11-25)**

- **`compact_below` di Athena (720 px)**: a 760 px il rail resta largo e il ProgressRing del modulo hero va sotto il bordo (revisione agy-ui P-17, ALTA 3 in `docs/f1/rev-p17.md`). Portarlo a 820 px cambia l'aspetto di Athena: decide il proprietario.
- **Da portare nelle app al prossimo tag** (finestra di Athena aperta il 2026-11-25 fino al suo «finestra chiusa»): Picture (KS2-11 di Athena, KS2-08 di Riftgate) e `MessageActions` con i bottoni passati uno per volta con `.lead()` in Studio di Athena.

- **Mockup `docs/mockup/kosmos/bacheca.html`**: scritto da un agente, mai approvato.
- **AD-03**: ~50 nomi accessibili di `Switch` in Riftgate scelti da un agente, da rileggere; Windows/macOS di Riftgate non provati dopo il bump (`windows-sys` nel lock).
- **Rosso già presente in Athena**: `athena-service plan_edit` (annotato in `docs/STATUS.md` di Athena).
- **Clippy di Riftgate desktop-native** non è coperto dal suo `verify.sh` (P-18): la verifica verde di Riftgate vale per
  `verify.sh` più `cargo build && cargo test` in `desktop-native`.
- **Non provato in F1**: lettore di schermo vero (Orca; AccessKit letto via AT-SPI solo sulla pagina dei campi, P-21);
  portale del sistema per chiaro/scuro e movimento ridotto (`gdbus` in timeout su build-server, P-10) e cambio d'aspetto
  a caldo; schermate Flotte, Iris e Impostazioni di Riftgate e `vault/board` di Athena nel collaudo d'adozione (nessuna
  variabile di route, AD-05: la aggiungono le ondate di F3); consumi reali degli hook OPT-3/OPT-4.
- **Visti e non corretti** (P-10): evidenziazione di `MarkedText` sfasata nel gruppo Subhead della vetrina, `Checkbox`
  centrate nel gruppo Checkbox e TextArea.
- **Skill `usa-kosmos`**: il commit 83eed57 in `~/repos/agent-skills` (fondamenta di F1) non è pushato.

**Da F0 (2026-11-23)**

- **Versione `2.0.0-alpha.1`, non `2.0.0`**: scelta dell'autopilota, reversibile. `gpui-kit` 0.11 cambia i tipi e le app
  passano alla v2 in AD-02/AD-03 (F1); `v2.0.0` è riservata al rilascio di chiusura (F4).
- **Ciclo corto a 3,1 s contro l'obiettivo di 3 s** (S-07, load 2-4). Il pavimento è il link del DWARF di gpui (~1,9 s);
  scendere chiede `debug = 0` sulle dipendenze, cioè ricompilare gpui nella target condivisa con Athena. Non fatto: va
  deciso se il decimo di secondo vale la ricompilazione e la perdita dei simboli di debug di gpui anche per Athena.
- **Ramo `wt/s11` su origin** (fork di `gpui-pre` con i gradienti nativi): non si cancella prima di R-13.
- **Invii upstream** (zed, gpui-fast, Rune): R-13 prepara le proposte, l'invio aspetta la conferma, proposta per proposta.
- **`~/repos/athena/target/dx`** (4,6 GB, lasciati da `dx` nello spike S-08): rigenerabili, fuori da questo repo; si
  cancellano quando serve spazio.
- **Non provato in F0**: stati interattivi (hover, focus, menu aperti) dopo il salto a `gpui-kit` 0.11 (li copre F1 con
  la pagina «Stati» e gli stati forzati); app reali con 0.11 e build vera di Athena con `collega.sh` (AD-01, AD-02); albero di
  S-05 nella vetrina con rail e in mono (P-06 di F1).
- **Difetti trovati e assegnati**: commento di documentazione di `Button::wrap` finito sopra `shortcut`
  (`components/button.rs:96`, voce P-04a); `Pill` larga quanto la riga dentro `Callout` e `ChatMessage` (colonna flex
  senza `items_start`, `callout.rs:124` e `chat_message.rs:98`: ipotesi letta nel codice, non provata; voce P-16).

## Regole di questo piano

- Regole di lavoro: `CLAUDE.md` di questo repo e nota dell'autopilota (`scripts/agent/autopilota-nota.md`).
- Le app sono il banco di collaudo (direttiva 2026-11-24): l'autopilota di Kosmos le modifica e le aggiorna con le
  regole di `autopilota-nota.md` §APP (CLAUDE.md dell'app letto prima, lock del suo autopilota libero, worktree
  dell'app, verifica dell'app verde, test invariati, mai force push, rev di Iris non toccata).
- Un traguardo si dichiara raggiunto solo con la misura sulle app (`kpi.py`, `uso.py`, A-09), non sulla vetrina.
- Fine del piano: Athena e Riftgate girano su Kosmos `v2.0.0` e i traguardi 1-5 sono misurati.
- Una voce che scopre un limite del renderer non si chiude con «non si può»: apre una voce di F2 con la strada proposta.
- Una misura che smentisce una riga di questo piano la corregge nella stessa voce.
