# Rimisura riuso e costo in token di Kosmos (2026-11-24)

Sola lettura, nessuna build. Base di confronto: `~/repos/kosmos/docs/analisi-2026-11-23/riuso.md` e `token.md`.
Script e dati grezzi: `/tmp/claude-1001/-home-ubuntu-repos-iris/e975a9f0-f4a5-4566-846e-656bb67072a2/scratchpad/t/` (`extract.py`, `an1-4.py`, `inv.py`, `inv2.py`, `ath.py`, `daily.py`; `turns.jsonl`, `results.jsonl`, `inv_*.json`).

**Premessa.** Athena e Riftgate sono ancora sul Kosmos v1.x: Athena sul tag `v1.10.2`, Riftgate sul `v0.20.0` (`desktop-native/Cargo.toml:43`). Nessuna app ha adottato la v2 (`v2.0.0-alpha.1`, tag del 23/11 alle 20:34); l'adozione è F4. Dal 23/11 le app non vengono toccate da F1 (Athena: 0 commit dopo il 23/11 19:04, Riftgate: 0). Quindi gli indicatori che leggono le app (catene, primitive, simboli usati) sono fermi per costruzione. Cambia solo cosa Athena ha scritto l'ultimo giorno e cosa Kosmos ha aggiunto.

---------------------------------------------------------------------

## Parte 1 — Riuso

### 1.1 Cifre già misurate oggi (non rifatte)

| Indicatore | Allora (23/11, base v2) | Oggi (24/11) |
|---|---|---|
| K/100, 09/11 .. oggi | 120 (150 solo Athena) | 133 (167 solo Athena) |
| K/100 sul solo 23-24/11 | n.d. | 229 (Kosmos +9.088, Athena +3.965, Riftgate 0) |
| Catene div ogni 100 righe di vista | 1308 (5,5) | 1308 (5,5) |
| Primitive Col/Stack/Cluster/Grid | 33 | 33 |
| `px` letterali in Kosmos (def. con utility) | 704 (base), 658 dopo il pilota | 268 |
| `on_click` senza focus / senza ruolo | 118 / 118 | 0 / 0 |
| Hover istantanei | 33 | 5 |
| Token del catalogo | 21.089 | 23.701 |

### 1.2 Simboli di Kosmos mai usati dalle app

Metodo cambiato rispetto a riuso.md §4, quindi i totali non sono identici. Prendo i `pub struct/enum/trait` di primo livello nelle otto famiglie (plot senza `net`), 328 tipi al tag `v1.10.2` (allora 329). Un tipo è «usato» solo se compare in un `use kosmos::...` o in un percorso `kosmos::…::Nome`, e poi se ne contano le occorrenze nel file che lo importa. Questo evita le collisioni di nome del conteggio precedente: per esempio Riftgate dà 42 tipi e non 96 con il conteggio grezzo. Un tipo è «morto» se non è usato da nessuna app e nessun altro file di Kosmos (src, esempi, test, CATALOGO) lo cita.

| Famiglia | Tipi (v1.10.2) | Usati da Athena | Usati da Riftgate | Da nessuna app |
|---|---|---|---|---|
| components | 124 | 82 | 26 | 35 |
| modules | 84 | 44 | 1 | 39 |
| plot | 49 | 12 | 1 | 37 |
| math_edit | 18 | 11 | 0 | 7 |
| panels | 19 | 7 | 2 | 12 |
| instruments | 11 | 7 | 0 | 4 |
| data | 13 | 6 | 7 | 5 |
| overlays | 10 | 7 | 5 | 2 |
| **Totale** | **328** | **176** | **42** (31 in comune) | **141 (43%)** |

| | Allora | Oggi |
|---|---|---|
| Tipi non usati da nessuna app | 139 su 329 (42%) | 141 su 328 (43%) al tag usato da Athena; 150 su 337 (45%) a `HEAD` |
| Morti del tutto | 5 | 5 (stessi: `CardFit`, `DonutData`, `RadialData`, `GaugeData`, `Armed`) |

- `HEAD` ha 9 tipi nuovi dalla v1.10.2, nessuno usato: `Word`, `ForcedState`, `Levels`, `Link`, `Markdown`, `PageSlot`, `Pagination`, `Spinner`, `Stepper`. Non è sorpresa: le app non hanno la v2.
- Moduli di schermata mai usati, invariato: `MasterDetail`, `CardGrid`, `SettingsForm`/`SettingRow`/`SettingValue`, `DataView`, `Switcher`, `Sidebar`, `Center`, `MetricRow`, `Coach`, `PanelPlacement`. Panels: `HoverCard`, `FloatingPanel`, `Tabs`, `Split`, `MenuTrigger`. Overlays: `CommandPalette`, `OverlayRoot`. Plot: 37 tipi su 49.
- I più usati da Athena oggi: Tone 426, IconName 386, Button 357, Pill 233, Card 219, Text 121, SectionHeader 115.

### 1.3 Doppioni locali nelle app

Rifatto sul checkout di Athena (identico al 23/11 pomeriggio): niente di nuovo, il codice dei doppioni non è cambiato.

| Voce | Allora | Oggi |
|---|---|---|
| Helper locali da 3 righe che replicano `TextTone` (`dim`, `note`, `help`, `small`…) | 10 helper in 9 file | 12 funzioni in 9 file (regex più larga, stesso insieme) |
| `.text_color(Kosmos::get(cx).palette()…)` inline | 35 | 35 (84 `text_color(` in tutto) |
| `legend()` doppia | `subject/map.rs:16`, `study/lesson_plan_view.rs:26` | invariato |
| `stack()` / `row()` locali (= `Col` / `Cluster`) | `profile/look.rs:18`, `study/sim_panel/view.rs:151` | invariato |
| `chip` locali | `sim_panel/view.rs:166`, `graph/view.rs:347,373` | invariato |
| Altro generico (`diagnostics`, `reorder`, `board.rs` 86, `layout.rs` 51) | stima ~250-450 righe | invariato; `vault/layout.rs:3` ripete «`ThreePane` non ha cassetti» |
| `gpui_component::` | 0 | 0 (nelle righe aggiunte: 0) |

Stima non rimisurata: resta ~250-450 righe di «generico ma locale» su ~66k.

### 1.4 Cosa Athena ha aggiunto dal 23/11 (66 commit, tutti del 23/11, ultimo 19:04)

`apps/athena-desktop/src` senza `backend/` e `strings/`, righe aggiunte non di test (diff `git log -p`): **3.965** (concorda con `kpi.py`). Lavoro: schermata Quaderno del vault (V-40..V-4B), grafo globale e locale, viste, albero, Cestino degli oggetti, collaudi (37 file nuovi, 30 in `screens/vault/`).

| Nelle righe aggiunte | Righe | Ogni 100 aggiunte | Base dell'intera vista |
|---|---|---|---|
| `div()`/`h_flex()`/`v_flex()` | 79 | 2,0 | 5,5 ogni 100 righe di vista |
| Stile a mano (`.px(`, `.gap*`, `.rounded*`, `.bg(`, …) | 62 | 1,6 | 3,8 |
| `px(<numero>)` | 11 (10 in `vault/views.rs`) | 0,3 | 0,8 |
| `Col/Stack/Cluster/Grid` | 0 | 0 | 33 usi totali |
| `gpui_component::` | 0 | 0 | 0 |
| Righe con `use kosmos::` | 29 | – | – |
| Simboli Kosmos nelle righe aggiunte (con collisioni) | 626, 72 distinti | – | – |

- Athena ha **usato Kosmos** nelle schermate nuove: `TreeView`, `NetGraph`, `ThreePane`, `EmptyState`, `Button`, `Pill`, `Card`, `Callout`, `SkeletonRows`, tabelle e menu (24 occorrenze di moduli e `NetGraph` in `screens/vault`). Le catene `div` a mano nel codice nuovo sono 2,0 ogni 100 righe: meno della metà della base. Non scende sotto 1.
- Il codice nuovo non ha usato le primitive di layout: erano nuove in v2 e non esistono nel v1.10.2.
- File del vault con più `div`/stile a mano: `object.rs` (8 catene, 10 righe di stile), `graph_global.rs` (8, 7), `header.rs` (7, 6), `views.rs` (6, 3 e 10 `px(`).
- Non c'è nessuna richiesta nuova a Kosmos dopo le 18:31: le ultime richieste di Athena sono i commit Kosmos `V-34`/`V-4A` (modi di `NetGraph`, margine di inquadratura). Dopo, la crescita di Kosmos è tutta F0/F1, guidata dal piano e non dalle app.

### 1.5 Tendenza per fase (§5 esteso)

Colonna Athena: righe UI aggiunte, come in riuso.md §5. Colonna Kosmos: `crates/kosmos/src` senza test (`kpi.py`).

| Fase | Athena + | Kosmos + | Kosmos per 100 Athena |
|---|---|---|---|
| A 09-11/11 adozione | 5.713 | 15.500 | 271 |
| B 12-16/11 | 12.613 | 19.981 | 158 |
| C 17-19/11 | 85 | 0 | – |
| D 20-21/11 grafici | 8.404 | 5.950 | 71 |
| E 22-23/11 vault (allora, misurata il 23/11) | 4.079 | 4.898 | 120 |
| E 22-23/11 (oggi, stesso periodo) | 4.079 | 6.660 | 163 |
| F **23/11** | 3.965 | 5.571 | 141 |
| G **24/11** | 0 | 3.517 | non definito (Athena 0) |
| 23-24/11 | 3.965 | 9.088 | 229 |

Il «120» di allora e il «163» di oggi per lo stesso periodo differiscono perché dopo la misura è arrivato altro lavoro Kosmos il 23/11 sera (F0, 5.279 righe dopo le 18:31).

Settimana del 23/11 (parziale), righe `crates/kosmos/src`:

| Settimana | Commit | feat / fix | Righe aggiunte | `.rs` nuovi (non test) | Tag |
|---|---|---|---|---|---|
| 09/11 | 235 | 129 / 90 | 35.481 | 194 | 48 |
| 16/11 | 24 | 18 / 3 | 7.039 | 47 | 9 |
| 23/11 (allora, 1 giorno parziale) | 7 | 4 / 2 | 3.809 | 23 | 3 |
| 23/11 (oggi, 2 giorni: 92 + 81 commit) | 173 | 28 / 23 | 9.088 | 48 (38) | 4 |

- Il rapporto `fix`/`feat` risale a 0,82 (era 0,17 e 0,5 nelle due settimane precedenti): F1 cambia componenti esistenti e le revisioni `agy-ui` ALTA producono correzioni.
- Dal 18:31 del 23/11: 159 commit, 25 non di documenti/handoff/merge. Sono le voci di F1 (P-01..P-14) e di F0 (S-xx).
- F1: 11 voci su 26 con `passes`.
- **La tendenza «Kosmos per riga di Athena» non scende.** Va 271, 158, 71, 120, 141, e poi diventa indefinita perché Athena è ferma. Il traguardo 4 (< 50) non è raggiunto da nessun periodo recente. L'unico periodo sotto 100 è la fase D.

### 1.6 Riftgate

Nessun commit in `desktop-native` dal 23/11, tag v0.20.0, `ds/net` non toccato. Cifre del 23/11 invariate (2.235 usi, 183 file, ~2.600 righe duplicate in `ds/net`).

Limiti della parte 1: regex su testo, non AST; i doppioni locali sono una lista di funzioni, non misura di equivalenza; il conteggio di simboli nelle righe aggiunte è gonfiato dalle collisioni di nome (`Text`, `Target`, `Side`, `Cell`, `Plot`, `Section`, `Command`); i «tipi» escludono le `pub fn` e le macro; «mai usato» vale per Athena e Riftgate soltanto.

---------------------------------------------------------------------

## Parte 2 — Costo in token

### 2.1 Metodo e perimetro

- Transcript con messaggi dal 23/11 00:00 (ora locale +01) a oggi 07:30 circa. Sessioni, subagenti, `message.id` contato una volta (massimo dei valori ripetuti), stessi prezzi relativi di token.md (opus 5/25, sonnet 3/15, haiku 1/5, fable 10/50 ipotizzato; scrittura cache ×1,25, lettura ×0,1). Il costo è relativo, non una fattura.
- **Le cartelle indicate non esistono tutte.** Non c'è nessuna `-home-ubuntu-repos-athena*`. I transcript di Athena stanno in `~/.claude/projects/-home-ubuntu-repos--new-project-*` (il vecchio nome del repo; token.md li dava come «Athena»). Ho preso `-home-ubuntu-repos-kosmos*` e `-new-project-*`.
- Validazione del metodo: sommando i giorni 09-23/11 con lo stesso script il costo Athena è **$2.414**, uguale al totale di token.md. Il confronto con la base è coerente.
- Athena: l'ultimo messaggio è del 23/11 19:05, quindi per Athena si ha **mezzo giorno** (6 sessioni) e nessun dato del 24/11. Kosmos: il primo transcript nella cartella Kosmos è del 23/11 18:31; prima di allora il lavoro Kosmos è dentro le sessioni di Athena (14 commit Kosmos, 3.809 righe, 3 tag v1.10.x). Quindi «Kosmos» e «Athena» sono attribuiti per cartella e non per lavoro.

### 2.2 Spesa

| Finestra | Sessioni | Turni | Output | Scrittura cache | Lettura cache | $ rel. |
|---|---|---|---|---|---|---|
| Kosmos 23/11 (dalle 18:31) | 12 | 1.348 | 1,13 M | 4,1 M | 111,9 M | 103 |
| Kosmos 24/11 (fino alle 06:17) | 7 | 1.773 | 1,02 M | 4,1 M | 146,4 M | 82 |
| **Kosmos totale** | 18* | 3.121 | **2,14 M** | **8,2 M** | **258 M** | **185** |
| **Athena 23/11** (fino alle 19:05) | 6 | 2.101 | **1,43 M** | **5,6 M** | **173 M** | **98** |
| Rapporto Kosmos / Athena | – | 1,5 | 1,5 | 1,5 | 1,5 | 1,9 |

*Sessioni uniche; una sessione a cavallo dei giorni conta in entrambe le righe. Token di input non in cache: <0,01 M ovunque.

Per giorno, la stessa serie di token.md (Athena + Kosmos): 11-12/11 $323, 13/11 $305, 14/11 $251, 15/11 $356, 16/11 $207, 20-22/11 $114, $202, $109. Il 23/11 è $97 (Athena) + $102 (Kosmos) = $199, il 24/11 $86 (Kosmos). Il totale dei due giorni, $285, è meno di un giorno medio del periodo di sviluppo di Athena ($165/giorno, 09-22/11).

| Ripartizione | Allora (09/11 → 23/11, Athena) | Oggi Kosmos | Oggi Athena |
|---|---|---|---|
| Lettura cache | 59% | 56% | 57% |
| Scrittura cache | 21% | 21% | 21% |
| Output | 20% | 23% | 22% |
| Turni con contesto >150k | 5.492 su ~58k (9%) | 309 su 3.121 (9,9%) | 158 su 2.101 (7,5%) |
| Quota di costo dei subagenti | n.d. | 63% (turni 1.057+1.504) | 85% |
| Modelli, $ | sonnet 1.798, opus 1.424, fable 393 | opus 70, sonnet 82, fable 31, haiku 3 | sonnet 82, opus 15, haiku 1 |

- Il profilo di costo non è cambiato: la lettura cache domina e il lavoro lo fanno i subagenti sonnet. In Kosmos il 24/11 è quasi tutto sonnet (1.440 turni, $59 su $82).
- **Costo per riga**: Kosmos $185 / 5.279 righe src (dalle 18:31) = $3,5 ogni 100 righe, ma include docs, test, catture; Athena $98 / 3.965 righe app = $2,5 ogni 100, o $1,3 contando anche le 3.809 righe Kosmos scritte da quelle sessioni. Combinato: $283 / 9.244 righe = **$3,1 ogni 100 righe**. Per confronto, token.md dava $4,4 (prima) e $6,5 (dopo) ogni 100 righe di app, o $2,7 includendo le righe Kosmos in tutto il periodo. Nessun miglioramento netto: è nello stesso intervallo, e il periodo non è omogeneo (F0/F1 produce poche righe per molto lavoro di collaudo).
- Per commit: Kosmos $1,16 (159 commit); Athena $1,48 (66 commit).

### 2.3 Errori di compilazione e API inventate

Comandi con `cargo` nel testo; codici dagli `error[E…]` dell'output. «API inventata» = E0599/E0425 con il nome di un'API che non esiste.

| | Allora Athena (09/11 → 23/11, 15 giorni) | Oggi Athena (23/11, mezzo giorno) | Oggi Kosmos 23/11 | Oggi Kosmos 24/11 |
|---|---|---|---|---|
| Comandi cargo | 4.628 (post, solo UI) | 423 | 301 | 450 |
| Falliti | 21% (1.287/6.244 su tutto) | 17,5% (74) | 7% (21) | 16% (72) |
| Comandi con errori di compilazione | 449 | 30 | 13 | 40 |
| E0599 / E0425 (blocchi) | 37 / 27 in 106 blocchi kosmos | 31 / 3 | 0 / 93 | 7 / 8 |
| Comandi con E0599/E0425 | 41 «con errore Kosmos nell'app» | 14 (14 blocchi citano kosmos) | 8 | 9 |
| E0061 | assente | 0 | 1 | 7 |

- Athena 23/11: 14 blocchi E0599/E0425 con «kosmos» in 4 sessioni, in mezza giornata. Il tasso allora era 4,3 blocchi/giorno (64 in 15 giorni). Quindi **non c'è miglioramento**: è il giorno più intenso (vault). Esempi di API inventate: `kosmos::IconName::Trash2` (3), `gpui_kit::Text::caption` e `overline` (confusione fra il `Text` di gpui_kit e quello di Kosmos), `InputBaseState::focus_handle`. Gli altri (`Id::new`, `Arc<SqliteStore>::vault`) sono API di Athena.
- Kosmos 23/11: 27+3 dei 40 blocchi sono `cannot find value sp` e 8 `mix`, cioè la migrazione alla scala di spaziatura (P-02) e non API inventate. Kosmos 24/11: 15 blocchi; inventate vere: `on_hover` su `gpui_kit::Div`, `dropdown_menu` su `MenuTrigger`, `TransitionId` (circa 4-5).
- I conteggi «con errore» di Kosmos non sono confrontabili con la base: allora Kosmos non aveva una cartella propria e gli errori stavano dentro le sessioni di Athena.

### 2.4 Letture e `rg` esplorativi

Allora token.md dava 2.847 letture di Kosmos (3,4 M token, ~$57, 2% di $2.414) e 5.599 `rg`/`grep` con «kosmos» in 15 giorni (373 al giorno, 2,3 per dollaro). Qui conto comandi Bash con «kosmos» o «CATALOGO» nel comando; token = caratteri dell'output / 3,5.

| | Allora (15 giorni) | Oggi Athena (23/11, mezzo giorno) | Oggi Kosmos (dalle 18:31 del 23/11) |
|---|---|---|---|
| `rg`/`grep` su sorgenti di Kosmos | 1.142 (+226 sul catalogo) | **283** (+23 sul catalogo) | 440 (23/11: 176, 24/11: 264) + 68 sul catalogo |
| `sed`/`cat`/`head` su sorgenti | 1.005 (+190 sul catalogo) | **100** | 157 (+34 sul catalogo) |
| Token degli output | 2,35 M sorgenti + 0,71 M catalogo | 0,29 M sorgenti + 0,04 M catalogo (12% e 6% della base in mezza giornata) | 0,54 M sorgenti + 0,09 M catalogo |
| Per giorno | 157k token/giorno, 144 letture/giorno | 329k token/giorno, 406 comandi/giorno | – |
| Per dollaro | 1.408 token/$, 2,3 `rg`/$ | **3.360 token/$, 3,1 `rg`/$** | – |
| `scripts/api.sh` (Kosmos) | non esisteva | **0** | 16 (11 + 5) |

- **Nessuna riduzione: la lettura di Kosmos da Athena è più intensa per dollaro** (3,1 `rg`/$ contro 2,3; 3.360 token/$ contro 1.408). Una parte è la collisione del filtro (comandi che citano Kosmos per altro), una parte è la giornata dedicata a NetGraph/ThreePane.
- `scripts/api.sh` di Kosmos, introdotto per sostituire gli `rg` esplorativi, **non è usato da nessuna sessione Athena** (0 chiamate): `athena/CLAUDE.md:32` cita un `scripts/agent/api.sh` diverso, e non risulta citato nella skill `usa-kosmos`. In Kosmos stesso: 16 chiamate contro 906 `rg`. Il comando esiste ma non entra nell'abitudine.
- Gli `rg` dentro Kosmos sono sviluppo del proprio codice e non vanno letti come «riscoperta».
- Il catalogo è cresciuto da 21.089 a 23.701 token; le letture a fette del catalogo in Athena sono 23 comandi `rg` (non misurato il numero di `Read`).

### 2.5 Catture, revisioni, tag, bump

| | Allora (09/11 → 23/11) | Oggi Athena (23/11) | Oggi Kosmos (23/11 sera + 24/11) |
|---|---|---|---|
| `scatta.sh` | 640 | 11 | 128 (50 + 78) |
| `fedelta.py` | 119 | 8 | 55 (24 + 31) |
| `agy-ui` | 206 | 9 | 66 (20 + 46) |
| `regressione.sh` (nuovo, S-04) | – | 0 | **182** (55 + 127) |
| `kpi.py` | – | 0 | 63 |
| Catture + revisioni totali | 965 | 28 | 431 (con regressione) |
| `git tag` nei transcript | 137 | 7 | 10 (tutti il 23/11; **0 il 24/11**) |
| Tag creati / bump in Athena | 60 tag, 43 bump | v1.10.0, v1.10.1, v1.10.2 | `v2.0.0-alpha.1` (23/11 20:34), nessun bump |
| Latenza tag → bump | mediana 8 min, p90 35 | 8 min (v1.10.0), 9 min (v1.10.2) | – |

- Il 24/11 non ci sono rilasci: F1 lavora senza tag (coerente con «un rilascio per fase»). Prima del 23/11 si arrivava a 3 tag in una mattinata.
- `regressione.sh` pesa più delle catture a mano (182 contro 128 `scatta.sh`): cattura e confronto automatici sono già la norma in Kosmos, `fedelta.py` e `agy-ui` calano per cattura. Il «a occhio» non è misurabile dai transcript.
- Opus e fable su turni solo cargo e catture: Kosmos 292 turni, $29 (16% del suo costo); Athena 14 turni, $1. Nel confronto, token.md dava $45 su $2.414 (1,9%). Sono le sessioni autopilota F1 su `opus`: il costo meccanico sull'orchestratore è **peggiorato di circa otto volte in quota (16% contro 1,9%)**.

Non misurato: subagenti senza esito (66 allora, $87; qui non conservo l'id del file subagente); token per ciclo bump; righe Kosmos per voce; costo dell'orchestratore per voce.

Limiti della parte 2: costi relativi con fable a 10/50 ipotizzato; la differenza fra il massimo e l'ultimo valore dei messaggi ripetuti sposta il costo di ±5% (Kosmos 23/11 $103 contro $102 con un'altra regola di dedupe, 24/11 $82 contro $86); Athena ha solo mezza giornata; il confronto con token.md usa periodi di tipo diverso (allora sviluppo UI, oggi collaudo vault e F0/F1); i comandi con `cargo` nel testo includono `cargo clippy` e `cargo test`; il filtro «kosmos nel comando» include comandi che citano la cartella per altro.

---------------------------------------------------------------------

## Parte 3 — Verso i traguardi 3, 4, 5 di `docs/PIANO.md`

| Traguardo | Soglia | Allora | Oggi | Verso? |
|---|---|---|---|---|
| **3 Agenti**: indice del catalogo | ≤ 6.000 token, generato | 21.089 (intero) | 23.701 (intero), `CATALOGO-INDICE.md` non esiste | **No**: +12%, F3 non iniziata |
| 3: prova d'uso (Oggi dal mockup) | ≤ 10 chiamate, 0 errori da API inesistente, 0 righe di stile a mano | 16 chiamate, 6 errori (K-16) | non rifatta; in Athena 14 blocchi E0599/E0425 in mezza giornata, 3 volte `IconName::Trash2` | **Non misurato**; i dati indiretti non migliorano |
| 3: scoperta senza `rg` | – | 5.599 `rg` in 15 giorni | 3,1 `rg`/$, `api.sh` 0 usi in Athena | **No** |
| **4 Riuso**: catene ogni 100 righe di vista | < 1 | 5,5 | 5,5 (fermo: tag v1.10.2); codice nuovo di Athena 2,0 ogni 100 righe aggiunte | **Fermo**; solo il codice nuovo è più pulito |
| 4: K/100 | < 50 e stabile | 120 (150) | 133 (167), il 23/11 141, il 24/11 indefinito | **No, sale**: il traguardo si legge dopo F4 con le app sul v2 |
| **5 Ciclo**: build calda di una pagina | < 3 s | 3,1 s (`pagina.sh`) | non rimisurata, nessuna build qui | **Quasi, non provato** |
| 5: un rilascio per fase | 1 per fase | 3 tag in un giorno (v1.10.x) | F0: 1 (`alpha.1`), il 24/11: 0 tag | **Sì** |
| 5: catture a occhio | meno possibile | 965 catture, 1 confronto automatico | `regressione.sh` 182 usi, il confronto automatico è lo strumento più usato | **Sì (indiretto)** |

Giudizio sintetico:
- **3**: nessuna tendenza verso l'obiettivo, ed è atteso: le voci F3 (indice generato, prova d'uso) non sono iniziate. L'unico segnale in positivo è lo strumento `api.sh` in Kosmos, ma le sessioni di Athena non lo conoscono (0 usi) e continuano a esplorare i sorgenti con `rg`. Conviene farlo citare dal `CLAUDE.md` di Athena e dalla skill `usa-kosmos`; è una modifica fuori dal perimetro di questa misura e non l'ho fatta.
- **4**: gli indicatori delle app sono fermi perché le app sono sul v1.10.2 e non toccate. La parte che misura l'adozione (catene, primitive, K/100) si potrà leggere solo dopo F4. Dati da usare oggi: nel codice nuovo di Athena le catene a mano sono 2,0 ogni 100 righe aggiunte e lo stile a mano 1,6, ma le primitive di layout non possono essere usate. Il K/100 sale per costruzione perché Kosmos lavora da solo (F0/F1).
- **5**: l'unico traguardo che si muove nella direzione giusta (rilascio per fase, regressione automatica), con il 3,1 s di `pagina.sh` ancora sopra la soglia di 0,1 s e non rimisurato oggi.

## Cosa non è verificato

- Nessuna build o cattura rieseguita: tutte le cifre di `kpi.py` sono quelle che hai dato; il 3,1 s di `pagina.sh` è del 23/11.
- Il periodo di costo Athena è mezza giornata (23/11 fino alle 19:05). Un confronto di tendenza sul costo non è possibile con un solo mezzo giorno di Athena.
- Il confronto «usato/non usato» tra v1.10.2 e `HEAD` si basa sugli `use kosmos::` di Athena e Riftgate al loro commit corrente; non copre `prelude::*`.
