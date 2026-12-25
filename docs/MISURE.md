# Misure di Kosmos

## K4b — un esecutore economico costruisce una schermata da un brief (2026-11-09)

Brief di 11 righe (schermata «Esami»: AppShell con due sezioni e palette, Page con eyebrow/sottotitolo/azione, tre
`MetricTile`, griglia di card con `ProgressRing` colorato e bottone, stato vuoto), unica indicazione di metodo:
leggere la skill globale `usa-kosmos` (→ `docs/CATALOGO.md`, `docs/ricette/`). Nessuna correzione dell'orchestratore.

| Esecutore | Esito | Turni / chiamate | Tempo | Costo | Righe | Scarti visivi |
|---|---|---|---|---|---|---|
| DeepSeek V4.1 Flash (`ds lavora`, effort high) | build, clippy, `style_guard` verdi; fumo athena e mono chiaro | 57 turni | 185 s | ~0,05 $ | 174 | nessuno grave |
| Sonnet (`implementatore`) | build verde al primo tentativo, clippy e `style_guard` verdi | 8 chiamate | 55 s | — | 115 (schermata ~55) | nessuno grave |

Screenshot: `docs/screenshots/k4b/prova-esame-{deepseek,sonnet}.png`. Le due schermate sono quasi uguali e coerenti
con l'anteprima: la libreria e la documentazione bastano, il criterio di K4b è raggiunto.

Difetti della libreria emersi (si corregge la libreria, non il brief):
- `MetricTile` scrive `11.50` (due decimali, punto): serve formattazione italiana (virgola, decimali minimi).
- Tre `MetricTile` in riga non riempiono la larghezza della pagina: manca una riga di metriche (o `CardGrid` per tile).
- Non documentati: unità vuota di `MetricTile`, id composti `("ripassa", i)` dei bottoni in lista, come collegare
  `search_hint`/ricerca di `AppShell` a un'azione propria.
- Incoerenze d'API: decise il 2026-11-10.
  - Id: foglia = `impl Into<ElementId>`; composto che deriva gli id dei figli, o chiave di dato restituita alle closure = `impl Into<SharedString>`.
  - Closure: `on_click` come GPUI; `on_select(chiave, ..)` con `usize` (posizionali) o `&SharedString` (a chiave); azioni senza evento `Fn(&mut Window, &mut App)`.
  - `action`: `Workbench::command`/`WorkbenchEvent::Command`; `action(elemento)` resta «elemento d'azione» in Page/AppShell/stati/SectionHeader.
  - Builder o entità: senza stato proprio builder (in `render`), con stato entità (`cx.new` una volta, `set_*`); dichiarato nel catalogo.
  - Stati: `DataState` eliminato, `DataView::set_state` prende `PageState`.
  - Font: `kosmos::register_fonts(cx)` (Geist incorporato), avvio = `gpui_kit::init`, `register_fonts`, `install`.

## M-01 — cattura di una schermata con un comando (2026-11-11, ui-v2 di Athena)

`scripts/scatta.sh` su build-server (16 core, lavapipe), 1440×900, frame stabile = due catture uguali a 400 ms:

| Cosa | Build | Cattura | Totale |
|---|---|---|---|
| `anteprima KOSMOS_SCREEN=oggi`, build fredda dell'esempio | 341 s | 6,9 s | 348 s |
| stesso, build calda (con `touch` dell'esempio) | 5,9 s | 2,4 s | **8,3 s** |
| `--app ~/repos/athena:athena-desktop ATHENA_DEV_DEMO=1`, dopo un cambio in `shell.rs` | 30,2 s | 1,9 s | 32,1 s |
| stesso, build calda, `ATHENA_DEV_SCREEN=subjects --chiaro` | 1,6 s | 1,9 s | **3,4 s** |

Obiettivo < 20 s a build calda: raggiunto. Il cursore non compare (`Xvfb -nocursor` e `x11grab -draw_mouse 0`).

## M-03 — tavola di fedeltà mockup | GPUI | differenze (2026-11-11, ui-v2 di Athena)

`scripts/fedelta.py docs/anteprima.html#oggi cattura.png -o tavola.png [--chiaro] [--soglia 0.2]`: Chromium headless rende
la sola finestra `.win` del mockup a tutto schermo (1440×900, senza barra di presentazione né scala 1360×860), tema
con `data-theme`, schermata con l'ancora; poi compone mockup | cattura | differenze (rosso = distanza YIQ/pixelmatch > soglia).

| Schermata | Pixel diversi (soglia 0,2) | Tempo dello strumento |
|---|---|---|
| `anteprima` Oggi, scuro (`docs/fedelta/anteprima/oggi-scuro.png`) | 8,10 % | 14,5 s (Chromium a freddo), 7,6 s a caldo |
| `anteprima` Oggi, chiaro (`oggi-chiaro.png`) | 8,04 % | 2,6 s |

Letti a occhio, mockup e cattura sono la stessa schermata, tema e scala; il residuo è reale (margini e spaziature della
GPUI più larghi, barra del titolo senza stato di sincronizzazione/avatar, testo con antialiasing diverso: nella mappa le
righe di testo si doppiano per lo scarto di pochi pixel). Il numero è un indizio, non un verdetto.
Note: Chromium è uno snap, scrive solo sotto `$HOME` (lo script usa una cartella temporanea lì); il mockup scarica
font e icone dal CDN (serve la rete); `[hidden]` è forzato perché la palette `.scrim` del mockup altrimenti resta visibile.

## M-02 — ciclo veloce: token a caldo e galleria (2026-11-11, ui-v2 di Athena)

**Token** (`KOSMOS_TOKENS=<file.toml>`, polling 500 ms): tempo fra la scrittura del file e il log
`[kosmos] token ricaricati in X ms` (= ora del log − mtime del file, 3 modifiche con `sed -i` su `galleria`, Xvfb):
**173, 216, 494 ms** (tetto teorico: 500 ms di polling + lettura). Obiettivo < 2 s: raggiunto. Il log è emesso
quando il tema è sostituito e `refresh_windows` chiamato, non al pixel dipinto (un frame in più, ~16 ms): il pixel non è stato misurato.

**Codice** (`touch` dell'esempio, build incrementale con target calda, poi `scripts/scatta.sh`):

| Esempio | `cargo build` dopo `touch` | build + cattura (`scatta.sh`, 2ª prova) |
|---|---|---|
| `vetrina KOSMOS_PAGE=8` | 5,3 s | 9,3 s |
| `galleria KOSMOS_PAGE=elementi` | 5,2 s | 8,2 s |

La galleria **non compila meno**: include con `#[path]` tutte le pagine della vetrina (`examples/vetrina/pagine.rs`) perché
la pagina si sceglie a runtime, e il tempo è dominato da codegen e link del crate dell'esempio. Il suo vantaggio è altro:
apre la pagina a finestra piena, senza rail, per nome. Per compilare meno servirebbe una pagina per esempio (non fatto).
La prima prova (10,5 s di build) includeva la ricompilazione del crate `kosmos` dopo la modifica di `dev_tokens.rs`.

## S-07 — ciclo di compilazione corto della vetrina (2026-11-23)

`touch examples/vetrina/campi.rs` + `cargo build --example vetrina`, 3 prove, build-server a load ~2-4, mediana (muro; user+sys).
Base 15d19c9: **10,7 s** (19 + 7 s CPU; il 5,3 s di M-02 era a macchina scarica).

Scomposizione (rustc diretto): compilazione dell'esempio ~7 s (65 CGU, DWARF livello 2), link ~2,7 s per ~950 MB di binario
(i DWARF di gpui e delle dipendenze); un esempio da 93 righe (`guscio`) costa già 4-4,5 s, quindi il link è il pavimento.
Linker: già lld (`gx-cc-lld`), `--threads`, `-O0`, `--no-gc-sections` non cambiano (±0,1 s).

| Meccanismo | Esempio | Muro | CPU |
|---|---|---|---|
| base | `vetrina` | 10,7 s | 26 s |
| `[profile.dev.package.kosmos] debug = 0, strip = "debuginfo"` (Cargo.toml) | `vetrina` | **6,1 s** | 12 s |
| come sopra + `scripts/pagina.sh campi` (una pagina per esempio) | `pagina` | **3,1 s** (3,0-3,2) | 6 s |

Il `strip` toglie il DWARF dall'eseguibile finale (dimezza la scrittura del link); `debug = 0` evita di generarlo. Valgono solo
per il pacchetto kosmos (esempi e test): le dipendenze non si ricompilano e le app che usano kosmos non li ereditano.
Perdita: niente righe nei backtrace né gdb sugli esempi; ripristino con
`CARGO_PROFILE_DEV_PACKAGE_KOSMOS_DEBUG=2 CARGO_PROFILE_DEV_PACKAGE_KOSMOS_STRIP=none`.
`scripts/pagina.sh <modulo|titolo>` genera `examples/pagina.rs` (ignorato da git) con la sola pagina e i moduli da cui dipende
(`super::`): ~0,7 s di compilazione + ~1,9 s di link + ~0,5 s di cargo. **Obiettivo < 3 s mancato di ~0,1 s**: il resto è il
link di gpui con i suoi DWARF, che non si abbassa senza ricompilare le dipendenze. `scatta.sh pagina` e
`regressione.sh --pagine 0,22 --tema scuro --larghezza 1280` funzionano (esito 0, nessuna differenza dalla baseline).

## K-06 — grafici ad aree e a linee: costo per fotogramma (2026-11-12)

`cargo run --example misura_grafici` (build **debug**, build-server carico: i tempi assoluti sono alti, il rapporto è indicativo).
1e4 punti su 800 px, un'area e la sua linea. Prima = ciò che farebbe un disegno ingenuo a ogni fotogramma (decimazione, mappatura in
pixel, tessellazione di linea e area); dopo = quello che fa `AreaChart` (clone dei path in cache, ricostruiti solo se cambiano dati,
serie visibili o dimensioni).

| | per fotogramma |
|---|---|
| costruzione dei path (prima) | 29,0 ms |
| clone dalla cache (dopo) | 0,84 ms (35x) |

Resta un'allocazione per path per fotogramma: `Window::paint_path` prende il path per valore e lo scala in una copia. Non mancano
misure in release né del tempo di paint reale (serve una finestra): da fare su desktop-pc.

## K-08 — BandChart, Sparkline, CalendarHeatmap (2026-11-12)

`cargo run -j 4 --example misura_grafici` (build **debug**, build-server carico: tempi assoluti alti, il rapporto è indicativo). Il paint vero
richiede una finestra: si misura la parte pura che il fotogramma ripete o clona. Le allocazioni le conta un allocatore globale.

| | misura |
|---|---|
| `BandChart`, 1e5 punti su 800 px: costruzione di banda e linea (solo al cambio di dati, serie visibili o dimensioni) | 19,9 ms, 327 alloc |
| `BandChart`: clone dei path in cache (per fotogramma) | 0,55 ms, 4 alloc |
| `Sparkline`, 1e5 punti su 200 px: `reduce` a ogni fotogramma | 2,6 ms, 1 alloc (un `Vec`) |
| `CalendarHeatmap`, 5 anni (1826 giorni, 262 colonne): costruzione delle celle (solo al cambio) | 1,0 ms |
| `CalendarHeatmap`: scorrere le celle per fotogramma | 0,032 ms, 0 alloc |

`Sparkline` è senza stato: `reduce` gira a ogni fotogramma ed è una scansione lineare, quindi il costo cresce con **n** e non con la larghezza
(solo l'uscita è limitata a 2 punti per colonna). Le allocazioni non crescono con n: un `Vec` di `reduce` (capacità 2·larghezza) più il `run` e i
`PathBuilder` del disegno, tutti proporzionali alla larghezza e inevitabili (`paint_path` prende il path per valore). Non corretto: un buffer riusato
non toglie la scansione, e per farlo servirebbe una cache con stato (`Entity`), che cambia l'API di un componente usato in ogni tile; con le
serie tipiche (decine di punti) il costo è trascurabile. Chi ha serie da 1e5 punti le riduce a monte o usa `AreaChart`/`BandChart`, che tengono i path in cache.
Non misurato: tempo di paint reale e release (da fare su desktop-pc).

## K-05 — Movimento (2026-11-12)

`KOSMOS_FRAME_STATS=1 KOSMOS_MOTION_LOOP=1 KOSMOS_PAGE=19 KOSMOS_SMOKE_SECS=8 cargo run -j 4 --example vetrina` su Xvfb + lavapipe, build **debug**,
build-server carico. Il contatore (`examples/vetrina/frame_timer.rs`) somma il tempo CPU di request_layout (render della pagina) + prepaint + paint
del contenuto; non comprende la rasterizzazione della GPU. Scartati i primi 5 fotogrammi.

| | misura |
|---|---|
| pagina Movimento, cascata di 8 card + 3 conteggi + molle in ripetizione ogni 1,5 s: 58 fotogrammi | media 8,19 ms, p95 9,25 ms, max 10,84 ms, 39 oltre 8 ms |
| stessa pagina con `KOSMOS_REDUCED_MOTION=1` | 2 fotogrammi in 4 s: nessun fotogramma richiesto (niente animazioni) |
| pagina Grafici | solo 4 fotogrammi (l'ingresso dura 420 ms): troppo pochi per una statistica |

**Release** (2026-11-12, stesso comando con `--release` e `KOSMOS_PAGE=<nome>`, Xvfb + lavapipe, load ~12 su 16 core; l'indice 19 dopo il merge di K-15 non è più Movimento, da qui i «2 fotogrammi» con `KOSMOS_PAGE=19`):

| | misura |
|---|---|
| Movimento, 2 corse | 164 fotogrammi, media 1,27 / 1,30 ms, p95 1,32 / 1,39 ms, max 1,37 / 2,47 ms, **0 oltre 8 ms** |
| Grafici (con `KOSMOS_MOTION_LOOP=1`) | 164 fotogrammi, media 1,27 ms, max 1,37 ms, 0 oltre 8 ms |
| Calendario | 102 fotogrammi, media 1,27 ms, max 1,38 ms, 0 oltre 8 ms |

Il criterio di K-05 è quindi soddisfatto in release; i numeri debug sotto restano come confronto.

**P-07** (2026-11-24, release, Xvfb + lavapipe, load ~8, stesso comando con `KOSMOS_PAGE=Movimento`; la pagina da K-05 ha più contenuto, quindi la base si rimisura sullo stesso comando): main (8a4cf76) 165 fotogrammi, media 2,00 / 1,96 ms, p95 2,17 / 2,16 ms; con P-07 (manopola dello Switch animata, ombra della card cliccabile, Switch aggiunto alla pagina) 166 / 167 fotogrammi, media 1,95 / 1,93 ms, p95 2,19 / 2,12 ms, 0 oltre 8 ms: non peggiore. Il 1,27 ms di K-05 non è più il confronto giusto (pagina cresciuta, macchina diversa).

In debug il criterio non era dimostrato: in debug la pagina Movimento (una pagina intera di Button, Pill, card e tile ridisegnata a ogni
fotogramma) sta intorno a 8 ms; il release non è stato misurato (la build release di gpui non sta nel disco di build-server, come per le altre misure).
A riposo non si chiedono fotogrammi (prova: i 2 fotogrammi del movimento ridotto). Le funzioni pure (`spring`, `enter_progress`, `count_at`) sono
poche operazioni in virgola mobile per elemento, senza allocazioni; non misurate a parte.

## K-16 — Prova d'uso: Oggi dal mockup (2026-11-12)

Un implementatore sonnet senza contesto, con un brief di 5 righe (skill `usa-kosmos`, `CATALOGO.md`, `CANONE.md`, mockup
`docs/mockup/athena-v2/oggi.html`), ha scritto `examples/galleria_oggi.rs` (commit 2145947): ~3 min e 16 chiamate in tutto, **1 compilazione
fallita** (6 errori di tipo, corretti al giro dopo), nessuno stile scritto a mano. Riprodotti: guscio con rail, hero con doppio anello e
«Riprendi», 4 KPI, padronanza nel tempo, heatmap 6 mesi, studio per giorno, copertura, ripassi 14 giorni, preparazione all'esame con
banda, briefing, colonna laterale. Attriti dell'API (cosa correggere nel catalogo o nei tipi):

| attrito | stato |
|---|---|
| `BarChart::highlight` prende l'indice, il catalogo diceva `highlight(cat)` | catalogo corretto |
| `CalendarHeatmap::days` vuole `(i32, u32, u32)`, `CalDate` ha `u8` per mese e giorno | chiuso: `days` e `range` prendono tuple o `CalDate` |
| `Button::new((id, 0usize), ..)`: il tipo dell'indice si legge solo a parole | aperto |
| `Timeline::empty(.., None)` chiede `None::<Button>` | chiuso: `empty(titolo)` e `empty_action(titolo, Button)` |

Componenti mancanti segnalati: riga di avanzamento (titolo, sottotitolo, barra), barra con più segni (oggi/prevista/obiettivo), bottone del
tema e avatar nella title bar di `AppShell`; il briefing a 7 colonne (Timeline è a colonna). Non provato a schermo.

### Variante senza canone (2026-11-12)

Stesso compito (Oggi dal mockup) a un implementatore sonnet a cui è stato vietato di leggere `CANONE.md` (ramo `prova-senza-canone`, commit
7301b19, su kosmos 14aa02f, quindi con le correzioni della seconda revisione che la variante con canone non aveva): 11 chiamate, ~3 min,
**1 compilazione fallita** (4 errori: `Button::new((id, 0usize))` ×3 e un tipo in `Bars::new`). Catture a 1280 px in
`catture/collaudo-k16-r3/prova/{con,senza}-canone.png`: tutti i blocchi in entrambe, impaginazione 8+4 in entrambe; senza canone la title bar
ha indietro/avanti, tema e avatar e l'hero ha l'anello grande senza collisioni (preso da `vetrina/dashboard.rs`), con canone c'è la timeline
del piano a schede. **Esito: il canone non ha cambiato né gli errori di compilazione né la completezza.** Il confronto è sporcato dalla
versione diversa della libreria; conta come primo dei tre casi della regola di rimozione del canone. Attriti nuovi: `DashSection` prende
`AnyElement` (molte `.into_any_element()`), il catalogo non elenca le `IconName` esistenti, componenti mancanti già noti (riga letto/atteso,
barra d'esame con obiettivo, filtro a pillole della timeline).

## NetGraph — disposizione a forze (V-32 di Athena, 2026-11-22)

Comando: `cargo test -p kosmos --release --lib net_timing -- --ignored --nocapture` (grafo di prova del test: albero più
archi trasversali, 3 archi per nodo, 8 gruppi, raggi 6-14 px). Macchina: build-server (aarch64, 16 core, load ~3-5 con
altre worktree attive). Un passo = Barnes-Hut (θ = 0,9, quadtree per codice di Morton, foglie da 8, riquadri stretti)
con la collisione nella stessa discesa, più molle, gravità e ancore; «incrementale» comprende la costruzione e la
separazione finale delle sovrapposizioni.

| Misura (release) | 1 000 / 3 000 | 2 000 / 6 000 | budget 2k (FASE-3 §3) | 10 000 / 30 000 | budget 10k |
|---|---|---|---|---|---|
| un passo | 0,88 ms | 2,0 ms | ≤ 0,8 ms | 12,5 ms | ≤ 6 ms |
| a freddo (300 passi) | 277 ms | 613 ms | ≤ 250 ms | 4,5 s | fuori dal thread UI |
| incrementale (30 passi) | 28 ms | 62 ms | ≤ 25 ms | 470 ms | ≤ 180 ms |

**Fuori budget di ~2,5× a 2k e ~2× a 10k.** Prima/dopo del percorso caldo (stessa macchina): quadtree a inserimento con
foglie da un corpo e collisione in una seconda discesa = 3,06 ms a passo su 2k (20,4 ms su 10k); con l'albero per
Morton, foglie da 8 e collisione nella stessa discesa = 2,15 ms (12,9 ms); interazione della foglia in un solo calcolo
di d² = 2,0 ms (12,5 ms). La separazione finale prima non convergeva (64 giri a vuoto per l'arrotondamento, 43 ms su
2k): con la tolleranza di un quarto del respiro 0,44 ms. La discesa di Barnes-Hut è ~95 % del passo (costruzione
dell'albero 0,07 ms su 2k).

Ipotesi da misurare per rientrare (non provate): (1) passi dopo il primo con l'albero ricostruito ogni k passi e solo
i baricentri aggiornati; (2) Barnes-Hut a doppio albero (cella-cella) invece di corpo-cella; (3) celle in `f32`
compatte (oggi 48 byte copiati a ogni visita) e figli vuoti non impilati; (4) θ più largo, se il contratto lo
concede. Parallelismo escluso finché la misura non lo chiede (FASE-3 §3).

### Tentativo di rientro nel budget (2026-11-22, un solo giro, nessuna strada ha dato guadagno)

Minimo di 15 lotti da 20 passi, 2k nodi (stessa macchina, load 10-27: le medie oscillavano del 30 %). Strumentando il
passo: costruzione 0,10 ms su 1k, 0,58 su 10k; discesa 94-96 % del passo. Per corpo e passo: ~65-72 coppie vicine
(foglie da 8) e 10-18 celle lontane.

| Variante | passo 2k | passo 10k | nota |
|---|---|---|---|
| base (corpo per cella, θ 0,9) | 2,0 ms | 12,1-12,5 ms | |
| (2) discesa per foglia, criterio fra riquadri (foglia-cella) | 3,75 ms | 20,6 ms | i riquadri delle foglie sono larghi: aprono molto di più |
| (2) discesa per foglia con maschera dei corpi (stesse decisioni di base, bit per bit) | 2,29 ms | 12,5 ms | nessun guadagno: la discesa condivisa risparmia solo la visita, non le interazioni |
| (2) + raggio massimo per cella invece del globale | 2,42 ms | 13,5 ms | stesse coppie: le celle si aprono per θ, non per la collisione |
| (2) + foglie da 4 (coppie vicine 70 → 33) | 2,33 ms | 13,2 ms | dimezzare le coppie non cambia il tempo: costa la visita delle celle |
| base con θ 1,5 (interazioni 82 → 24 per corpo) | 1,24 ms | 7,3 ms | tempo ∝ celle visitate; cambia la qualità della repulsione, non adottato |

(1) Albero ricostruito ogni k passi: non provata, la costruzione è il 4-5 % del passo (0,10 ms su 1k, 0,58 su 10k),
al massimo −4 %. Esito: il collo è il numero di celle visitate per corpo (~1 µs a corpo, circa 20 ns a visita, con salti
imprevedibili sul criterio di apertura), fissato da θ e dalla densità; un doppio albero vero (espansioni locali stile
FMM) toglierebbe visite ma ha bisogno di espansioni di ordine ≥ 1 per la forza 1/d e di una verifica di accuratezza
contro il contratto di stabilità: lavoro di una voce a sé. Il codice resta quello di prima; il budget 2k ≤ 0,8 ms richiede
−60 %, e per θ ≥ 1,5 si arriva solo a −38 %. Le misure di «Misure» sopra restano le migliori.

Stabilità (test `net_adding_a_node_barely_moves_the_others`): 500 nodi assestati, un nodo nuovo con due archi, gli
altri si spostano in media meno di un raggio medio di nodo (10 px), soglia del contratto. Determinismo: posizioni
uguali bit per bit in due corse (`net_layout_is_bit_identical_across_runs`).

## Da misurare

- Ordinamento di 1e5 righe della `DataTable`: 156 ms in debug; manca la misura in release (la build release completa
  di gpui non sta nel disco di build-server oggi, 12 GB liberi: farla su desktop-pc).

## V-30 — `tree::Flattener` su 10 000 voci (2026-11-22, Athena vault)

Test ignorato `tree_flatten_10k` (`cargo test -p kosmos --release --lib tree_flatten_10k -- --ignored --nocapture`),
build-server aarch64, release, buffer riusati, mediana di 101 corse. Albero 10 radici × 9 cartelle × ~100 foglie.
Budget di FASE-3 §3 (Athena `handoff/vault/`): `flatten` di 10 000 voci ≤ 1 ms.

| Caso | Righe | Mediana | Max | Budget |
|---|---|---|---|---|
| tutto aperto (caso peggiore) | 10 000 | 0,090 ms | 0,264 ms | ≤ 1 ms ✅ |
| filtro «numero 99» (antenati tenuti) | 115 | 0,403 ms | — | ≤ 1 ms ✅ |
| tutto chiuso | 910 | 0,032 ms | (una corsa) | ≤ 1 ms ✅ |

Prima/dopo: il filtro con confronto per caratteri (`char::to_lowercase`) misurava 2,18 ms (fuori budget); il percorso a
byte per filtri ASCII lo porta a 0,40 ms. Lo scorrimento non ricalcola: V-31 ridisegna solo le righe visibili di `rows`.

## NetGraph — vista (V-33 di Athena, 2026-11-23)

`cargo test -p kosmos --release net_view_timing -- --ignored --nocapture` (`net/view_tests.rs`, minimo di 15 lotti da 20).
Misura tutto ciò che precede il disegno nella GPU: piano del fotogramma (`Scene::prepare`: ritaglio sul quadtree, livelli di
dettaglio, archi in lotti per stile), nodo sotto il mouse (`moved` → `hit`) e disposizione a freddo a fotogrammi.
Percorsi, quad e testo che GPUI manda alla GPU **non** sono misurati (serve una finestra): budget «disegno ≤ 4 ms» non provato.

| grafo | piano a vista intera | col nodo sotto il mouse | ingrandito | nodo sotto il mouse | a freddo (300 passi) |
|---|---|---|---|---|---|
| 500 / 1 000 archi | 0,011 ms | 0,011 ms | 0,007 ms (164 nodi, 627 archi) | 0,1 µs | 97 ms |
| 2 000 / 6 000 | 0,054 ms | 0,056 ms | 0,056 ms (757, 4 011) | 0,1 µs | 528 ms |
| 10 000 / 30 000 | 0,484 ms | 0,489 ms | 0,453 ms (4 195, 19 314) | 0,3 µs | 3 324 ms |

- Nel disegno la disposizione avanza al più 8 passi o 5 ms per fotogramma (`NetState::tick`): il costo per fotogramma è
  limitato, il freddo si distribuisce su più fotogrammi (a 10 000 nodi un passo ≈ 6-11 ms: un passo a fotogramma).
- «Prima»: nessuna misura precedente (componente nuovo). Il test `the_plan_reuses_its_buffers_between_frames` verifica che
  i buffer del piano non crescano fra fotogrammi (nessuna allocazione evitabile nel piano); restano le allocazioni inevitabili
  di GPUI (un `Path` per lotto, il testo composto per etichetta, al più 160).
- Archi: un arco con entrambi gli estremi fuori vista non si disegna (anche se attraversa la vista).

## NetGraph — modi e gruppi (V-34 di Athena, 2026-11-23)

`cargo test -p kosmos --release --lib mode_timing -- --ignored --nocapture` (`net/mode_tests.rs`), build-server aarch64, release,
minimo di 9 corse. Grafo: albero casuale più archi trasversali (3 per nodo), 5 gruppi, date a caso. Misura le geometrie
pure (`modes.rs`), la derivazione dei gruppi chiusi (`group::collapse`), la ricostruzione di `NetState` dopo la chiusura di un
gruppo e il fotogramma d'animazione fra modi (24 fotogrammi, `NetState::tick`: interpolazione di tutte le posizioni, quadtree
e inquadratura). Il disegno nella GPU non si misura (serve una finestra).

| grafo | radiale | livelli (albero) | tempo | chiudere 3 gruppi su 5 | `set_collapsed` (ricostruisce) | `set_mode` | fotogramma d'animazione |
|---|---|---|---|---|---|---|---|
| 2 000 nodi / 6 000 archi | 0,21 ms | 1,06 ms | 0,17 ms | 1,26 ms | 2 ms | 0,1 ms | 0,066 ms |
| 10 000 / 30 000 | 1,30 ms | 6,72 ms | 1,24 ms | 7,43 ms | 13 ms | 0,7 ms | 0,356 ms |

- **Prima/dopo `graph_geom::layout`**: la ricerca lineare della catena di nodi virtuali per ogni arco (`via`) era O(archi²):
  a 10 000 nodi l'albero costava 40,6 ms, con la mappa 6,7 ms (a 2 000: 2,30 → 1,06 ms). Stesso risultato (i test di `graph_geom` restano verdi).
- **Livelli su un grafo denso** (2 000 / 6 000 archi casuali): 206 ms, quasi tutto nei nodi virtuali (un arco che salta k livelli ne
  porta k, la profondità di un grafo casuale con 3 archi per nodo è di centinaia): fuori dal budget di un passo di disposizione, ma
  è una misura che si paga una volta per cambio di modo e non per fotogramma. Non misurato a 10 000 (stesso modo, molto di più).
  I grafi reali del vault sono più bassi e più larghi; resta una misura da rifare sui dati veri.
- Il budget di un fotogramma d'animazione a 10 000 nodi (0,36 ms) sta sotto il «disegno ≤ 8 ms»; le posizioni si interpolano
  tutte (non solo quelle in vista) e il quadtree si ricostruisce a ogni fotogramma.

## S-02 — gpui-kit da 0.7.0 a 0.11.0 (2026-11-23)

Target condivisa con Athena, build-server con altre sessioni attive (load 5-13): tempi indicativi, non a macchina ferma.

| Misura | 0.7.0 | 0.11.0 |
|---|---|---|
| `cargo check --all-targets` con le dipendenze nuove da compilare | — | 303 s (in parallelo alle catture) |
| `cargo build --example vetrina`, dipendenze nuove già controllate | — | 164 s |
| `cargo build --example vetrina` a caldo (solo `touch` dell'esempio) | 31 s | 11 s |
| binario `vetrina` (debug) | 893 MB | 958 MB (+7 %) |
| `scripts/agent/verify.sh` (clippy + test -j 4) | — | 227 s |

## S-04 — regressione visiva della vetrina (2026-11-23)

`scripts/regressione.sh`: 38 pagine × (athena scuro, athena chiaro, mono) × (1280, 760) = 228 PNG, 900 px di altezza,
`KOSMOS_REDUCED_MOTION=1`; la vetrina ha già ora e dati fissi (nessuna variabile nuova). Una build, poi 6 gruppi
(tema, larghezza) con Xvfb proprio, 3 alla volta. build-server con altre sessioni attive (load 5-13): tempi indicativi.

| Misura | Valore |
|---|---|
| corsa intera (build compresa, 99 s con lock e `touch`; 36 s a macchina libera) | 293 s (con `--aggiorna`), 340 s (confronto) |
| solo catture, 228 PNG | 220-284 s (≈ 1 s per PNG in parallelo; `cargo run` × 228 sarebbe ≥ 228 × 11 s = 42 min) |
| baseline `docs/baseline/` | 32 MB, PNG senza perdita (`optimize=True`) |
| rumore: baseline contro una corsa nuova (due corse di fila) | 0 pixel diversi su 228 pagine |
| `Palette.accent` scuro di athena cambiato | cambiano le 38 pagine di athena-scuro-1280 (rail), nessuna di athena-chiaro e mono; 3 min 15 s su 1280 |
| soglia | 0,005 % dei pixel (≈ 58 su 1280×900): il rumore è 0, la soglia ignora solo un cursore o un pixel isolato |

## S-08 — ricaricamento a caldo del codice (2026-11-23)

**Cosa c'è.** gpui-pre 0.3.14 ha la feature `hot-reload` (non riesposta da gpui-kit 0.11): usa `subsecond` 0.7.10 di
Dioxus, solo in debug, e si collega a `dx serve --hot-patch`; il `render` di ogni `Entity` passa da
`subsecond::HotFn`, dopo la patch fa `refresh_windows` (stato delle entità conservato). Per provarla bastano, in
`crates/kosmos/Cargo.toml`, `gpui-pre = { version = "=0.3.14", optional = true }` e la feature
`hot-reload = ["dep:gpui-pre", "gpui-pre/hot-reload"]` (unificazione delle feature), più `dx` 0.7.10 (binario
`dx-aarch64-unknown-linux-gnu` della release GitHub, sha256 verificato, in `~/.cargo/bin/dx`). Comando:
`DISPLAY=… dx serve --hot-patch --interactive false --platform linux -p kosmos --example <es> --features hot-reload --open false`.

**Misura** (build-server, Xvfb, target condivisa, load 12-50 per build di altre worktree). Modifica: `sed -i` di un
testo nel `render` della pagina; tempo = salvataggio → riga `Hot-patching … took` di dx; il pixel (ffmpeg x11grab a
20 fps, md5 per fotogramma con orario) cambia entro un fotogramma da quella riga (prove 11-12: 23,7 e 17,5 s).

| | tempo |
|---|---|
| prima build «fat» con la feature (gpui ricompilata) | 662 s; poi 55 s per un altro esempio |
| `galleria KOSMOS_PAGE=elementi`, 1ª patch | 49,6 s |
| `galleria`, patch 2-13 | 14,5-19,0 s (mediana ~15,5), una a 23,7 |
| `galleria`, patch 14 (target bloccata da una build di un'altra worktree) | 242,5 s |
| `catalogo` (esempio minimo), 5 patch | 25,0 / 14,4 / 13,4 / 13,9 / 16,8 s |

**Stabilità** (14 patch di fila su `galleria`): nessun crash, stesso PID, stato conservato (contatore «Clic: 1»
cliccato prima delle patch e ancora lì dopo), RSS fra 171 e 241 MB senza crescita.

**Scelta: non adottato.** Funziona ed è stabile, ma 13-19 s a patch sono 3 volte la build incrementale normale (M-02:
5,3 s) e 7-10 volte la soglia di 2 s; il costo non dipende dalla dimensione dell'esempio (`catalogo` ≈ `galleria`),
quindi è fisso (ipotesi non verificata: link della patch contro il binario «fat» di debug su aarch64). In più `dx`
chiama `cargo` direttamente, fuori dal lock della target condivisa: aspetta le build degli altri (242 s) e la sua
cartella `target/dx` occupa 4,6 GB. Per i ritocchi di stile resta il ricaricamento dei token (M-02, < 0,5 s).
Alternativa scartata senza prototipo: vista in una `dylib` ricaricata (gpui e gpui-component andrebbero linkati come
dylib condivise, `TypeId` e globali duplicati fra binario e libreria, ABI Rust instabile: più lavoro e rischio della
strada già integrata in gpui). Da riprovare quando cambia `subsecond`/`dx` (0.8) o su x86_64.

## P-11 — titolo bilanciato (2026-11-24)

`Text` nei titoli (Hero, Display, H1-H3) va a capo bilanciato: `shape_line` della riga intera, x delle parole,
ricerca binaria della larghezza più stretta con le stesse righe (`components/balance.rs`, `balanced_text.rs`).
Misura in `tests/testo.rs` (`il_titolo_bilanciato_ha_righe_quasi_pari`, `--nocapture`): 200 titoli diversi (niente
cache della riga) a 24 px, modellazione e a capo insieme, profilo debug su build-server: **0,030 ms a titolo**, tetto
0,1 ms scritto nel test. Righe: differenza fra la più larga e la più stretta ≤ 35% della più larga (soglia del test;
l'a capo normale degli stessi titoli lascia una parola orfana). In un fotogramma il titolo già modellato esce dalla
cache delle righe di GPUI; la misura è il caso peggiore.

### Uso

Misurato da `scripts/uso.py` dai transcript (metodo: `docs/analisi-2026-11-24/riuso-token.md` §2). Una riga per app e
finestra. **rg / sed** comandi `rg|grep` e `sed|head` che citano Kosmos (+ quelli sul catalogo); **api.sh** usi di
`scripts/api.sh` di Kosmos; **cargo** comandi (falliti); **E0599/E0425** blocchi di errore (tra parentesi i comandi che ne contengono);
**$ rel.** costo relativo (opus 5/25, sonnet 3/15, haiku 1/5, fable 10/50; il dato è relativo, non una fattura).

| data | app | finestra | sessioni | rg (+cat.) | sed | api.sh | cargo (falliti) | E0599/E0425 (comandi) | $ rel. | nota |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-24 | athena | 2026-11-23 | 6 | 289 (+23) | 98 | 0 | 423 (72) | 28/3 (13) | 98 | base: prova contro §2 (283 rg, 100 sed, 0 api, 14 blocchi) |
| 2026-11-25 | kosmos | 2026-11-25 | 2 | 56 (+3; sorg 0) | 22 | 3 | 23 (3) | 0/0 (0) | 9 | chiusura F1 (alpha.4) |
| 2026-11-25 | athena | 2026-11-24 … 2026-11-25 | 9 | 47 (+4; sorg 0) | 11 | 15 | 24 (2) | 0/0 (0) | 12 | AD-05: finestra dall'adozione (kosmos-2) |
| 2026-11-25 | riftgate | 2026-11-24 … 2026-11-25 | 2 | 10 (+0; sorg 0) | 4 | 9 | 15 (1) | 0/0 (0) | 2 | AD-05: finestra dall'adozione (kosmos-2) |
| 2026-11-25 | kosmos | 2026-11-25 | 11 | 433 (+30; sorg 1) | 152 | 35 | 201 (29) | 2/21 (2) | 68 | REL-5 alpha.5 |
| 2026-11-25 | riftgate | 2026-11-25 | 0 | 0 (+0; sorg 0) | 0 | 0 | 0 (0) | 0/0 (0) | 0 | REL-5 alpha.5 |
| 2026-11-25 | athena | 2026-11-25 | 12 | 22 (+0; sorg 0) | 4 | 4 | 100 (9) | 0/7 (1) | 37 | REL-5 alpha.5 |
| 2026-11-26 | kosmos | 2026-11-25 | 26 | 529 (+32; sorg 1) | 175 | 39 | 265 (37) | 2/21 (2) | 85 | REL-6 alpha.6 |
| 2026-11-26 | riftgate | 2026-11-25 | 0 | 0 (+0; sorg 0) | 0 | 0 | 0 (0) | 0/0 (0) | 0 | REL-6 alpha.6 |
| 2026-11-26 | athena | 2026-11-25 | 19 | 51 (+0; sorg 0) | 13 | 16 | 270 (25) | 2/7 (3) | 92 | REL-6 alpha.6 |
| 2026-12-13 | kosmos | 2026-12-05 … 2026-12-13 | 24 | 455 (+20; sorg 0) | 146 | 20 | 215 (28) | 8/0 (5) | 90 | chiusura f4-richieste |
| 2026-12-13 | athena | 2026-12-05 … 2026-12-13 | 6 | 0 (+0; sorg 0) | 0 | 0 | 2 (0) | 0/0 (0) | 3 | chiusura f4-richieste |
| 2026-12-13 | riftgate | 2026-12-05 … 2026-12-13 | 62 | 356 (+1; sorg 8) | 76 | 87 | 1055 (92) | 12/2 (6) | 476 | chiusura f4-richieste |
| 2026-12-13 | kosmos | 2026-12-13 | 3 | 90 (+2; sorg 0) | 24 | 0 | 63 (6) | 0/0 (0) | 23 | REL-6 alpha.16 |
| 2026-12-13 | athena | 2026-12-13 | 0 | 0 (+0; sorg 0) | 0 | 0 | 0 (0) | 0/0 (0) | 0 | REL-6 alpha.16 |
| 2026-12-13 | riftgate | 2026-12-13 | 2 | 2 (+0; sorg 0) | 0 | 0 | 61 (6) | 0/0 (0) | 24 | REL-6 alpha.16 |

### Nomi inventati (A-10, 2026-11-24)

Errori E0599/E0432/E0433 nei transcript di Athena, Riftgate e Kosmos (solo lettura, estrazione unica; non è in `uso.py`),
contati per simbolo. Alcuni nomi esistono oggi (`Card::gap_2`, 12, dopo `Styled` per `Card`): restano fuori dalla tabella.
Quelli che mancano ancora sono in `docs/catalogo/non-esiste.md` (fonte `scripts/non_esiste.py`, risposta di `api.sh <nome>`),
con gli alias veri provati da `tests/alias.rs`.

| Volte | Nome inventato | Esito |
|---|---|---|
| 13 | `Text::caption/body/display/overline/body_strong` su `gpui_kit::Text` | tabella: usare `kosmos::Text` |
| 12 | `text_dim` / `text_note` su `Div` | tabella: `use kosmos::TextTone` |
| 12 | `size`, `w`, `child`, `when`, `border_l_color`… su `Div` | tabella: manca `gpui_kit::prelude::*` |
| 6 | `on_hover`, `on_click`, `overflow_y_scroll` su `Div` | tabella: serve `.id(..)` |
| 5 | `Div::z_index` | tabella: `deferred(..).with_priority(n)` |
| 4 | `IconName::Trash2` | tabella: `Delete` / `Trash` |
| 5 | `Tone::Bad`, `Tone::Error` | alias deprecati di `Tone::Err` |
| 3 | `IconName::Waves` | tabella: `WavesHorizontal` |
| 2+2+2 | `Callout::tone`, `IconButton::enabled`, `Theme::athena` | alias veri |
| 2+2+1 | `MenuTrigger::dropdown_menu`, `IconName::CircleHelp`, `History` | tabella |

## P-21 — albero AccessKit letto da un client AT-SPI (2026-11-24)

`scripts/atspi.py` (6 s a binario pronto): sotto `dbus-run-session` avvia `at-spi-bus-launcher`, imposta
`org.a11y.Status.IsEnabled=true` e apre `vetrina` con `KOSMOS_PAGE=campi` su Xvfb. Senza `IsEnabled` l'app non si
registra mai sul bus (è la ragione per cui P-01/P-06 lo davano «non provato»: l'adapter non è spento, aspetta
l'attivazione). Il binding `Atspi` di libatspi (GI) non legge l'albero: «AddAccessible with unknown signature» (cache di
accesskit_atspi_common più nuova di libatspi); si usa D-Bus puro con Gio, `Atspi.Role` solo per i nomi.
Esito sulla pagina `campi`: 65 nodi (57 push-button, 3 page-tab, toggle-button, entry, slider). **Difetto trovato**: lo
slider arrivava ad AccessKit senza nome (il `.label()` di Kosmos stava solo nell'ispettore, `albero.py` non poteva
vederlo): corretto con `accessibility_label` di gpui-base. Dopo: 0 difetti. Entrambi i controlli sono in
`scripts/agent/verify.sh --full` (albero.py ~95 s, atspi.py ~6 s; il verify normale non li esegue, per il tempo).
Non provato: lettore di schermo vero (Orca); una sola pagina campione; azioni (`DoDefaultAction`) e focus via AT-SPI;
il nome dell'`entry` (Field) è presente, ma non si verifica che sia il `.label()` e non il segnaposto.

## P-12 — layout animato (2026-11-24)

`KOSMOS_FRAME_STATS=1 KOSMOS_MOTION_LOOP=1 KOSMOS_PAGE=43 KOSMOS_SMOKE_SECS=8 cargo run --release --example vetrina`
(Xvfb, build-server con altre build in corso): la pagina «Layout animato» apre e chiude fisarmonica e dettagli, espande
l'albero e riordina la lista ogni 0,7 s; si contano solo i fotogrammi chiesti dalle corse (51 in 8 s).

| prova | media | p95 | max | oltre 8 ms |
|---|---|---|---|---|
| 1 | 2,23 ms | 4,08 ms | 5,68 ms | 0 |
| 2 | 2,64 ms | 6,86 ms | 15,11 ms | 2 |
| 3 | 1,73 ms | 2,21 ms | 2,52 ms | 0 |
| «Movimento», stesso momento | 1,83 ms | 1,93 ms | 2,13 ms | 0 |

Esito: traguardo p95 ≤ 4 ms **non dimostrato** (1 prova su 3 sotto; dispersione grande con 51 campioni e la macchina
carica). Da rimisurare a macchina scarica prima di chiudere la voce; se resta sopra, il primo indiziato è il primo
fotogramma di ogni apertura (impaginazione del contenuto di `MotionReveal` con `layout_as_root`).

## P-13e — bacheca (2026-11-24)

`KOSMOS_BOARD_ONLY=1 KOSMOS_FRAME_STATS=1 KOSMOS_BOARD_LOOP=1 KOSMOS_BOARD_N=500 KOSMOS_PAGE=43 KOSMOS_SMOKE_SECS=8 cargo run --release --example vetrina`
(Xvfb): solo la bacheca (4 colonne da 125 carte, altezza 380 px), una carta cambia colonna ogni 50 ms (circa 150
fotogrammi). Ogni colonna costruisce e disegna solo le carte in vista (`BoardColumn::lazy_cards`).
Macchina carica (load average 31-35 su 16 core, altri build in corso): le misure sono pessimistiche.

| prova | carte | media | p95 | max |
|---|---|---|---|---|
| 1 | 9 | 1,25 ms | 2,80 ms | 10,06 ms |
| 2 | 500 | 2,46 ms | 3,95 ms | 15,71 ms |
| 3 | 500 | 4,77 ms | 14,23 ms | 39,84 ms |
| 4 | 500 | 2,35 ms | 3,98 ms | 8,68 ms |

Esito: p95 ≤ 4 ms in 2 prove su 3 con 500 carte; la prova 3 coincide con un picco di carico e non è attribuibile al codice.
Con tutte le carte costruite in anticipo (`.cards(iter)`) e 4 colonne da 700 px la media saliva a 7-8 ms: per liste
lunghe si usa `lazy_cards`.

Rimisura a macchina più scarica (2026-11-24, load average 3,9 prima e 7,0 dopo, 16 core), stesso comando, 500 carte:

| prova | fotogrammi | media | p95 | max |
|---|---|---|---|---|
| 5 | 156 | 2,16 ms | 2,56 ms | 10,66 ms |
| 6 | 156 | 2,02 ms | 2,13 ms | 2,84 ms |
| 7 | 156 | 2,04 ms | 2,17 ms | 2,23 ms |

Esito: p95 2,13-2,56 ms, traguardo ≤ 4 ms dimostrato (3 prove su 3). Il max della prova 5 è il primo fotogramma.

## OPT-1 — test di integrazione in due binari (2026-11-24)

`autotests = false` e due `[[test]]`: `integrazione` (46 file con gpui, moduli di `tests/main.rs`) e `guardie` (style, interact,
labels, presence). Test elencati con `cargo test -- --list`: 805 prima, 805 dopo. `scripts/agent/verify.sh` (clippy + test,
`lib.rs` toccato per forzare il relink), 3 giri per parte:

| | giro 1 | giro 2 | giro 3 | media |
|---|---|---|---|---|
| prima (50 binari) | 305 s (load 30) | 115 s (load 19) | 112 s (load 11) | 177 s (114 s a load basso) |
| dopo (2 binari) | 70 s (load 7) | 72 s (load 8) | 74 s (load 8) | 72 s |

Scarto dichiarato: il «prima» ha due giri a load più alto; a load simile (11 contro 8) il guadagno è ~40 s (da 112 a 74), il resto
è il carico della macchina. Effetto collaterale: `inspect::set_active` è globale al processo e ora i 19 test che lo accendono
prendono `crate::serial()` (tests/main.rs) dall'inizio del test; un test nuovo che accende l'ispettore deve fare lo stesso.

## P-15 — campi di `Controls` (2026-11-24, prima parte)

Conteggio delle righe `pub` di `struct Controls` (`tokens/controls.rs`): prima **125** (26 `bool`, 48 `Option`), dopo
**103** (17 `bool`, 38 `Option`). Tolti i campi uguali al default in entrambi i preset (`labeled_label_text`,
`labeled_error_text`, `list_row_value_text`, `metric_unit_text`, `dialog_title_text`: Mono li dava pari a `small`/`title`),
i flag di hover e pressione che il nucleo d'interazione già copre (`button_press_dim` falso ovunque,
`list_row_hover_instant`: ora l'hover della riga è animato dal nucleo anche in Mono, a riposo identico), e 24 campi
correlati raccolti in 8 token condivisi (`strong_weight`, `note_ink`, `caption_text`, `compact_text`, `edge`, `outline`,
`inset_bg`, `hover: HoverStyle`). Regressione completa (264 catture): nessuna differenza oltre 0,005 %, nessun `--aggiorna`. Obiettivo della voce (< 63, nessun `bool`) non
raggiunto: i 17 `bool` restanti sono varianti di stile Athena/Mono, non comportamento, e quasi tutte le misure libere
di Mono (11,5 / 12,5 / 14 / 20 px di testo, margini 6-22 px) non stanno sulla sua scala: dimezzare senza cambiare i
pixel chiede di spostarle sulla scala (decisione del proprietario) o di nasconderle in sotto-strutture.

## P-15 — campi di `Controls` (2026-11-24, seconda parte: L1 di PIANO-SCALA)

Righe `pub` di `struct Controls`: prima **103** (17 `bool`), dopo **31** (0 `bool`). Dieci enum di variante al posto dei
flag (`DangerStyle`, `ProgressFill`, `SegmentedStyle`, `ErrorStyle`, `menu_ink: Ink`, `ToastStyle`, `MetricStyle`,
`PageHeaderStyle`, `SortCycle`, `ListRowStyle`), `card_pad` da `Option` a `Pixels`; spaziature, testi e lati dai passi di
`Space`, dai token di `Shape` e dai ruoli di `TypeScale` (tabella di PIANO-SCALA §3); `skeleton_animated` →
`Motion::shimmer` nullo in Mono; `status_unknown_fg2` tolto (l'ignoto è `fg3`, il test di contrasto di Mono lo regge a
4,5:1). Campi contesi: tutti tolti (vedi rapporto del lotto). KPI px (cricchetto, colonne 1-2) a 0 nei 13 file di L1;
costante nuova solo `SKELETON_BAR_W` (layout, `states.rs`).

## P-17 — px residui dopo il collaudo (2026-11-24)

KPI `px` 275 -> **231**, senza cambiare un pixel (regressione completa nel commit). Tolti i 44 `px(0.)` (`Pixels::ZERO`): lo zero non
dipende dalla scala. Non si converte altro, per misura: la scala `Space` è relativa al corpo del tema (`rem` = `body.size`, 14,5 px
in Athena e 13 in Mono), quindi `s2` vale 7,25 px in Athena e 6,5 in Mono, `s4` 14,5 e 13, `s1` 3,6 e 3,25; nessun `px(N)` rimasto è
uguale a un passo in entrambi i preset, e `gap(sp.sN)` al posto di `px(8.)` sposterebbe pixel visibili (soglia di regressione 0,005 %).
Dei 231 siti, ~21 sono `.gap/.pt/...(px(COSTANTE))` con motivo nel cricchetto (`tests/style_guard/ratchet.rs`: margine ottico, passo
della griglia dei tasti, rientro dell'albero) e ~210 sono misure (lati di icone e pallini, spessori da 1-3 px, larghezze fisse, inset
assoluti, offset ottici), non spaziatura di layout.

Proposta alla decisione del proprietario (una delle due):
1. **Ridefinire il KPI**: contare solo le spaziature (`.gap/.p*/.m*` con letterale o costante, 21 siti: già a cricchetto), non le misure
   `px(N)` di dimensione; le misure restano governate da P-15 (`Controls`). Il traguardo «0» diventa raggiungibile senza toccare pixel.
2. **Spostare le misure sulla scala** con un passo di rem fisso: `Space` a 16 px di base (4 px = `s2` ecc.) per tutti i preset oppure
   passi `fixed` accanto ai relativi. Cambia i pixel di Athena e Mono (rem 14,5 / 13): richiede nuove baseline e un OK visivo.

Residuo per file e valore (px; `×n` = occorrenze; `COSTANTE` = `px(NOME)` non numerico):


### Scala fissa, L0 (2026-11-24)

Decisione B del proprietario (`docs/f1/PIANO-SCALA.md`): `Space` a griglia fissa di 4 px (Athena comoda, Mono
compatta) e sei token di `Shape` (`hairline`, `stroke`, `bar`, `icon_xs`, `icon_sm`, `control_h_xs`). KPI e guardia
`spacing_ratchet` hanno ora lo stesso perimetro (§1.4): `#[cfg(test)]` chiude solo prima di un `mod`, file `tests_*.rs`
esclusi, `instruments/` contata, `const NOME: Pixels = px(N.);` con N > 48 non contata.

- KPI `px` sullo stesso albero: **245** con la definizione vecchia → **240** con la nuova (−6 `tree/tests_view.rs`,
  +4 `instruments/`, −3 larghezze di layout nominate in `field.rs` e `overlays/dialog.rs`; `tag_field.rs` 14 c'era già).
  Guardia: 34 spaziature libere + 206 misure = 240, uguale al KPI.
- Costanti nominate `f32`/`Pixels` (terza colonna del cricchetto, congelate): **89**.
- Cricchetto per lotto (file, siti px, costanti): L1 13 / 42 / 9; L2 3 / 42 / 8; L3 19 / 56 / 8; L4 10 / 47 / 28;
  L5 23 / 53 / 31; fuori lotto 4 / 0 / 5.
- Test: nessuna asserzione di integrazione è cambiata (le posizioni attese sono già ricavate dai token).


## KPI

Misurati da `scripts/kpi.py` (definizioni in testa allo script); traguardi in `docs/PIANO.md` §Traguardi. Una riga a ogni
chiusura di fase. Colonne: **K/100** righe aggiunte in Kosmos ogni 100 nelle app (tra parentesi: solo Athena, come
l'analisi); **catene** `div()/h_flex()/v_flex()` nei file Athena che usano Kosmos (tra parentesi: ogni 100 righe di vista); **catene Riftgate** le stesse in `desktop-native/src` (dal 2026-11-24);
**prim.** usi di Col/Stack/Cluster/Grid; **vista con gpui_kit** file di vista con un `use gpui_kit` (Athena / Riftgate; per C3 di F3), `—` prima di A-00; **px** letterali di spaziatura in Kosmos; **senza focus / senza ruolo** siti
`.on_click(` in file senza `tab_index` / senza `aria_label` o ruolo; **hover** `.hover(` istantanei; **token** stimati del
catalogo (caratteri / 4); **tipi senza uso** tipi pubblici che nessuna app usa, su tutti (A-07b, `scripts/tipi_senza_uso.py`).

| data | periodo | K/100 | catene | catene Riftgate | prim. | vista con gpui_kit | px | senza focus / ruolo | hover | token | tipi senza uso | nota |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-23 | 2026-11-09 … 2026-11-23 | 120 (150) | 1308 (5,5) | — | 33 | — | 359 | 118 / 118 | 33 | 21089 | — | base v2 |
| 2026-11-23 | 2026-11-09 … 2026-11-23 | 121 (152) | 1308 (5,5) | — | 33 | — | 359 | 118 / 118 | 33 | 21488 | — | chiusura F0 |
| 2026-11-23 | 2026-11-09 … 2026-11-23 | 121 (152) | 1308 (5,5) | — | 33 | — | 658 | 118 / 118 | 33 | 21488 | — | P-02: px con le utility (base 704, pilota overlays+panels) |
| 2026-11-24 | 2026-11-09 … 2026-11-24 | 140 (175) | 1308 (5,5) | 5627 | 33 | — | 289 | 32 / 32 | 5 | 25869 | — | REL-2 v2.0.0-alpha.2 |
| 2026-11-24 | 2026-11-09 … 2026-11-24 | 142 (180) | 1308 (5,5) | 5627 | 33 | — | 285 | 32 / 32 | 5 | 5735 | — | alpha.3 |
| 2026-11-25 | 2026-11-09 … 2026-11-25 | 140 (180) | 1299 (5,5) | 5657 | 33 | — | 0 | 0 / 0 | 0 | 5850 | — | chiusura F1 (alpha.4) |
| 2026-11-25 | 2026-11-09 … 2026-11-25 | 139 (178) | 1307 (5,5) | 5657 | 33 | 148 / 171 | 0 | 0 / 0 | 0 | 5850 | — | A-00: base di Riftgate 5657 catene / 71.399 righe di vista = 7,9 ogni 100 |
| 2026-11-25 | 2026-11-09 … 2026-11-25 | 141 (182) | 1307 (5,5) | 5674 | 33 | 148 / 172 | 0 | 0 / 0 | 0 | 5996 | — | REL-5 alpha.5 |
| 2026-11-26 | 2026-11-09 … 2026-11-26 | 138 (179) | 1329 (5,5) | 5688 | 33 | 152 / 173 | 0 | 0 / 0 | 0 | 5996 | — | REL-6 alpha.6 (rilascio anticipato per A-14) |
| 2026-12-13 | 2026-11-09 … 2026-12-13 | 102 (167) | 1003 (4,1) | 2845 | 129 | 149 / 172 | 0 | 0 / 0 | 0 | 5996 | — | chiusura f4-richieste (alpha.15) |
| 2026-12-13 | 2026-11-09 … 2026-12-13 | 102 (167) | 1003 (4,1) | 2845 | 129 | 149 / 172 | 0 | 0 / 0 | 0 | 5996 | — | REL-6 |
| 2026-12-19 | 2026-11-09 … 2026-12-19 | 96 (176) | 1003 (4,1) | 111 | 129 | 149 / 145 | 0 | 0 / 0 | 0 | 5851 | 153 / 437 | A-07b: base dei tipi senza uso |

Base del 2026-11-23 contro l'analisi (`docs/analisi-2026-11-23/`); sorgenti: `riuso.md` §1, §5, `passive.md` §A, §B, `PIANO.md`.

| Cifra | Analisi | `kpi.py` | Scarto |
|---|---|---|---|
| Righe Kosmos / 100 Athena, 09-23/11 | 150 (46.329 / 30.894) | 150 (stessi 46.329 / 30.894) | 0 |
| Righe Kosmos / 100 Athena, 22-23/11 (fase E) | 120 | 120 | 0 |
| Catene `div()/h_flex()/v_flex()` in Athena | 1.313 | 1.308 | -0,4% |
| Catene ogni 100 righe di vista | 5,5 | 5,5 (23.676 righe, 157 file; analisi 23.778) | 0 |
| Usi di `Col/Stack/Cluster/Grid` | ~35 | 33 | -6% |
| `.hover(` istantanei in Kosmos | 34 | 33 | -3% |
| `px(` letterali di spaziatura in Kosmos | ~460 (PIANO), 521 (passive §A) | 359 | vedi nota 1 |
| Cliccabili senza focus / senza ruolo | «zero `tab_index`, zero `aria_label`» | 118 siti `.on_click(` su 118, in tutti i file | coerente |
| Token dell'indice del catalogo | nessuna (obiettivo ≤ 6.000) | 21.089 (CATALOGO.md intero: l'indice non esiste ancora) | nota 3 |

Note:
1. `px`: l'analisi dà cifre «circa» e per cartella (220/243/32/13/13) che nessuna variante di regex riproduce; un grep grezzo
   dà 597 (components 261, modules 258, panels 50, overlays 13, data 15), contando anche i `px(` dei blocchi `#[cfg(test)]`
   (asserzioni di geometria). `kpi.py` li esclude (359): è la misura di ciò che i componenti scrivono davvero. Lo scarto con
   l'analisi non è chiuso; il valore a cui riferire il traguardo 1 è questo.
2. `K/100`: il titolo mostra il rapporto su Athena + Riftgate (`desktop-native/src`, 7.870 righe aggiunte, 120), tra
   parentesi quello solo Athena che l'analisi usa (150). Il periodo si imposta con `--da/--a`. Le righe aggiunte in
   `#[cfg(test)]` interni non sono separabili da `git --numstat` e restano nel conto di Kosmos (i file `*_tests.rs` no).
3. `token`: stima caratteri / 4. Quando esisterà `docs/CATALOGO-INDICE.md` (traguardo 3) lo script misura quello.
5. `px`, definizione nuova dal 2026-11-23 (P-02, CONTRATTI F1 §C1): letterali `px(N)` **più** utility di spaziatura
   numeriche (`.gap_2()`, `.px_1p5()`); un sito che legge la scala del tema (`.gap(sp.s2)`) non si conta. Base rimisurata
   su `e98eae8` con la definizione nuova: **704** (359 `px(N)` + 345 utility; con la vecchia era 359). Dopo il pilota di
   P-02 (overlays/ e panels/ sulla scala): **658** (352 + 306). Le righe prima di P-02 non sono confrontabili con quelle dopo.
4. Le catene e le primitive si misurano sul checkout corrente di `~/repos/athena` (letto, mai scritto), non su un commit
   datato: una riga ripetuta più tardi riflette lo stato di allora.

## Tipi senza uso (F3) (A-07b, 2026-12-19)

Metodo di `docs/analisi-2026-11-24/riuso-token.md` §1.2, ora in `scripts/tipi_senza_uso.py` e nella colonna «tipi senza uso» di `kpi.py`: `pub struct/enum/trait` di primo livello nelle otto famiglie (plot senza `net`); «usato» se un'app lo importa con `use kosmos::…`, lo scrive con percorso `kosmos::…::Tipo` o, con un import a glob (`prelude::*`), lo nomina senza qualifica. App sul checkout corrente di `~/repos/athena` (`0ce9014f`) e `~/repos/Riftgate` (`cb7e24963`, tag `v2.0.0-alpha.18`), sola lettura; i test delle app contano. Il conteggio col glob è per nome: un tipo con nome comune (`Map`, `Flow`, `Spec`, `Stage`) può risultare usato per omonimia.

| | Prima (§1.2, tag v1.10.2) | Oggi, base A-07b | Dopo A-07b |
|---|---|---|---|
| Tipi senza uso | 141 su 328 (43%) | **153 su 437 (35%)** | 153 su 437 (35%): nessun tipo tolto |

Scende dal 43% perché le app hanno adottato la v2 (Riftgate `alpha.18`, Athena sul workspace); il numero assoluto sale perché Kosmos ha 109 tipi in più. I 12 moduli sotto sono ancora a zero: nessuno è stato tolto, perché tutti sono nel CATALOGO e in esempi o scheletri compilati (regola della voce: nel dubbio non si toglie). Tre dei 15 elencati nella voce hanno ora un uso.

| Modulo | Esito |
|---|---|
| `MasterDetail` | uso: riftgate:`desktop-native/src/screens/hosts/mod.rs` (Host master-detail, A-09) |
| `Tabs` | uso: riftgate:`desktop-native/src/screens/agents/mod.rs` |
| `Split` | uso: athena:`apps/athena-desktop/src/screens/knowledge_tree/mod.rs`, riftgate:`desktop-native/src/screens/agents/agents_tab.rs` |
| `DataView` | motivo: provato da un subagente nella worktree `a09h` di Riftgate (`trasferimenti_prova.rs`, A-09c) ma non integrato in `main`; scheletro `vista_dati` e pagina «Viste» della vetrina lo usano. Un'app lo adotta con la vista dati di A-09c giro 3 |
| `SettingsForm` | motivo: 0 usi in athena-desktop; lo porta AD-13 (`athena:handoff/kosmos-2`, KS3-24 non chiusa). Scheletro `impostazioni`, test `settings_form_controlli`, vetrina |
| `CardGrid` | motivo: scheletro `guscio`, test `card_grid`, vetrina (Moduli, Movimento); nessuna schermata delle app lo richiede ancora (le card in griglia usano `Grid`) |
| `MetricRow` | motivo: scheletri `master_detail` e `guscio`, anteprima `oggi`; Athena Oggi (A-09c giro 3) è la schermata che lo adotta |
| `Switcher`, `Sidebar`, `Center` | motivo: primitive di K-01 con test (`grid12`, `primitive_layout`, `prelude`) e pagina «Layout» della vetrina; le app usano `Row`/`Stack`/`Frame` per gli stessi casi. Costo di tenerle: una riga ciascuna nel CATALOGO |
| `PanelPlacement` | motivo: è la modalità di `CanvasWorkspace` (G-09), esposta come logica pura nel CATALOGO; l'app la riceve da `panel_mode`, non la nomina |
| `Coach` | motivo: posizione restituita da `place_coach`/`Tour`; è un risultato, un'app non lo costruisce |
| `HoverCard`, `FloatingPanel`, `MenuTrigger` | motivo: pagine «Ancorati» e «Pannelli» della vetrina, test `ancorati`, `interact_p04c_b`; nessuna schermata delle app li usa. Candidati alla rimozione se restano a zero al rilascio di chiusura (A-17) |

Tipi pubblici nati in F3 (nuovi dal tag `v2.0.0-alpha.4`, chiusura F1): 58, **35 usati** da Athena o Riftgate, 23 senza uso. Motivo dei 23:
- compagni di un tipo usato, mai nominati dalle app: `DiffHunk` (di `DiffView`), `ColumnSize` (colonne di tabella), `ListStatus` (di `MasterDetail`), `LinkLook`, `Placer`, `Discs`, `Spec`, `Tiers` (interni di `NetGraph`/`LinkDiagram`), `Weight` (di `Text`);
- famiglia `SettingsSchema` (`SettingsSchema`, `SettingSpec`, `SettingScope`, `SchemaSection`, `SchemaEvent`, `SchemaLabels`, `Risk`, `RiskLevel`, `ValueOrigin`, `HistoryEntry`) e controlli di `SettingsForm` (`NumberSpec`, `TaskState`): li adotta AD-13 di Athena, come `SettingsForm`;
- `ChatPanel` e `Cover`: nel CATALOGO e in vetrina, nessuna schermata delle app li adotta ancora (`ChatPanel` è nato da una richiesta dell'app: verificarne l'adozione in A-16).

Limiti: il numero dipende dalle app sul checkout corrente (non su un tag); i nomi comuni possono dare falsi «usato»; i test delle app contano come uso.

## OPT-2: debuginfo spento per le dipendenze (2026-11-24)

`[profile.dev.package."*"] debug = 0` nel Cargo.toml del workspace (il glob copre i ~550 crate non-workspace: gpui-pre-*,
gpui-component, gpui-kit, wgpu; `kosmos` ha già la sua sezione). Nuova versione di tutti i crate: compilazione da zero
(`cargo test --no-run -j 4`, build-server con altri lavori in corso, quindi tempi indicativi).

| | prima | dopo |
|---|---|---|
| rlib dei crate ricompilati (553, somma; per ogni crate la variante più grande già in target) | 2653 MB | 1659 MB (-37 %) |
| `libgpui_wgpu` / `libgpui_linux` / `libgpui_component` | 19,1 / 108 / 238 MB | 4,1 / 35 / 68 MB |
| binario `integrazione` (kosmos già `debug = 0` + `strip = "debuginfo"`) | 135,1 MB | 130,2 MB (-3,6 %) |
| ricompilazione di `kosmos` + link dei 3 binari di test (touch di lib.rs, dipendenze calde) | 76 s | 88 s (load diverso: nessuna differenza misurabile) |
| compilazione a freddo delle dipendenze | non misurabile (la target è condivisa) | 3 min 50 s |

Il link non guadagna: i DWARF delle dipendenze erano già tolti dal `strip` finale, e il binario di test non cambia.
Il guadagno è nello spazio delle rlib. Backtrace: `kosmos` aveva già `debug = 0` (niente righe); ora le frame delle dipendenze
perdono le righe ma tengono i simboli. Per il debug di una dipendenza: `CARGO_PROFILE_DEV_PACKAGE_<NOME>_DEBUG=2`.

## P-14 — `container_query` nativo: dove sì e dove no (2026-11-24)

`container_query` di GPUI (gpui-fast 0.1.19, `elements/container_query.rs`) fissa l'altezza da stile e genitore, non dal
contenuto: non può avvolgere moduli ad altezza di contenuto dentro uno scorrimento. Decisione (5c36e5e): **wrapper
parziale**. Il nativo dove l'altezza è già data (`MasterDetail`; test `tests/container_query.rs`, rosso prima con il
dettaglio a 291 px al primo fotogramma), la sonda di `modules/measure.rs` per `Grid`, `grid12`, `Dashboard`, `Flow`,
`ToolGrid`, `CardGrid` e `Workbench` (riscrittura non locale), dietro la stessa funzione: il passaggio resta locale e
reversibile. Scartate le due passate di layout: raddoppiano il prepaint a ogni fotogramma. Regressione di viste e
monitor a 0. L'inadeguatezza del nativo per i moduli ad altezza di contenuto è letta dal sorgente, non provata.

## OPT-3 e OPT-4 — compressione dell'output dei comandi (2026-11-24)

**OPT-3, rtk-oss 1.2.1: hook non messo.** Byte dell'output grezzo → rtk: `git log -n 30` 12859 → 7334 (-43%, ma tronca i
corpi dei commit); `git diff HEAD~5` 26980 → 21448 (-20%); `git status` -32%; `rg -n`, `cat`, `git log --stat` 0%;
`ls -R docs` -99% e `find crates -name '*.rs'` -95% perché nascondono i nomi dei file, che agli agenti servono. Sulle
voci senza perdita il risparmio non arriva al 30% medio. Confronto dei consumi sulle sessioni: non provato.

**OPT-4, hook proprio `scripts/agent/compatta.sh`** (e743be0): `git log` -81%, `git status` -72%, senza perdere hash,
soggetti o file. Scartati: `git diff -U1` (-15%), `rg --max-columns` (-4%), `ls`/`find`. Dai transcript i volumi veri
sono `sed -n`, `cat`, `rg`, `grep`, non comprimibili senza perdita. Non provati: i consumi su sessioni vere e la
combinazione a runtime di due hook con `updatedInput`.

## Ciclo (F3)

Build calda di una pagina (`scripts/pagina.sh campi build`, dopo `touch` di `examples/vetrina/campi.rs`), 5 misure.
Load (1 min) prima di ciascuna: 20.32, 20.32, 19.50, 18.58, 18.58 (load 5 min ~52, disco `/` 91%, 39 G liberi).

| misura | tempo reale |
|---|---|
| 1 | 3.284 s |
| 2 | 3.143 s |
| 3 | 3.210 s |
| 4 | 3.333 s |
| 5 | 3.148 s |

**Mediana: 3.210 s.** È ≥ 3 s, quindi la scomposizione: `cargo build --example pagina --timings` (costo: una build
da 3 s) dà una sola unità, `kosmos` esempio `pagina`, 2.56 s. Il report non separa codegen e link: la quota del link
non è misurata. Strada proposta: misurare il link a parte (es. `-Z time-passes` su nightly o `-C linker` con mold)
prima di cambiare configurazione.

`cargo check` a caldo, dopo `touch`:
- Athena, `apps/athena-desktop/src/screens/today/briefing.rs`, `cargo check -p athena-desktop`: 31.9 s (load 16.5).
- Riftgate, `src/screens/agent_link.rs`, `CARGO_TARGET_DIR=…/desktop-native/target cargo check`: 1 m 07 s (load 14.8).
  Finito con 16 warning, nessun errore.

### C-01b: scomposizione del link (2026-11-25)

Linker già lld (`~/.local/bin/gx-cc-lld`, `cc -fuse-ld=lld` del toolchain); mold non installato. Misure col comando
rustc dell'esempio `pagina` rilanciato a mano con `-Z time-passes` (RUSTC_BOOTSTRAP=1 solo su quel comando; con `cargo rustc`
l'env rifà tutte le dipendenze, 7 min), load 12-22 e oltre:

- rustc totale 2,77 s: **link 1,99 s (72%)**, codegen 0,41, monomorphization 0,32, macro 0,19, resto < 0,1.
  Il binario è 176 MB (strip-debug), ~90 rlib in ingresso.
- `--time-trace` di lld: parse input 0,47 s, «Finalize address dependent content» 0,47 s (con load basso; è la scansione
  di `--fix-cortex-a53-843419`, che rustc passa su aarch64), markLive 0,14, scrittura 0,13.
- Provati sul solo link (3 prove ciascuno, run_linker): base 1,86-1,91 s; `-no-pie` 1,83-1,88; `-z norelro` 1,81-1,87;
  `--no-rosegment` 1,9-2,3; `--no-gc-sections` 2,2-2,5 (peggio); `--threads=1` 3,6-5,6 (lld è già parallelo),
  `--threads=16` 1,82-1,90 (uguale al default).
- Senza `--fix-cortex-a53-843419` (wrapper che toglie l'argomento; lld non ha il negativo): Finalize 1,34 → 0,64 s e
  0,68 → 0,68 a carichi diversi, ma CPU totale uguale (user 3,9 s, sys 1,5 s in entrambi) e in `pagina.sh` a regime
  (coppie alternate, load 15-18): 3,50 / 3,46 / 3,44 s contro 3,49 / 3,37 / 3,32 s (le prime coppie, 4-62 s, ricompilavano e sono escluse) di `cargo build`.
  Nessun guadagno misurabile: **scartato, nessuna modifica al codice**.

**Esito: < 3 s non raggiungibile con la configurazione del link.** Il tempo è 0,4 s di cargo + ~0,9 s di rustc + ~2 s di
lld su un binario da 176 MB: il costo cresce con la quantità di codice linkato (gpui, wgpu, gpui-component in rlib
statiche), non con un flag. Le strade rimaste cambiano struttura e non sono «la più piccola»: linkare le dipendenze
come dylib (`-C prefer-dynamic`/crate-type dylib per kosmos e gpui-kit, ricompilazione una tantum di tutta la target e
fragilità degli aggiornamenti), oppure ridurre ciò che entra nell'esempio. La mediana di 5 build calde non è stata
rimisurata perché nessuna modifica è stata applicata: il riferimento resta C-01 (3,21 s, load ~19); le coppie sopra
(3,3-3,5 s a load ~17) sono coerenti. Load della macchina durante tutta la voce 12-40 (altri agenti compilano).

## NetGraph — albero delle conoscenze (VA-64, 2026-11-27)

`cargo test -p kosmos --release --lib net_view_timing -- --ignored --nocapture`, stessa macchina e stesso test del V-33. Cambia il
piano del fotogramma: ostacoli delle etichette = dischi di tutti i nodi (griglia di celle `obstacles.rs`, buffer riusati), cammino
e ricerca come maschere per nodo. Prima → dopo, piano a vista intera / col mouse su un nodo / ingrandito:

| grafo | prima | dopo |
|---|---|---|
| 500 / 1 000 archi | 0,017 / 0,024 / 0,021 ms | 0,018 / 0,018 / 0,015 ms |
| 2 000 / 6 000 | 0,056 / 0,070 / 0,090 ms | 0,063 / 0,063 / 0,085 ms |
| 10 000 / 30 000 | 0,511 / 0,652 / 0,589 ms | 0,545 / 0,539 / 0,544 ms |

Nessuna differenza oltre il rumore. Non misurati: disegno nella GPU (anelli per tono, frontiera, medaglie, minimappa) e il modo `Tiers`.

## AD-11b — residuo di catene di Athena (2026-12-13)

`catene.py` su Athena (alpha.15): 1.003 catene su 24.746 righe di vista (4,1 ogni 100); traguardo meno di 1 ogni 100
(circa 247), da togliere circa 756. Per classe: impaginazione 582 (riga 267, colonna 220, cornice 25, scorrimento 22,
inserto 20, strato 14, spaziatore 14), superficie a mano 372, altro (`nudo`) 49. Il canvas/paint lecito non è separato
da `catene.py`: 44 siti con `canvas(` o `paint(`, non incrociati con le catene (lo fa AD-11c).

| cartella (`apps/athena-desktop/src/`) | catene | righe | ogni 100 |
|---|---|---|---|
| screens/tools | 227 | 3.595 | 6,3 |
| screens/study | 132 | 2.712 | 4,9 |
| screens/notebook | 109 | 1.975 | 5,5 |
| screens/vault | 65 | 2.871 | 2,3 |
| graph/workspace | 54 | 1.504 | 3,6 |
| screens/settings | 48 | 1.337 | 3,6 |
| screens/sources | 37 | 729 | 5,1 |
| screens/exercise | 32 | 756 | 4,2 |
| screens/plan | 30 | 744 | 4,0 |
| screens/profile | 30 | 666 | 4,5 |
| altre (sotto 25 ciascuna) | 232 | ~5.700 | — |

Righe da `--per-file` (somma 22.623, non 24.746): le densità sono indicative. Esempi: impaginazione `app/activity.rs:56`
(colonna), `:61` (riga), `screens/review/side.rs:49` (inserto); superficie `app/activity.rs:131`,
`screens/audio/form.rs:120`; altro `graph/workspace/algebra.rs:249`.

## AD-11c — catene di Athena (F3) (2026-12-19)

Base: `catene.py --app athena` su alpha.18 (e128bbe9): 1.003 catene, 24.746 righe di vista, 4,1 ogni 100; traguardo 247.
Prove fatte senza build, su copie di `git archive HEAD` in `/tmp` (poi cancellate): `catene.py --riscrivi` due volte.

- **Codemod con passi esatti** (default, il solo che tiene 0 pixel): 1.003 → 973 (30 teste). Causa: Athena ha il rem a
  14,5 px, quindi `gap_1`/`gap_2`/`gap_3` valgono 3,625/7,25/10,875 px contro i 4/8/12 di `Space`. Anche KS3-22 lo
  aveva visto. Questo è il dato che decide tutto il resto.
- **Codemod con `--approssima`** (passi al più vicino, spostamenti ≤ 0,4 px per passo, quindi NON 0 pixel): 1.003 → 651
  (352 teste). Seconda passata: 0 (idempotente). Residuo non toccato 651: superficie 372, poi «dentro una fn che
  restituisce `Div`» 181, «ramo di match/if o tipo annotato» 41, `h_full` 9, Spacer con figli 7, resto ~41 (misure non
  letterali, `div()` vuoti, `top_N`/`pl_N`, stile in `when`).
- Le 372 superficie: 332 di solo testo (`text_dim` 62, `text_note` 57, `text_dim`+`text_size` 41, `font_weight` 37,
  `text_color` 32, il resto composti con `w(px)`/`min_w`/`flex_N`), 40 con sfondo/bordo/raggio. `riscrivi.py` salta
  tutta la classe (riga 192): non esiste una regola per il testo, ma `Text::inherit(..).ink(..).weight(..)` e
  `Text::caption(..).ink(Ink::Fg3)` sì (`text_note` = `Small` + `fg3`; `Caption` = `Small` + `fg2`).
- Canvas/paint: 25 file con `canvas(`/`paint(`, 99 catene dentro quei file (le prime: area3d/mod.rs 13, study/canvas/
  sim_area.rs 10, view.rs 9, dcl.rs 9, spike/quaderno.rs 8). Non sono tutte lecite: di layout attorno al canvas si
  riscrivono; lecite stimo ~30 (hit-box e strati sopra il canvas, `div()` senza metodi, posizioni da misura). Da
  contare a parte nella prima ondata che li incontra (`study`, `graph/workspace`).

### Classe → destino → catene

Due colonne: «atteso» = resa piena dei passi, «prudente» = resa ridotta (70% sul testo, 50% sulle firme). I numeri sotto
«firme», «testo» e «a mano» sono stime, non misure; quelli del codemod (352, 30) sono misurati.

| classe | catene | destino | tolte atteso | tolte prudente |
|---|---|---|---|---|
| riga, colonna, nudo, cornice, scorrimento, inserto, strato, spaziatore: testa nella tabella C2 | 352 | ondata `--approssima` (decisione D-1) | 352 | 352 |
| lo stesso, con passi esatti soli | 30 | ondata esatta (0 pixel) | (30) | (30) |
| impaginazione in `fn … -> Div` | 181 | ondata «firme»: `-> impl IntoElement`, poi codemod | 135 | 70 |
| impaginazione in ramo di match/if o tipo annotato | 41 | `.into_any_element()` o firma, poi codemod | 20 | 10 |
| impaginazione con `h_full`, Spacer con figli, `top_N`, misure non letterali | ~57 | a mano (`Frame`, `Spacer`); `h_full` è forma che manca (M-2) | 25 | 15 |
| impaginazione lecita (strati sul canvas, `div()` vuoto, posizione da misura) | ~32 | catena lecita, contata a parte | 0 | 0 |
| superficie di testo: `text_dim`, `text_color`→`Ink`, `font_weight`→`Weight` | ~126 | ondata testo: `Text::inherit(..).ink(..).weight(..)` (regola nuova del codemod, M-1) | 126 | 88 |
| superficie di testo: `text_note` | 57 | `Text::caption(..).ink(Ink::Fg3)` | 57 | 40 |
| superficie di testo con `text_size` | ~55 | forma che manca: taglia da `TypeScale` su `Text::inherit` (M-3) | 50 | 35 |
| superficie di testo composta (`w(px)`, `min_w`, `flex_N`, `role`, `font_family`) | ~94 | a mano: `Spacer`/`Frame` + `Text` | 55 | 38 |
| superficie con sfondo/bordo/raggio (puntini, barre, `on_click`) | 40 | a mano: `Dot`, `Card`, `Divider`, `Chip`… (`api.sh`) | 25 | 15 |
| superficie lecita (misure da dati, `relative`) | ~15 | catena lecita | 0 | 0 |

Somma: tolte 845 atteso (1.003 → ~158, 0,64 ogni 100: **sotto 247**), 663 prudente (→ ~340, 1,4 ogni 100: **non**
raggiunto). Lecite contate a parte: ~47. Senza D-1 (solo passi esatti) il codemod toglie 30 invece di 352: si resta
sopra 600, quindi il traguardo dipende dalla decisione D-1.

Decisioni e forme: **D-1** (proprietario) passi non esatti: accettare gli spostamenti di spaziatura (differenze elencate
una per una, non 0 pixel) oppure far coincidere `Space` con il rem di Athena (M-4). **M-1** regola testo in
`riscrivi.py`, **M-2** `Frame::fill_h`, **M-3** taglia su `Text`, **M-4** `Space` in rem: in
`handoff/f3-agenti/MANCA-ATHENA.md`. Le ondate KS4-01…KS4-24 sono in `athena:handoff/kosmos-2/voci.json` (una per
cartella, KS3-24 riaperta prima).

## B-04 — fotogrammi release dopo gpui-kit 1.1 (2026-12-25): non validi come confronto

Vetrina release su Xvfb + lavapipe, `KOSMOS_MOTION_LOOP=1`, 8 s, due giri, con **load 18 su 4 core** (altre build in corso). Media e p95 in ms:
Movimento 6,62 / 14,52 e 5,01 / 15,03; Grafici 9,13 / 21,33 e 5,44 / 15,14; Dati 10,00 / 24,44 e 12,21 / 26,79. I valori di prima (Movimento
1,95 ms, 166 fotogrammi) erano a macchina più libera: da qui non si deduce né una regressione né la sua assenza. **Da rifare a macchina scarica.**

Da capire: senza `KOSMOS_MOTION_LOOP` si contano 25-33 fotogrammi in 8 s, e non è misurato se cadono tutti nell'ingresso della pagina; col
profilo Lite (`KOSMOS_PROFILE=lite`) 2 in tutto, troppo pochi per una statistica. «Nessun fotogramma a schermo fermo» resta non provato in `Full`.
