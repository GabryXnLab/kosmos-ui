# Piano di Kosmos (v3)

Riscritto il 2026-12-23 su decisione del proprietario. La v2 (F0-F4 del 2026-11-23, con le tabelle delle voci chiuse di F0 e F1) sta
nella storia di git (`git log -- docs/PIANO.md`). Evidenze: `docs/analisi-2026-12-23/` (indice nel suo `README.md`).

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
- **2026-12-23** — **Kosmos ha la priorità sugli altri progetti.** Deve diventare completo e pronto per un uso serio e superare tutti i
  concorrenti su ogni asse, comprese le scene 3D chieste dalle app. Il lavoro lo portano avanti gli autopiloti, fase dopo fase, senza
  aspettarlo; niente risparmi di modello dove la qualità ne guadagna; il limite sono le risorse della macchina. Nessun costo nuovo.

## Cosa vuol dire «superare»

La scala delle analisi precedenti si fermava a 3, cioè alla parità: non poteva dire «meglio». Dal 2026-12-23 gli assi sono 17 e il **4**
si dà solo con un vantaggio misurato sul migliore, stesso contenuto e stessa macchina (`docs/analisi-2026-12-23/CRITERI.md`). Quindi:

- **Un asse è superato** quando un confronto è vinto con il comando nel repo: nel banco comune (B-05) per ciò che si cronometra, in una
  **prova di confronto** per il resto, cioè lo stesso compito eseguito su Kosmos e su almeno due concorrenti (voce «confronto» di ogni fase). Senza numero è «non provato».
- **Un asse non si dichiara superato per confronto con le note altrui.** I voti degli altri stack sono letture, non misure.
- Su due assi il primato non è raggiungibile col solo codice, e il piano lo dice invece di fingere: **maturità** (anni, app di altri) e
  **accessibilità contro il browser** (finché GPUI non espone il testo statico, gpui#224). Lì il traguardo è la parità con il migliore
  degli stack nativi, più la distanza residua scritta.

## Traguardi per asse

Oggi = voto dell'audit (`kosmos.md`, ±0,5). Il traguardo numerico è ciò che la fase deve far vedere nel banco o in un test.

| # | Asse | Oggi | Traguardo misurato | Fase |
|---|---|---|---|---|
| 1 | Layout a token | 3 | catene `div()` nelle app < 1 ogni 100 righe; 0 spaziature libere | F3, F7 |
| 2 | Stati e transizioni | 2,5 | ogni transizione interrompibile, la molla eredita la velocità; test | F7 |
| 3 | Focus e tastiera | 2,5 | ogni azione della vetrina eseguita da sola tastiera in un test | F6 |
| 4 | Accessibilità | 1,5 | `atspi.py` su tutte le pagine; compito letto e concluso con un lettore vero registrato: nessun concorrente nativo ne pubblica uno | F6 |
| 5 | Uscite e layout animati | 2 | transizione fra pagine ed elemento condiviso, movimento ridotto rispettato | F7 |
| 6 | Effetti | 1 | pagina «Resa» ≤ 5% di pixel diversi dal mockup in Chromium, con meno CPU e memoria di Chromium sulla stessa pagina | F2 |
| 7 | Componenti dati | 2,5 | tabella da 1 milione di righe con colonne bloccate e più ordinamenti; editor, colore, ora; nessuna lacuna dell'audit | F7 |
| 8 | Tema | 2,5 | preset da un colore seme con contrasto garantito da test; preferenze di sistema provate su Linux e Windows, su macOS solo «compila» | F7, F8 |
| 9 | Agenti | 2,5 | A-09: ≤ 10 chiamate a schermata, 0 API inventate; l'agente guida l'app viva da un canale | F3, F8 |
| 10 | Fotogrammi | 2 | primo del banco in lista virtuale e scorrimento; hover p95 con 1.000 righe vere ≤ 10 ms (gpui-kit 0.11: 47,9) | F5 |
| 11 | Memoria e peso | 0,5 | PSS a 30 e 1.000 righe sotto il migliore del banco (Iced: 49 e 70 MB) o distanza scritta con la causa | F5 |
| 12 | Testo | 1,5 | tracking come Chromium ± 1 px; pagina di prova bidi, emoji, cinese, font variabile senza difetti | F2, F6 |
| 13 | IME | 1,5 | composizione, tasti morti e finestra dei candidati provati con un IME vero su X11 e Wayland | F6 |
| 14 | Scene 3D | 0 | riquadro 3D a 60 fps sulla GPU integrata, con meno memoria di Bevy a parità di scena; skinning uguale a three.js ± 0,1 mm | scena-3d |
| 15 | Piattaforme | 1 | Wayland e X11 nativi; Windows con test eseguiti su Windows; macOS compilato | F8 |
| 16 | Prove e strumenti | 2,5 | CI verde a ogni push; regressione visiva e test senza finestra; canale d'ispezione | F8 |
| 17 | Maturità | 1 | `v2.0.0`, politica semver e di deprecazione, documentazione pubblica in inglese | F8, F4 |

I cinque traguardi della v2 restano e si misurano con `scripts/kpi.py`, `scripts/uso.py` e A-09 (`docs/MISURE.md`): passive, resa, agenti,
riuso, ciclo. Quelli su agenti e riuso si misurano **sulle app**, mai sulla vetrina.

## Livelli, invece di compromessi

| Livello | Cosa contiene | Chi lo paga |
|---|---|---|
| `kosmos-core` | token, etichette, logica pura; senza GPUI | tutti, pochi KB |
| `kosmos` | componenti e moduli su GPUI ufficiale | ogni app |
| `kosmos::fx` | effetti statici, spenti nei preset piatti | il preset che li accende, con un tetto di memoria |
| feature `gpui-fast` | motore GPUI Fast: meno CPU nello scorrimento, texture senza copia su Linux | l'app che la accende |
| `kosmos-scene-core`, `kosmos-scene` | scene 3D | l'app che li dichiara |

## Strategia per il renderer (direttiva «Rust, non GPUI»)

Decisa in `docs/RENDERER.md`: A per ciò che è statico, nessun fork di `gpui-pre`, C come riferimento. Tre fatti del 2026-12-23 la
aggiornano: `gpui-kit` 1.x è passata alla GPUI ufficiale e `gpui-pre` non esce più; la sfocatura di sfondo per elemento è riaperta a
monte (gpui#374); GPUI Fast espone una texture condivisa senza copia su Linux, ma **non** ha opacità di gruppo né sfocatura.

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

Una fase = un handoff in `handoff/<id>/`, chiuso = cancellato, con rilasci di gruppo (§Adozione continua). La transizione prende la prima
riga **né fatta né «in parallelo»**; se un handoff è già in `STATO: continua` riprende quello e non ne scrive un altro. **F4 parte solo con S3 e F3 fatte**: prima resta in `attesa`, e la riapre `scripts/agent/riapri.sh`.
L'ordine viene dai voti: prima la base e la resa, poi le misure che mancano a tutto il resto, poi accesso, componenti e piattaforme.

| Fase | Handoff | Contenuto | Criterio di fine | Stato |
|---|---|---|---|---|
| F0 | `f0-strumenti` (chiuso, cancellato) | strumenti del ciclo, `gpui-kit` aggiornato, tre spike sul renderer, ADR | `scripts/agent/verify.sh` verde, baseline di regressione nel repo, `docs/RENDERER.md` deciso | **fatta** 2026-11-23, tag `v2.0.0-alpha.1`: `verify.sh --full` esce 0 (75 s a caldo), `regressione.sh` esce 0 su 228 catture (nessuna differenza oltre 0,005%), `RENDERER.md` «Stato: deciso», 14 voci su 14 |
| F1 | `f1-fondamenta` (chiuso, cancellato; resti in `docs/f1/`) | feature passive; **adozione v2 nelle app**; catalogo generato, alias, hook; guardie di comportamento | traguardo 1, guardie verdi, nessuna ALTA aperta; Athena e Riftgate sul tag alpha di chiusura con la loro verifica verde; riga «Uso» di base | **fatta** 2026-11-25, tag `v2.0.0-alpha.4` (56cbf23), 47 voci su 47. Rimisura alla transizione: `verify.sh --full` esce 0, `regressione.sh` esce 0 su 264 catture, `albero.py` 88 dump e 6.859 nodi con 0 difetti, `kpi.py` px di spaziatura 0, senza focus / senza ruolo 0 / 0, hover istantanei 0, indice del catalogo 5.850 token; nessuna ALTA aperta (una lasciata al proprietario, §Residui); Athena (b5f688e1) e Riftgate (818395bfd) dichiarano il tag, verifica delle app verde alla chiusura (P-18: Athena 6.321 test e il solo rosso già presente `plan_edit`, Riftgate desktop-native 311+6+3), non rieseguita alla transizione; righe KPI e Uso «chiusura F1» in `MISURE.md` |
| RQ | `f4-richieste` (chiuso, cancellato; resti in `docs/f4-richieste/`) | fuori dall'ordine delle fasi, su decisione del proprietario (2026-12-05): tutte le richieste aperte delle app a Kosmos (Riftgate, Atlas, Athena), RQ-01..RQ-17; non è la F4 di chiusura | nessuna richiesta `stato: aperta`, Athena e Riftgate sul tag di chiusura con la loro verifica verde, `scripts/agent/verify.sh` verde | **fatta** 2026-12-13, tag `v2.0.0-alpha.15` (eb3a500), 17 voci su 17. Rimisura alla transizione: 12 richieste, tutte `stato: risposta`; `scripts/agent/verify.sh` esce 0 (clippy e test); `Cargo.lock` di Athena (8436a843) e di Riftgate (94fb84ce0) fissano eb3a500; Riftgate `desktop-native` su master 51ab0b20f: `cargo build` esce 0, lib 419 test verdi, solo rosso `kosmos_guard` (4 violazioni di cricchetto nel codice dell'app, già rosso prima del bump); Athena non rieseguita alla transizione (RQ-16, 2026-12-11: 6.935 test verdi e gli stessi 7 rossi di prima del bump, clippy verde). `verify.sh --full` esce 1 per 4 difetti di `albero.py` nati prima (voce C-05 di F3). Righe KPI e Uso «chiusura f4-richieste» in `MISURE.md` |
| RC | `ricognizione` (chiuso, cancellato; metodo in `docs/ricognizioni/METODO.md` e `FORMATO.md`) | fuori dall'ordine delle fasi, su decisione del proprietario (2026-12-17): modalità agentica di ricognizione dei progetti GPUI altrui (CLI, skill, agente `ricognitore`, barriera delle licenze, vigilanza mensile), RC-00..RC-07; propone, non implementa | primo caso misurato (`MISURA.md`), `PROPOSTE.md` del caso grande, caso GPL oltre la barriera, vigilanza in cron | **fatta** 2026-12-19, nessun tag (niente in `crates/`, app non toccate), 8 voci su 8. Rimisura alla transizione: `python3 -m unittest discover -s scripts/ricognizione/test` 33 test verdi; `docs/ricognizioni/gpui-kit-command/MISURA.md`, `gpui-kit-component/PROPOSTE.md` e `zed-ui/PROPOSTE.md` presenti; `barriera.py docs/ricognizioni/zed-ui` esce 0; crontab `0 5 1 * *` con `vigila.sh`; `scripts/agent/verify.sh` alla chiusura (commit della transizione) |
| tachys | `tachys` | adozione di `tachys prova` nel verify | handoff in `STATO: fatto` | **fatta** 2026-12-22 |
| F2 | `f2-resa` | rilascio delle correzioni ferme, Iris sul tag, salto a `gpui-kit` 1.1, banco comune, `kosmos-core`, `kosmos::fx`, vetro, tracking, GPUI Fast, pagina «Resa» | asse 6 e traguardo di resa misurati; tutte le app sul tag di chiusura | **da fare, parte subito** |
| S3 | `scena-3d` | crate facoltativi per le scene 3D, da una prova su GPU vera fino alle tre app | asse 14 misurato; `cargo tree -p kosmos` senza traccia dei crate 3D | **in parallelo**, in una worktree propria |
| F3 | `f3-agenti` | residuo: AD-13, A-16, A-17 | traguardi 3, 4, 5 misurati sulle app | in corso: 46 voci su 49, `attesa` di Athena; la riapre `scripts/agent/riapri.sh` |
| F5 | `f5-prestazioni` | fotogrammi, memoria, avvio e peso contro gli altri stack | assi 10 e 11 nel banco | da fare |
| F6 | `f6-accesso` | accessibilità, tastiera, testo, IME | assi 3, 4, 12, 13 | da fare |
| F7 | `f7-componenti` | componenti mancanti, movimento, tema da seme | assi 1, 2, 5, 7, 8 | da fare |
| F8 | `f8-piattaforme` | Windows, Wayland, macOS, CI, canale per gli agenti, documentazione pubblica | assi 9, 15, 16, 17 | da fare |
| F4 | `f4-chiusura` | `v2.0.0`, misura finale, A-09 ripetuta | tutte le app su `v2.0.0` con verifica verde; matrice dei 17 assi rifatta da chi non ha scritto il codice | da fare |

### Adozione continua: un proprietario per ogni app

«Proprietario» è chi alza la versione e risponde se l'app resta indietro. Un rilascio di gruppo si chiude quando ogni riga con dipendenza
è sul tag, oppure ha scritto il motivo e la data di ripresa.

| App | Dove dichiara Kosmos | Chi fa il bump | Verifica |
|---|---|---|---|
| Athena | `Cargo.toml` di radice, tag | autopilota di Kosmos (voce REL) | il suo `verify.sh --full` |
| Riftgate | `desktop-native/Cargo.toml`, tag | autopilota di Kosmos, con `scripts/agent/bump-kosmos.sh` del repo | `verify.sh` più build e test di `desktop-native` |
| Iris | `desktop/Cargo.toml`, oggi rev `d646c3c` | autopilota di Kosmos **da REL-19-iris** (prima nessuno) | build e test di `desktop/` |
| iris-ui, iris-keryx | cloni dello stesso repo di Iris | nessun bump a parte: ricevono quello di Iris col pull; iris-ui, fermo al 13/12, si propone di toglierlo | — |
| Talos | nessuna finché non c'è il 3D | corsia `scena-3d` (SC-12), poi autopilota di Kosmos | `scripts/agent/verify.sh` |
| Morphe | nessuna: è il fornitore del contratto dell'avatar | corsia `scena-3d` (SC-14) | prove del rig in Rust |
| Atlas | nessuna: la sua UI vive in Riftgate | — | — |

- **Rilasci di gruppo**: un `v2.0.0-alpha.N` per gruppo di voci, mai per voce. La voce REL fa tag, bump delle app con dipendenza, verifica
  di ciascuna verde, riga KPI e riga «Uso». La versione in `Cargo.toml` è quella del tag (guardia di B-03).
- **Deroghe** (lette da `scripts/app.py`): una riga `- deroga: <App> | <scadenza> | <motivo>` a inizio riga, sotto questo titolo;
  scadenza = data `AAAA-MM-GG` (compresa) o tag `v2.*` (scade quando il tag esiste). Senza motivo non vale.
- **Chiusura di una voce di componente**: `passes: true` solo se il componente è usato in una schermata vera (`uso: <app>:<file>`) o se la
  nota dice perché no.
- **Lavoro lungo di schermata**: handoff `handoff/kosmos-2/` nel repo dell'app, eseguito dal suo autopilota.
- **Instradamento**: `cargo`, catture, regressione e bump sono di haiku o sonnet; opus per nucleo, renderer e cause ignote.
- **Build pesanti** sul PC di casa quando è acceso, se la voce lo permette: la macchina di sviluppo ha 4 core e un compilatore alla volta.
- Regole per scrivere nei repo delle app: `scripts/agent/autopilota-nota.md` §APP. Chi integra in Kosmos fa prima `git fetch` e
  `git merge --no-edit origin/main`; le baseline si rigenerano solo dopo quel merge.

### F2 — Base e resa oltre il web

**Handoff: `handoff/f2-resa/`** (22 voci, quattro gruppi). La mappa di R-01 è già fatta: `docs/analisi-2026-12-23/mappa-f2.md`, che
corregge le voci del 2026-11-23 (§7).

| Gruppo | Voci | Esito |
|---|---|---|
| 0 Rilascio | B-01 integra il lotto cloud, B-03 versione e stato delle app, REL-19, REL-19-iris | `alpha.19` su GPUI attuale; Athena e Riftgate allineate, Iris con la sua voce per non bloccare il resto |
| 1 Base | B-04 salto a `gpui-kit` 1.1.0 e Rust 1.100, B-05 banco comune, R-10a soglia dei fotogrammi, REL-20 | tutto ciò che segue si costruisce e si misura una volta sola |
| 2 Nucleo | R-02, R-03 `kosmos-core`; R-04 nucleo di `fx`; R-07 tracking; R-08 GPUI Fast | effetti e testo pronti, motore scelto con una misura |
| 3 Resa | R-05, R-06, R-09..R-14, REL-F2 | pagina «Resa», preset aggiornato, chiusura |

Perché il salto di versione viene prima degli effetti: cache, posizione dei glifi e formato delle immagini cambiano fra 0.11 e 1.1, e
rimandarlo vorrebbe dire rifare misure e baseline. Sostituisce la raccomandazione del 2026-12-19 («non ora»), che guardava solo i componenti.

### S3 — Scene 3D (`scena-3d`)

**Handoff: `handoff/scena-3d/`** (19 voci). Due crate facoltativi: `kosmos-scene-core` (scena, camera, selezione, animazione; senza GPU) e
`kosmos-scene` (elemento e motore su wgpu, nessun tipo di wgpu nell'API). Un'interfaccia sola, quattro livelli:

| Livello | Come | Dove gira |
|---|---|---|
| L0 | lo stesso motore su un driver software, stato dichiarato a schermo | host senza GPU, prove automatiche |
| L1 | resa fuori schermo, rilettura asincrona, `paint_image` | ovunque |
| L2 | texture condivisa senza copia, feature `gpui-fast` | Linux; Windows e macOS da studiare |
| L3 | ombre, ambiente riflesso, contorno di selezione | GPU adatta |

La prima voce è una prova usa-e-getta sul PC di casa che confronta L1, L2 e kiss3d con soglie scritte prima; il motore si scrive dopo.
Il core (SC-02, SC-03) non dipende dal suo esito e parte insieme.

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

### F5 — Prestazioni e memoria

Il fatto che la motiva: in un banco pubblico (`gui-bench`, 2026-12-16, di una parte interessata) `gpui-kit` 0.11 è primo nella lista
virtuale (0,6 ms a fotogramma) e ultimo con 1.000 righe costruite davvero (hover p95 47,9 ms contro 10,3 di Iced; 148 MB contro 70).

| Voce | Contenuto | Esecutore | Criterio |
|---|---|---|---|
| PF-01 | Profilo dell'hover con 1.000 righe vere: cosa si ricalcola, cosa si può isolare o mettere in cache | opus | causa con numeri; ipotesi scartate scritte |
| PF-02 | Correzione nella libreria: viste isolate per riga, stato di hover senza ridisegnare la pagina, virtualizzazione automatica oltre una soglia | opus | hover p95 ≤ 10 ms nel banco |
| PF-03 | Chat, `MasterDetail`, `OutputList` e liste ad altezza variabile virtualizzate | sonnet | 10.000 messaggi a p95 ≤ 4 ms |
| PF-04 | Memoria: contesto grafico, atlante, font, icone, immagini di `fx`; ciò che resta dopo la chiusura di una finestra | opus | PSS prima e dopo per voce di spesa; obiettivo di asse 11 |
| PF-05 | Peso del binario e avvio: feature non usate, icone richieste una per una, profilo di rilascio consigliato alle app | sonnet | MB e ms prima e dopo |
| PF-06 | Consumo a riposo: 0 fotogrammi senza eventi in ogni pagina | sonnet | guardia nel verify |
| PF-07 | Grafici densi (1 milione di punti) e cache dei tracciati | sonnet | contro egui_plot, stesso dato |
| PF-08 | Misura per istruzioni, stabile anche a macchina carica, nel verify | sonnet | regressione del 5% rilevata da un caso di prova |
| PF-09 | Banco completo e rilascio di fase | haiku, sonnet | tabella in `MISURE.md` con ogni stack, vinto o perso |

### F6 — Accesso: accessibilità, tastiera, testo, IME

| Voce | Contenuto | Esecutore | Criterio |
|---|---|---|---|
| AC-01 | I 31 ruoli che oggi vede solo l'ispettore (titoli, tabelle, avvisi, immagini) arrivano ad AccessKit | sonnet | `atspi.py` su tutte le pagine, 0 difetti |
| AC-02 | `LiveRegion` (copia con attribuzione da gpui-kit), usata da toast, palette e avanzamenti | sonnet | annuncio visto da un client AT-SPI |
| AC-03 | Testo statico leggibile su Linux (gpui#224): correzione locale se possibile, scheda per upstream | opus | un client legge un paragrafo intero |
| AC-04 | Prova con Orca vero, senza schermo e registrata: tre compiti (tabella, modulo, dialogo) | sonnet | trascrizione nel repo, comando ripetibile |
| AC-05 | Tastiera completa: popover, menu contestuale, scorciatoie per piattaforma | sonnet | test che percorre ogni pagina senza mouse |
| AC-06 | Pagina «Testo»: bidi, emoji composte, cinese, font variabile, subpixel; correzioni in Kosmos o scheda | opus | confronto con Chromium per riga |
| PL-02 | Wayland nativo acceso accanto a X11 | sonnet | vetrina sui due, scala frazionaria provata |
| AC-07 | IME: fcitx5 con pinyin e tasti morti su X11 e Wayland; `MathField` con la posizione vera dei candidati | sonnet | sequenze di tasti registrate in un test |
| AC-08 | Direzione destra-sinistra: lati logici nelle primitive | opus | pagina specchiata, 0 pixel di differenza in sinistra-destra |
| AC-09 | Formati per lingua (numeri, date, valute) dietro un tratto, senza dati pesanti nel core | sonnet | test su tre lingue |
| AC-11 | Confronto: stesse tre schermate in Kosmos, Slint, egui e gpui-kit nudo; nodi AT-SPI senza nome o ruolo, testo leggibile, azioni raggiunte da tastiera, sequenze IME riuscite, corpus di testo contro HarfBuzz | sonnet | tabella e comando nel repo; vinto o perso per ognuno |
| AC-10 | Collaudo e rilascio di fase | haiku, sonnet | assi 3, 4, 12, 13 rimisurati |

### F7 — Componenti, movimento, tema

| Voce | Contenuto | Esecutore | Criterio |
|---|---|---|---|
| CP-01 | Tabella: più ordinamenti, colonne e righe bloccate, ridimensionamento, copia come testo | opus | 1 milione di righe a p95 ≤ 4 ms |
| CP-02 | `ColorPicker`, `TimeField`, `CopyButton`, `Otp`, campo con maschera, carosello | agy, poi sonnet | «Fatto per una voce UI» |
| CP-03 | Editor di codice coi token di Kosmos, dietro una feature | opus | file da 50.000 righe fluido; chi non accende la feature non paga |
| CP-04 | Testo ricco: markdown in streaming e modifica essenziale | sonnet | risposta di un modello senza salti |
| CP-05 | Transizione fra pagine ed elemento condiviso | opus | interrompibile, spento col movimento ridotto |
| CP-06 | Molle che ereditano la velocità; le 8 animazioni non interrompibili | sonnet | test sulla continuità della velocità |
| CP-07 | Preset da un colore seme in uno spazio percettivo, contrasto garantito | opus | 100 semi casuali con seme fisso, tutti AA |
| CP-08 | Esportazione: PNG, SVG e CSV di grafici e tabelle, PDF di una vista | sonnet | file riaperti in un test |
| CP-09 | Pannelli agganciabili e finestre staccate coi token (base: `DockArea`) | opus | disposizione salvata e ripresa |
| CP-10 | Tipi pubblici senza uso (153 su 437 il 19/12): uso, unione o rimozione prima della `v2.0.0` | sonnet | quota sotto il 15%, ogni resto motivato |
| CP-12 | Layout nelle app: catene `div()` rimaste, una classe alla volta, con le primitive che mancano | sonnet | < 1 ogni 100 righe in Athena, Riftgate e Iris, o classe lecita col motivo |
| CP-13 | Confronto: 12 transizioni verificate senza finestra (valore intermedio, interruzione a metà), tabella 1 milione × 20, preset da un seme, contro gpui-kit nudo, Slint e la pagina web equivalente | sonnet | tabella e comando nel repo |
| CP-11 | Collaudo e rilascio di fase | haiku, sonnet | assi 1, 2, 5, 7, 8 rimisurati |

### F8 — Piattaforme, strumenti, pubblico

| Voce | Contenuto | Esecutore | Criterio |
|---|---|---|---|
| PL-01 | CI: clippy, test e guardie a ogni push, sul runner che non costa | sonnet | un errore introdotto apposta la fa diventare rossa |
| PL-03 | Windows: residuo di `handoff/windows` (WIN-03), test eseguiti su Windows, preferenze di sistema | sonnet | esito di un giro vero in `docs/WINDOWS.md`; entro i minuti gratuiti |
| PL-04 | macOS: compilazione controllata, scorciatoie e differenze scritte | sonnet | «compila», mai «funziona» senza un Mac |
| PL-05 | Canale per gli agenti: l'app di sviluppo espone albero, cattura e input su un socket locale, e un server MCP sopra | opus | un agente conclude un compito nella vetrina; spento nei binari di rilascio |
| PL-06 | A-09 con quel canale | haiku | ≤ 10 chiamate a schermata |
| PL-07 | Politica semver, deprecazioni, tabella di compatibilità con `gpui-kit`, controllo automatico delle rotture | sonnet | rottura introdotta apposta rilevata |
| PL-08 | Documentazione pubblica in inglese generata dal catalogo, galleria statica con le catture | sonnet, agy | pagina generata in locale; la pubblicazione aspetta il proprietario |
| PL-09 | Preparazione a crates.io come `kosmos-ui` (`kosmos` è occupato) | sonnet | `cargo publish --dry-run` verde; l'invio aspetta il proprietario |
| PL-11 | Confronto: stesso compito dato allo stesso modello su Kosmos, gpui-kit nudo e Slint (turni, token, errori); tempo da modifica a cattura; piattaforme con prova eseguita | haiku | tabella con i transcript misurati |
| PL-10 | Collaudo e rilascio di fase | haiku, sonnet | assi 9, 15, 16, 17 rimisurati |

### F4 — Chiusura

| Voce | Contenuto | Esecutore |
|---|---|---|
| Z-01 | `docs/MIGRAZIONE-2.md` completa, `CHANGELOG.md` | sonnet |
| Z-02 | Rilascio `v2.0.0`; tutte le app con dipendenza su quel tag, verifica di ciascuna verde | sonnet |
| Z-03 | **Prova d'uso A-09** ripetuta sulla `v2.0.0`: due schermate per app rifatte da Sonnet e da un modello economico, misurate con `uso.py` | haiku |
| Z-04 | Matrice dei 17 assi rifatta da un revisore di un altro fornitore, col banco: per ogni asse «superato», «pari» o «indietro» e il numero | esterno, opus |
| Z-05 | Residui per il proprietario; `CLAUDE.md` delle app allineati | sonnet |

## Vincoli da rivedere (proposte al proprietario, nessuna blocca)

- **«Ogni componente nuovo lo crea Antigravity»**: giusto per l'aspetto di un componente mai visto, un freno per quelli portati da una
  scheda o avvolti da `gpui-base`, dove forma e stati sono già dati. Proposta: agy per il visivo nuovo, Claude per i porting; catture e
  tavola in ogni caso. Fino alla risposta vale la regola di oggi, e la quota di agy può fermare CP-02.
- **«Superare su ogni asse»**: vedi sopra, su maturità e browser il traguardo è la parità dichiarata.
- **Nessun invio a monte senza conferma**: sfocatura vera (gpui#374, un membro ha detto sì) e testo leggibile (gpui#224) si risolvono
  bene solo in GPUI. Un sì una volta sola per le correzioni a `zed-industries/gpui` varrebbe più di una fase.
- **Indice del catalogo ≤ 6.000 token**: è a 5.996. Con F7 non regge: proposta un indice di famiglie più indici per famiglia.
- **«0 pixel» nelle ondate di Athena**: allentato per le sole distanze, come già per Riftgate (`richieste/` di Athena, 2026-12-23).
- **Build solo sulla macchina di sviluppo**: con carico 16 su 4 core raddoppia i tempi; le voci pesanti usano il PC di casa.

## Residui per il proprietario

Ciò che le fasi chiuse lasciano a chi decide o a chi può provare su un dispositivo. Una riga si toglie quando è risolta.

**Da ricognizione (2026-12-19)** (nessuna blocca altro lavoro)

- **gpui-kit**: deciso il 2026-12-23, salto a 1.1.0 nella voce B-04 di F2.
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
- Un traguardo si dichiara raggiunto solo con la misura: nel banco per gli assi, sulle app per agenti e riuso; mai «dalla vetrina».
- Una voce che scopre un limite del renderer non si chiude con «non si può»: apre una voce con la strada proposta.
- Una misura che smentisce una riga di questo piano la corregge nella stessa voce.
- Fine del piano: ogni app con dipendenza gira su `v2.0.0` e i 17 assi hanno l'esito di Z-04.
