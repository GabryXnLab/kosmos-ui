# Audit dell'integrazione di Kosmos nelle app (2026-12-17)

Domanda del proprietario: Kosmos è integrato in modo efficiente nelle app (Riftgate, Athena, Iris, Atlas) e quando si
aggiorna la propagazione è facile? Kosmos deve essere la fonte di verità e aggiornarsi per primo, le app seguono.
Lavoro in sola lettura sui repo, misure prese oggi con `git`, `rg` e i `Cargo.lock`; le misure sugli agenti vengono da
`docs/analisi-2026-12-10/riuso-token.md` e `docs/MISURE.md` §Uso (non rimisurate dai transcript).

## Verdetto in breve

L'architettura **non è sbagliata alla radice**. Tre repo separati che dipendono da Kosmos per tag git, con `gpui-kit`
fissato a versione esatta, è la forma giusta per tre app con cadenze diverse e un mirror pubblico. Un workspace comune
o un monorepo costerebbero più di quanto rendono (vedi §7). Il bump meccanico è economico: 2 file, ~14 righe.

È fragile invece la **catena di propagazione**: non ha un proprietario per ogni app, gira solo quando gira
l'autopilota di Kosmos, e tre dati mostrano che oggi non si chiude:

1. **Iris è indietro di 166 commit** (rev `d646c3c` del 26/11, 21 giorni), fissata a una rev e non a un tag. Nessuno ha
   il compito di aggiornarla: la nota dell'autopilota autorizza solo Athena e Riftgate.
2. **Le correzioni chieste da Riftgate sono su main ma non rilasciate** (A-19, MasterDetail, dal 13/12). Le due richieste
   aperte dal 14/12 non hanno risposta, perché l'autopilota di Kosmos è fermo su `STATO: decisione`.
3. **2.519 righe di grafici e grafo di rete rifatte in Riftgate** (`ds/net`). La voce MIG-02 le ha chiuse come «manca in
   Kosmos», ma il vuoto non è mai diventato una richiesta a Kosmos: Kosmos non sa di doverle coprire.

## 1. Come le app dipendono da Kosmos

| App | Dove | Dipendenza | Rev risolta (`Cargo.lock`) | Distanza da `main` |
|---|---|---|---|---|
| Riftgate | `desktop-native/Cargo.toml:43` | `tag = "v2.0.0-alpha.17"` | `d810a49` | 29 commit (escluso `d8c1a04` di oggi) |
| Athena | `Cargo.toml:151` (workspace), `apps/athena-desktop` `kosmos.workspace = true` | `tag = "v2.0.0-alpha.17"` | `d810a49` | 29 commit |
| Iris | `desktop/Cargo.toml:14` (workspace di `desktop/`) | `rev = "d646c3c"` | `d646c3c` (26/11) | **166 commit, 21 giorni** |
| iris-ui | clone separato dello stesso repo di Iris, fermo al 13/12 | `rev = "d646c3c"` | come Iris | copia da togliere o da dichiarare |
| Atlas | nessuna dipendenza da Kosmos | — | — | la UI di Atlas sta in Riftgate (`screens/agents/atlas_tab.rs`, `NetGraph`) tramite `atlas-views`: corretto per la regola `riftgate → atlas` |

- Oggi sono in uso **due rev diverse** nelle app attive (alpha.17 e `d646c3c`). Contando anche le worktree vecchie di
  Athena e Riftgate in `.claude/worktrees/` ce ne sono **sette** (v1.4.0, alpha.4, alpha.10, alpha.16, alpha.17…): sono
  worktree abbandonate e pesano solo sul disco.
- Tutte usano `gpui-kit 0.11.0`, `gpui-component 0.11.0` e `gpui-pre 0.3.14`, e lo stesso toolchain `1.99.0` in tutti i
  repo: nessuna divergenza di tipi.
- **La versione del crate è ferma a `2.0.0-alpha.4`** (`Cargo.toml` del workspace), mentre i tag sono arrivati ad
  alpha.17. Ogni `Cargo.lock` dice `version = "2.0.0-alpha.4"` per alpha.17: il numero di versione non distingue nulla e
  la semver non può aiutare (né `cargo tree -d` né un futuro registro).
- Il `main` di Kosmos contiene già correzioni chieste dalle app e non rilasciate: A-19 (MasterDetail: albero allineato,
  select compatto, ricerca svuotabile; Pill, PageHeader, ListRow, NumberInput, Field, IconButton), A-09b (`Chart::height`,
  legende di `RadialBar`). Sono ferme dal 13/12.

## 2. Costo reale di un bump

Commit che cambiano la riga `kosmos = {…}` (`git log -G`):

| | Riftgate (desktop-native) | Athena | Iris |
|---|---|---|---|
| Bump in totale | 20 (dal 10/11) | 55 (dal 10/11) | 2 (26/11) |
| Bump v2 | 9 | 12 | 2 |
| Bump tipico | 2 file, 14-16 righe (`Cargo.toml` + `Cargo.lock`) | 2 file, 12 righe | — |
| Bump con rottura | alpha.2 (`gpui-kit` 0.11): 735+/896−; `de430d0`: 42 file | alpha.2: 18 file, 681+/976−; alpha.3: 13 file | alpha.7: 6 file, 9.413+ (adozione) |
| Ritardo tag → bump (v2, mediana / massimo) | 2,1 h / 23,4 h | 1,0 h / 9,5 h | — |
| Periodo più lungo su un tag superato | **10,8 giorni** (alpha.5, mentre uscivano alpha.6…10) | **5,2 giorni** (alpha.10 contro alpha.11…14) | **21 giorni e oggi ancora aperto** |
| Rossi introdotti da un bump | nessuno visibile nel log (le correzioni dopo i bump sono cricchetti `kosmos_guard`, 27/11) | nessuno visibile | — |

- **Quanto è costato un bump**: `Riftgate/scripts/agent/bump-kosmos.sh` (11/12) riporta **3 sessioni opus, ~22 $, per lo
  stesso bump rifatto da zero tre volte**. La build di verifica moriva con la sessione o superava i 10 minuti sotto il
  carico di Iris e della CI. Lo script corregge il caso, ma solo in Riftgate: Athena e Iris non hanno un equivalente.
- Il bump in sé è meccanico. Costano tre cose: la verifica (build più test di un'app GPUI, minuti di macchina
  condivisa), il fatto di dipendere da una sessione viva e i salti lunghi. Un salto di molti tag (Iris: 166 commit, con
  le rotture di alpha.11 RQ-01/02/04/05 sui letterali di struct) costa più della somma dei bump piccoli.
- **Guardie**: `kosmos::guard::Guard` gira come test in tutte e tre le app (`tests/kosmos_guard.rs`), con cricchetto per
  file e contrasto del tema. Funziona e protegge dalle regressioni di stile. Non protegge però la propagazione: nessuna
  guardia dice «sei indietro di N tag» o «il tag che usi non è l'ultimo».
- `docs/MIGRAZIONE-2.md` è buona: una riga per rottura, il «come» meccanico e i `sed` dove esistono. Manca una cosa sola:
  dice cosa rompe, ma non c'è un codemod eseguibile per versione (solo `perl`/`sed` scritti in prosa).
- `autopilota-nota.md` §APP: regole solide (lock, worktree, `--ff-only`, verifica verde, `cargo update -p kosmos`), ma
  l'elenco delle app è chiuso (Athena, Riftgate) e la regola «RILASCI: il rilascio comprende il bump di Athena e
  Riftgate» lascia fuori Iris per costruzione.

## 3. Canale delle richieste (`richieste/`)

16 richieste dal 24/11 (Riftgate 10, Athena 4, Iris 1, Atlas 1).

| Misura | Valore |
|---|---|
| Tempo alla risposta (commit di `## Risposta`), mediana | **~3 giorni** (estremi: 2 min, 8,7 giorni) |
| Risposte oltre 5 giorni | 6 su 14 (27/11-03/12: l'autopilota non girava, nessun tag fra alpha.10 del 27/11 e alpha.11 del 05/12) |
| Risposta sotto 5 h | 6 su 14 (dal 05/12, autopilota attivo) |
| Aperte oggi | 2 (Riftgate, 14/12: rifiniture di MasterDetail a colonne, MIG-03; testo che eredita, MIG-09), **3 giorni senza risposta** |
| Stato rimasto `risposta` con lavoro già rilasciato | 12 su 14 (solo le due del 13/12 sono `fatta`) |

- Il canale funziona quando l'autopilota di Kosmos gira e si ferma con lui. È il punto unico di guasto della
  propagazione: niente risposte, niente tag, niente bump.
- Lo stato dei file non è affidabile (12 `risposta` di fatto chiuse), quindi `grep '^stato: aperta'` non basta a sapere
  cosa manca davvero alle app.
- **Fuga dal canale**: la tabella «manca» di `Riftgate/handoff/kosmos-2/README.md:72-80` elenca 9 forme mancanti in
  `NetGraph`, `Chart`, `Sparkline` e `Timeline` (menu a cancello sul nodo, badge e glifi, particelle di flusso, grafo
  statico a posizioni date, grafici con buchi, barra di proporzioni con «—», timeline a corsie). Coprono 2.519 righe e
  non sono mai diventate una richiesta. MIG-02 è `passes: true` dopo aver tolto 108 righe su 2.633.

## 4. Stile e layout ancora fuori da Kosmos

Conteggi `rg` di oggi sulle viste (`src/` del crate desktop di ogni app, test esclusi solo dove lo fa la guardia):

| | Riftgate `desktop-native` | Athena `athena-desktop` | Iris `iris-desktop` |
|---|---|---|---|
| file / righe | 273 / 92.440 | 562 / 75.116 | 25 / 3.519 |
| `.gap(px(` | **878** | 2 (+556 `.gap_N`) | 0 |
| `.p*(px(` / `.p*_N` | 610 / 0 | 1 / 87 | 0 |
| `.bg(` | 280 | 40 | 0 |
| `.border_` | 465 | 54 | 0 |
| `.rounded` | 222 | 11 | 0 |
| `.text_xs/sm/lg/size` | 471 | 73 | 0 |
| `div()` | 2.417 | 992 | 0 |
| `rgb(`/`hsla(` | 10 | 9 | 0 |
| import diretti di `gpui_kit` | 622 | 390 | 5 |
| primitive `Row/Stack/Cluster/Inset::` | 2.111 | 322 | 65 |

Cricchetto di `kosmos_guard` (somma delle violazioni tollerate):

| App | Primo | Oggi | Andamento |
|---|---|---|---|
| Riftgate | 9.556 (27/11) | **5.451** (14/12) | −43%, scende a ogni ondata MIG |
| Athena | 2.382 (25/11) | **1.971** (30/11) | **fermo dal 30/11** |
| Iris | nessun file di cricchetto | tolleranza zero (solo catene ≤ righe/100) | pulita, è il modello |

- **Riftgate `.gap(px(N))`**: 878 siti e **il 92% cade sulla scala `Space`**, che ha i mezzi passi (2, 4, 6, 8, 10, 12,
  14, 16 → `s0_5…s4`). È un codemod a 0 pixel: `.gap(px(8.))` → `.gap(sp.s2)`. Restano fuori scala 11, 3, 7, 5 (68 siti,
  8%), che richiedono una decisione D5 con tavola. Gli stessi conti valgono per `.p*(px(` (610), non scomposti qui.
- **Quanto dovrebbe stare in Kosmos**: la regola «solo ciò che dipende dai dati resta nell'app» si applica bene ai
  numeri di Iris (0 stile a mano), meno ad Athena (stile quasi tutto su scala `gap_N`, cricchetto fermo) e poco a
  Riftgate (dove `.bg/.border/.rounded` sono ~970 superfici a mano: la MIG-09 «superfici» aperta e le due richieste di
  testo ereditato del 14/12).
- Gli import diretti di `gpui_kit` (622 + 390) dicono che il prelude non basta ancora alle viste (regola `renderer`: 450
  e 321 tollerati).

## 5. Duplicazioni e divergenze fra app

| Dove | Cosa | Righe | Equivalente in Kosmos |
|---|---|---|---|
| `Riftgate/desktop-native/src/ds/net/` (14 file) | grafo di forze interattivo (`graph_view.rs` 759, camera, nodi, archi con particelle), grafici a canvas (`traffic.rs` 333, `chart.rs`), timeline, badge | **2.519** | `NetGraph` (forze, trascinamento, pan, zoom, `NetMode::Fixed/Tiers`, `ring_tone`, `badge`), `AreaChart`, `LineChart`, `Timeline`, `ProgressRing`. In parte usati: `atlas_tab.rs` usa `NetGraph`, `dashboard/fleet.rs` usa `AreaChart`/`LineChart` |
| `Riftgate/desktop-native/src/ds/netkit.rs` | `state_badge`, `stat`, `ratio_bar`, `sparkline` come `fn -> Div` | ~110 | `Badge`, `Stat`, `ProgressBar`; `Sparkline` con buchi manca (è nella tabella «manca») |
| `Riftgate/desktop-native/src/ds/dialog.rs` | `dialog`, `dialog_sized`, `confirm_dialog` | ~120 | adattatori sopra `kosmos::dialog`/`confirm`: leciti se restano sottili |
| `Riftgate` `screens/hosts/server_status.rs:60` | `gauge` a mano | — | `Gauge` di Kosmos |
| `athena/apps/athena-desktop/src/shapes.rs` | pallino pieno per i canvas «perché il `dot` di Kosmos è un quadratino» | piccolo | attrito che doveva andare in Kosmos (regola 9 della nota) |

Il risultato è che Riftgate ha **due grafi di rete**: `NetGraph` di Kosmos per Atlante e `ds/net` proprio per mesh,
dashboard e hosts, con forze, camera e rotella diverse. È la divergenza più costosa: ogni miglioria al grafo va fatta due
volte, o non arriva in una delle due viste.

## 6. Efficienza per gli agenti

- **Skill `usa-kosmos`** (`~/repos/agent-skills/usa-kosmos`): 2,9 KB più 8,4 KB di riferimenti caricati a richiesta, sana
  come dimensione. Due punti la fanno lavorare contro la propagazione:
  - `riferimenti/regole.md:16` e `riferimenti/correggere-kosmos.md:24`: «dopo una correzione l'app passa a
    `rev = "<commit di main>"` fino al rilascio successivo». È esattamente come Iris è rimasta su `d646c3c`: nessun
    meccanismo riporta la rev al tag.
  - «Componente mancante si risolve subito in Kosmos» (dall'app) e il canale `richieste/` (l'app chiede, Kosmos
    risponde) sono due strade senza una regola che dica quando vale l'una e quando l'altra.
- **`scripts/api.sh` e catalogo**: `INDICE.md` a 5.998 token (generato, test `guardie`), `api.sh` usato 1 volta ogni 4
  `rg` (analisi 10/12). Buono.
- **Nomi inventati** (E0599/E0425 su nomi Kosmos, analisi 10/12): 34 blocchi in 5.777 comandi cargo, **5,9 ogni 1.000**
  (Athena 16, Riftgate 11, Iris 7), contro 42,6 il 23/11 (−86%). Non è zero: `w_full` 10 volte in una sessione Riftgate,
  `Trash2` 3 volte nonostante `non-esiste.md`. Da Iris un dato in più: l'app è 166 commit indietro, quindi gli agenti
  leggono `api.sh` di `main` ma compilano contro `d646c3c`. Le firme consultate e quelle compilate divergono per
  costruzione: è una fonte di E0599 che nessuna tabella di alias può chiudere.
- `MISURE.md` §Uso: Riftgate 05-13/12, 1.055 comandi cargo (92 falliti) in 62 sessioni e 476 $ relativi. Non è separabile
  quanto sia propagazione e quanto migrazione.

## 7. Proposte, ordinate per beneficio/costo

| # | Proposta | Costo stimato | Guadagno stimato |
|---|---|---|---|
| 1 | **Elenco dei consumatori + `scripts/rilascio-app.sh <tag>` in Kosmos**: un file `docs/CONSUMATORI.toml` (repo, percorso del `Cargo.toml`, comando di verifica, target, lock dell'autopilota) per Riftgate, Athena e **Iris**. Lo script generalizza `bump-kosmos.sh` di Riftgate: tag, `cargo update -p kosmos`, build e test staccati con log durevole in `~/.cache/kosmos-rilascio/<app>`, commit dedicato a esito verde, rispetto dei lock. Il rilascio REL-N lo lancia per tutti | ~1-2 h (sonnet), lo script esiste già al 70% | un bump diventa un comando senza sessione viva; nessun «22 $ per lo stesso bump»; Iris entra nel giro. Il ritardo massimo passa da giorni al giorno del rilascio |
| 2 | **Iris su alpha.17 (o sul prossimo tag) e nel §APP della nota**: passare da `rev` a `tag`, applicare le rotture di alpha.11 (`MIGRAZIONE-2.md`, letterali di struct) | 30-60 min più una build | firme di `api.sh` uguali a quelle compilate; 166 commit di correzioni arrivano a Iris; via una fonte di E0599 |
| 3 | **Versione del crate = tag**: `version` del workspace aggiornata al rilascio e un test in `guardie` che fallisce se l'ultimo tag `vX` ≠ `version` su un commit di rilascio | 15 min | `Cargo.lock` leggibili («chi è su cosa» con un `grep`), base per qualsiasi automazione futura |
| 4 | **Rilascio a treno**: tag quando `main` contiene correzioni di una richiesta e non c'è un tag da 48 h, anche se la fase non è chiusa (oggi A-19 attende dal 13/12) | regola nella nota, ~0 | le correzioni chieste arrivano in ≤ 2 giorni invece di attendere la fine fase o il riavvio dell'autopilota |
| 5 | **Ciclo di vita delle richieste**: campo `rilascio: vX` e stato `fatta` al tag; `session-brief.sh` di Kosmos elenca le richieste `aperta` e quelle `risposta` con il lavoro già su main; nelle app un controllo nel `verify` che rifiuta una riga «manca:» in un handoff senza il file di richiesta corrispondente | 1 h | stato affidabile (oggi 12/14 sbagliati); niente più vuoti chiusi nell'app come MIG-02 |
| 6 | **Richiesta unica per `ds/net` di Riftgate** (le 9 forme della tabella «manca») e piano per portare `NetGraph` a coprirle, poi MIG-02 bis | richiesta: 20 min; lavoro in Kosmos: una fase (opus per il disegno, sonnet per l'esecuzione) | −2.500 righe in Riftgate, un solo grafo di rete; le migliorie a `NetGraph` arrivano anche a Atlante, Athena (vault) e Iris |
| 7 | **Codemod `.gap(px(N))` e `.p*(px(N))` → `Space` in Riftgate** per i valori sulla scala (92% dei `gap`) con `regressione.sh --contro` a 0 pixel | 1-2 h (sonnet o deepseek, diff rivisto) | ~800-1.300 violazioni in meno nel cricchetto (−15/−25%); i valori fuori scala (68) alla decisione D5 |
| 8 | **Canarino: le app compilate contro `main` di Kosmos** prima del tag, con `scripts/collega.sh` in una worktree e `cargo check` di ciascuna, ogni notte (cron locale sulla macchina di build) o al merge in main | 1 h; carico: 3 `cargo check` a notte sulla macchina condivisa. **Su GitHub Actions** servono un token per i repo privati e minuti a pagamento oltre la quota: da decidere con il costo | una rottura si vede al commit che la introduce e non al bump; `MIGRAZIONE-2.md` si scrive dalla misura e non a posteriori |
| 9 | **Athena: riprendere il cricchetto** (fermo a 1.971 dal 30/11); 556 `.gap_N` sono già sulla scala e quindi meccanici | ondata MIG come in Riftgate | traguardo 4 di `PIANO.md` |
| 10 | **Pulizia**: `iris-ui` (clone fermo del repo `iris`) e le worktree con tag vecchi in Athena e Riftgate | 10 min, **distruttivo: va confermato** | meno disco, meno confusione per gli agenti che fanno `rg` in `~/repos` |

**Da non fare**: un workspace Cargo comune o un meta-crate che unisca app e Kosmos. Le app hanno target, toolchain
fissate, autopiloti e lock separati; Kosmos ha un mirror pubblico (`kosmos-ui`) che non deve vedere il codice delle app.
Un workspace unico renderebbe ogni cambio di Kosmos un cambio sincrono in tre repo e romperebbe l'isolamento delle
target, una lezione già pagata (disco da 22 GB a 0 il 10/11). Il problema non è il modo di dipendere ma il **chi e il
quando** del bump: le proposte 1-5 lo risolvono senza cambiare la forma. Anche un registro Cargo privato non serve oggi:
con tre consumatori un tag git più lo script di rilascio dà le stesse garanzie, senza un servizio in più da mantenere.

## Cosa non è verificato

- Nessuna build eseguita (macchina condivisa, sessione Opus in parallelo): «nessun rosso introdotto dai bump» viene dal
  log dei commit, non da una prova; non ho misurato il costo di portare Iris da `d646c3c` ad alpha.17.
- Le misure sugli agenti (E0599, `api.sh`, costi) sono del 10/12 e del 13/12, non rimisurate oggi dai transcript.
- I conteggi `rg` sono regex sul testo (vedi limiti in `analisi-2026-12-10/riuso-token.md`); il 92% della scala vale
  per `.gap(px(` ed è calcolato sui valori letterali, senza `regressione.sh`.
- Il costo in euro di un canarino su GitHub Actions non è stimato (dipende dal piano GitHub corrente).
