# Ricerca: cosa rubare dalla comunità per portare Kosmos al livello «non ci credo che è Rust»

Data: 2026-11-11. Metodo: fonti primarie lette con WebFetch/WebSearch e codice locale di `gpui-pre-0.3.7`.
Ogni fatto ha il link in §8. «Non verificato» = non letto alla fonte o solo da fonti secondarie. Una nota di
partenza: nel file `presets/athena.rs` la scala è `text 14, text_sm 12.5, title 15, display 26` (non 13): il
rapporto `title/text` è 1,07, cioè titolo e corpo quasi non si distinguono. È questa la radice dell'effetto «piatto».

## 1. Sintesi: le 10 idee da rubare, in ordine di impatto

1. **Scala tipografica larga con ruoli semantici** (Tailwind: 12/14/16/18/20/24/30/36 px con interlinea propria;
   Material 3: display/headline/title/body/label). Per Athena: caption 11,5, small 13, body 14, lead 16, title 18,
   heading 22, display 32, con peso e tracking per ruolo. Cambia da sola l'impressione di gerarchia (§4).
2. **Griglia a 12 colonne vera**: è già possibile in GPUI con `grid_cols(12)` + `col_span(n)` (verificato nel sorgente:
   `repeat(12, minmax(0,1fr))`). Un modulo `Grid12` con span per classe di larghezza dà dashboard asimmetriche (8+4, 3+3+3+3) (§3).
3. **Layout intrinseco alla Every Layout** (Stack, Cluster, Sidebar, Switcher, Grid auto-fit, Cover, Center) misurato sul
   **contenitore**, non sulla finestra: `Container` che misura i propri bounds e passa una classe (`Compact/Medium/Wide`) ai figli (§3).
4. **Scala colore a 12 passi stile Radix**, generata in OKLCH da tre variabili (base, accento, contrasto) come Linear:
   superfici, hover, bordi e testo hanno un posto fisso nella scala; nel tema scuro i livelli si separano per luminosità e
   bordi in alpha, non per ombre (§4).
5. **Iconografia e densità**: ogni card di strumento, riga, intestazione e stato vuoto ha un'icona su `IconTile` con tinta di
   serie; la card dello strumento diventa icona + titolo + una riga di descrizione + chip della categoria (griglia di card come Wolfram/GeoGebra, non verificato).
6. **Campo completo alla Mantine/shadcn Field**: etichetta, descrizione sotto, tooltip «i», esempio come placeholder, errore;
   `ParamSpec` ha già `description`: renderla obbligatoria nel builder (non compila senza) (§2).
7. **Grafici da dashboard moderna** (Tremor/Recharts/egui_plot): sparkline, area con gradiente, anello/donut, heatmap a calendario,
   bar list, tracker a strisce, tooltip con linea guida; tutti come `plot::` virtualizzati e con i token di serie (§5).
8. **Hover card e tooltip ricchi con ritardi tarati** (Radix HoverCard: apertura 700 ms, chiusura 300 ms, collisioni, `data-side`),
   più breadcrumb/indietro e palette già presente (§6).
9. **Movimento a molla** (Motion: `visualDuration` + `bounce`), ingresso a cascata (stagger) e transizione di layout; GPUI ha
   `with_animation` con easing a chiusura, quindi la molla analitica si scrive in `Motion` senza dipendenze (§6).
10. **Metodo di fedeltà**: vetrina «componente × stato × tema» con baseline PNG su Xvfb e soglia per pixel+rapporto (modello Playwright
    `toHaveScreenshot`), più ricaricamento dei token da file in debug; `subsecond` solo come esperimento (§7).

## 2. Tabella per fonte: cosa prendere → come in Kosmos → priorità

Priorità: A = cambia l'impressione subito, B = serve per la complessità, C = rifinitura/esperimento.

| Fonte | Cosa prendere | Come riscriverlo in Kosmos | Pri |
|---|---|---|---|
| Tailwind `font-size` | scala 12/14/16/18/20/24/30/36/48 con interlinea per passo | `Type` nuovo in `tokens.rs`: ruoli `caption small body lead title heading display` ciascuno `{size, line_h, weight, tracking}`; `Shape::text` ecc. diventano alias | A |
| Radix Colors | 12 passi con uso fisso: 1-2 sfondi, 3-5 componenti (normale/hover/premuto), 6-8 bordi, 9-10 solido, 11-12 testo | `Palette::from_scale([Hsla;12], ...)`; mappa: `bg`=1, `surface`=2, `raised`=3, `hover`=4, `press`=5, `line`=6, `line_strong`=7-8, `primary`=9, `fg2`=11, `fg`=12 | A |
| Linear (redesign) | tema da 3 variabili (base, accento, contrasto) in LCH uniforme; Inter Display per i titoli | `Theme::generate(base, accent, contrast)` in OKLCH (crate `palette`/`oklab` o 40 righe a mano); contrasto alto = tema accessibile gratis | B |
| Every Layout | Stack, Cluster, Sidebar, Switcher, Grid, Cover, Center, Frame, Reel | moduli `layout::{Stack, Cluster, Sidebar, Switcher, AutoGrid, Cover, Center, Frame}` su `Container` (§3) | A |
| Mantine Input.Wrapper | etichetta + descrizione + errore + sezioni sinistra/destra + ordine configurabile | `LabeledField` ha già hint/errori; aggiungere `.example(..)` (placeholder), `.info(tooltip)`, `.left(el)/.right(el)` | A |
| shadcn/ui | composizione `Popover > Trigger + Content (Header, Title, Description)`; `Field/FieldGroup/FieldLabel` | `Popover` con slot `header/title/description`; `FieldGroup` per gruppi di `LabeledField` con spaziatura uniforme | B |
| Radix HoverCard/Tooltip | `openDelay` 700, `closeDelay` 300, `avoidCollisions`, `data-side` per animare dal lato giusto | `HoverCard::new(trigger, contenuto)` con ritardi da `Motion`; `Tooltip` con ritardo breve e riuso istantaneo fra vicini (skipDelay: **non verificato** in questa ricerca) | B |
| Zed `ui` (elenco file) | `Banner`, `Callout`, `Chip`, `ChoiceCard`, `CountBadge`, `DiffStat`, `Disclosure`, `Facepile`, `GradientFade`, `IndentGuides`, `KeybindingHint`, `Scrollbar`, `StickyItems`, `TabBar`, `TreeViewItem`, `RedistributableColumns` | prendere: `ChoiceCard` (scelta fra opzioni con descrizione), `GradientFade` (bordo che sfuma sotto liste scorrevoli), `StickyItems` (intestazioni di gruppo fisse), `KeybindingHint`, `RedistributableColumns` (colonne ridimensionabili, per `DataTable`), `CountBadge`; `LabelSize` non verificato | B |
| gpui-component | 75+ componenti; Dock (pannelli, schede trascinabili, serializzazione), tabelle virtualizzate, grafici integrati, `story` (galleria), test headless con input simulato, feature `inspector` | già base di Kosmos; da attivare: `inspector` in debug (ispezione elementi), test headless per le interazioni, `Dock` per Workbench avanzato. Descriptions/form come moduli distinti: **non trovati** nel README | B |
| Dioxus `subsecond` | hot patch di funzioni Rust su Linux/macOS/Windows | esperimento (§7) | C |
| Slint | live preview del `.slint` con l'app in esecuzione (`SLINT_LIVE_PREVIEW=1`, `slint-viewer --auto-reload`) | modello per il ricaricamento dei token da file (§7); il linguaggio dichiarativo non è trasferibile | B |
| egui_plot | catalogo di item: Line, Points, BarChart, BoxPlot, Polygon, Heatmap, FilledArea, Arrows, PlotImage, Text, Span, HLine/VLine; legenda, formatter delle coordinate, cursori | elenco di `SeriesStyle` per `plot::`: `Area`, `Bars`, `Heat`, `Span`, `HLine/VLine`, `Arrows`; cursore con coordinate (§5) | B |
| Tremor | Area, Bar, Combo, Bar List, Category Bar, Donut, Line, Progress Bar, Progress Circle, Spark Chart, Tracker | corrispondenti in `plot::` e `components::` (§5) | A |

## 3. Layout: superare i limiti di GPUI

**Stato verificato** (`gpui-pre-0.3.7`): `grid_cols(n)` = `repeat(n, minmax(0, 1fr))`, `col_span`/`row_span`,
`flex_wrap`, `flex_basis`, `min_w/max_w`. Taffy ha tracce arbitrarie (`grid_template_columns`, `grid_auto_*`,
`minmax`, `repeat`, aree), ma GPUI non le espone: `Style` ha solo `grid_cols: Option<GridTemplate{repeat, min_size}>`.
La modifica a monte (esporre `GridTemplate` generico) richiederebbe una patch a GPUI: non è nella strada decisa.

1. **Griglia a 12 colonne.** `Grid12::new().gap(Space::s4)` con figli `.span(n)` (`grid_cols(12)` + `col_span(n)`),
   anche per classe: `.span([(Compact,12),(Medium,6),(Wide,4)])`. Con 12 si ottengono 6+6, 8+4, 4+4+4, 3+3+3+3, 9+3.
   Colonne con `minmax(0,1fr)`: serve `min_w_0` sui figli con testo lungo (problema classico di CSS grid).
2. **Tracce fisse / «sidebar» senza fr.** Pannello a larghezza fissa + resto: flex, non grid. `Sidebar::new(side_px, contenuto)`:
   `flex_row` con lato `w(px).flex_none()` e contenuto `flex_1().min_w(0)`. 3. **Auto-fill/auto-fit.** Non c'è in GPUI; `CardGrid` oggi conta le colonne dalla finestra. Con la larghezza del contenitore `W`,
   `n = max(1, floor((W + gap) / (min_card + gap)))` e poi `grid_cols(n)`: è l'equivalente di
   `repeat(auto-fit, minmax(min, 1fr))` (Every Layout descrive Grid come `flex: 1 1 20rem` con wrap).
4. **Switcher** (Every Layout): riga che diventa colonna sotto una soglia, senza media query. In CSS usa
   `flex-basis: calc((soglia - 100%) * 999)`; in GPUI manca `calc`, quindi: `Switcher::new(soglia_px)` legge la larghezza del
   contenitore e sceglie `flex_row` o `flex_col`. Stessa logica per `Sidebar` (lato + contenuto che va a capo se il
   contenuto scende sotto il 50%).
5. **Cluster, Stack, Center, Cover, Frame, Reel.** Mappa diretta: `Stack` = `flex_col + gap`; `Cluster` = `flex_row + flex_wrap + gap + items_center`;
   `Center` = `max_w(px) + mx_auto`; `Cover` = colonna a `h_full` con un figlio `flex_1` centrato; `Frame` = rapporto fisso
   (`aspect_ratio`, da verificare in GPUI); `Reel` = riga con scroll orizzontale. Sono 8 piccoli moduli: danno ai subagenti un vocabolario
   (`Stack` invece di `div().flex().flex_col().gap_3()`).
6. **Misura del contenitore.** Il problema vero (già nei residui di `PIANO.md`: «CardGrid/Page contano le colonne dalla finestra»).
   GPUI ha le query sul contenitore nel sorgente (`container_query`, verificato 2026-11-24: `Grid` e `Dashboard` le usano; la
   ricerca originale le dava per assenti). Disegno proposto allora, superato da quello nativo: `Container::new(id)` è un `Element` che dopo il paint scrive la larghezza in
   un'`Entity<Width>`; se la **classe** (`Compact < 560`, `Medium < 960`, `Wide`) cambia, chiama `window.refresh()`. La classe, non il pixel,
   evita i cicli: un frame di ritardo solo al cambio di classe. Soglie in `Shape` (`compact_below` esiste già).
## 4. Tipografia e colore: valori proposti per il preset

**Tipografia** (px; interlinea in px; Geist). Base: Tailwind (verificato: xs 12/16, sm 14/20, base 16/24, lg 18/28, xl 20/28, 2xl 24/32,
3xl 30/36, 4xl 36/40). Material 3 nominato per i ruoli, valori non verificati.

| Ruolo | size / line | peso | tracking | uso |
|---|---|---|---|---|
| caption | 11,5 / 16 | 500 | +0,02 em | etichette di tabella, eyebrow (maiuscoletto), unità |
| small | 13 / 18 | 400 | 0 | secondario, note di campo |
| body | 14 / 20 | 400 | 0 | corpo, righe, campi |
| lead | 16 / 24 | 400 | 0 | introduzione di pagina, risposte del tutor |
| title | 18 / 26 | 600 | −0,01 em | titolo di card/sezione |
| heading | 22 / 28 | 600 | −0,015 em | titolo di pagina |
| display | 32 / 38 | 650 | −0,025 em | numeri-eroe, saluto di «Oggi» |

Rapporto fra ruoli adiacenti ≥ 1,2 (oggi 1,07). Cifre tabulari per tabelle e metriche (supporto in GPUI non verificato).

**Colore.** Usare i 12 passi Radix come contratto d'uso (verificato) e Geist come conferma (10 passi con gli stessi ruoli).
Per il tema scuro Athena (da calibrare con screenshot, i valori sono punti di partenza, non misurati):

| Passo | Token Kosmos | Scuro (L OKLCH ≈) | Note |
|---|---|---|---|
| 1 | `desk` | 0,14 | sfondo finestra |
| 2 | `bg` | 0,17 | sfondo contenuto |
| 3 | `surface` | 0,20 | card |
| 4 | `raised` / hover | 0,23 | card sollevata, riga in hover |
| 5 | `press` | 0,26 | premuto/selezionato |
| 6 | `line` | bianco alpha 8% | bordi di card (1 px) |
| 7-8 | `line_strong` | bianco alpha 14-20% | campi, focus ring (accento) |
| 9 | `primary` | accento saturo | bottone primario |
| 10 | `primary` hover | +0,03 L | |
| 11 | `fg2` | 0,72 | testo secondario, contrasto ≥ 4,5:1 su `surface` |
| 12 | `fg` | 0,96 | testo primario (mai bianco puro) |

Tecniche di contrasto (Linear verificato; Vercel/Raycast no): salti regolari di luminosità fra superfici (3-4 punti L), bordi in alpha, testo primario non puro, un solo accento saturo per vista, serie con uguale luminosità (OKLCH uniforme). Il test AA dei preset resta il cancello.

**Spaziature**: scala a 4 px (4, 8, 12, 16, 24, 32, 48); padding di card 20; nel tema scuro bordo alpha + luce interna 1 px al posto di ombre grandi.

## 5. Grafici

Obiettivo: ciò che un dashboard React ha di serie, nel `plot::`/`components::` di Kosmos, tutto con i token `series(i)` e senza
allocazioni per fotogramma.

| Pezzo | Fonte | Disegno in GPUI | Pri |
|---|---|---|---|
| `Sparkline` (linea nuda 24-32 px, ultimo punto evidenziato) | Tremor Spark Chart | `plot::paint::stroke` + pallino finale; dentro `MetricTile::trend` (esiste `trend`) | A |
| `AreaSeries` con gradiente verticale | Tremor Area, Recharts | `fill_polygon` + sfumatura da `series(i)` ad alpha 0; GPUI ha sfondi `linear_gradient` per i quad, ma per i path **non verificato**; ripiego: strisce verticali di quad con gradiente | A |
| `Donut`/`ProgressRing` multi-segmento con valore al centro | Tremor Donut, Progress Circle | archi con `PathBuilder`; `ProgressRing` esiste, estendere a segmenti | A |
| `CalendarHeatmap` (settimane × giorni, 5 livelli) | contributi di GitHub (non letto: **non verificato**), egui_plot `Heatmap` | griglia di quadrati `r_xs`, livelli = `soft(c)` a 5 alpha; tooltip per cella; per lo studio quotidiano di «Oggi» | A |
| `Tracker` (strisce di stato giornaliero) | Tremor Tracker | riga di quadratini `Tone` con tooltip; per ripasso/streak | B |
| Tooltip a crosshair con tutte le serie | Recharts, egui_plot (formatter delle coordinate, `Cursor`) | linea guida verticale + `Popover` mini con valori tabulari; già c'è pan/zoom | A |

Assi con 4-5 tacche, griglia `line` alpha 6%, ingresso 400-600 ms con `ease_out_quint`.

## 6. Interazione e movimento

- **HoverCard** (Radix, verificato): apertura 700 ms / chiusura 300 ms di default, `avoidCollisions`, il lato effettivo (`data-side`)
  è esposto per animare dal verso giusto, accessibile solo a vedenti con mouse (non sostituisce il contenuto). In Kosmos: `HoverCard`
  per anteprima di una fonte, di una formula, di un tratto del profilo (con «perché» e prova). Ritardo da `Motion`.
- **Molle**: Motion (ex Framer) definisce la molla con `stiffness/damping/mass` oppure con `visualDuration` + `bounce` (default 0,25;
  `bounce` 0 = smorzamento critico); l'interfaccia a durata+rimbalzo è la più facile per chi non è fisico. In GPUI
  `Animation::with_easing` accetta una chiusura `f32 → f32`, quindi: `Motion::spring(duration, bounce) -> impl Fn(f32)->f32` con la
  soluzione analitica dell'oscillatore smorzato normalizzata. Limite: nessuna velocità ereditata se l'animazione è interrotta (Motion lo fa).
  Valori di partenza: UI generica 0,35 s bounce 0; popover 0,3 s bounce 0,15; solo elementi «giocosi» (completamento) bounce 0,3.
- **Cascata**: ritardo 30-40 ms per elemento (max 8) al primo ingresso di `CardGrid`/liste. **Navigazione**: `Breadcrumb` e «indietro» nel `PageHeader` (nessuna fonte primaria letta).

## 7. Metodo di fedeltà e ciclo veloce

**Fedeltà.**
- Zed ha un runner di test visivi (`zed_visual_test_runner`, baseline rigenerabili con `UPDATE_BASELINE=1`) che cattura con
  `Window::render_to_image()` su texture Metal; il caso Zed è **macOS** e nei test con la piattaforma reale `run_until_parked`
  guida solo l'executor di background: i task di primo piano (tooltip) possono non partire (piani di Zed). Non è trasferibile a Linux.
  Lo `storybook` di Zed è stato rimosso (sostituito da `component_preview`): non esiste più un modello da copiare. gpui-component
  ha una galleria (`story`) e test di integrazione headless con puntatore e tastiera simulati.
- Kosmos ha già la strada giusta: vetrina + screenshot Xvfb + revisione. Passi mancanti, nell'ordine:
  1. una pagina «stati» per componente (`normale/hover/premuto/disabilitato/errore/vuoto/caricamento`) × 2 temi, generata da
     una sola tabella di casi, così ogni componente nuovo entra nella griglia di screenshot senza lavoro extra;
  2. **baseline PNG** in `docs/screenshots/base/` e un `cargo xtask shots --confronta` che segna differenze con la regola di
     Playwright: soglia per pixel (default 0,2 in spazio YIQ) più rapporto massimo di pixel diversi (esempio comune 0,01); le
     baseline sono **per piattaforma** (rendering diverso fra OS e GPU, come avverte Playwright). Unica piattaforma: Xvfb+llvmpipe di
     build-server, quindi baseline stabili. Libreria di confronto in Rust: **non valutata** (candidati da cercare: `image-compare`, `dssim`);
  3. screenshot a **tre larghezze** (compatta, media, larga) per provare le classi di contenitore del §3;
  4. un test «contrasto e scala» già esistente resta il cancello per i preset.
**Ciclo veloce.**
- **Token da file in debug.** Slint ricarica il `.slint` mentre l'app gira (`SLINT_LIVE_PREVIEW=1`, `slint-viewer --auto-reload`: verificato);
  Makepad idem (fonti comunitarie). Equivalente per Kosmos senza JIT: `KOSMOS_TOKENS=tema.toml` letto con un watcher, che sostituisce
  il `Theme` globale e fa `refresh` delle finestre. Si itera su colori, scala tipografica, raggi e movimento **senza ricompilare**, che è
  l'80% della rifinitura visiva. Il caricatore va in `presets/` (compatibile con `style_guard`) e solo con `cfg(debug_assertions)`.
- **Dioxus `subsecond`** (docs ufficiali): tabella di salti, solo con `debug_assertions`; patcha **solo il crate «tip»** (dove sta `main.rs`),
  i cambi in altri crate del workspace sono ignorati; niente cambi di layout di struct; i thread-local si azzerano; l'integrazione
  richiede `apply_patch` e un patcher (la CLI di Dioxus; non c'è un patcher autonomo documentato). Per GPUI: i `render` delle viste stanno in
  Kosmos (lib), quindi non verrebbero patchati; dovrebbe essere l'esempio/app a contenere le viste, con un wrapper `subsecond::call` attorno al
  `render` e `cx.notify()` dopo ogni patch. **Non provato**: una prova di fattibilità costa ~mezza giornata; valore alto solo se i token
  da file non bastano. Raccomandazione: prima i token da file, `subsecond` dopo la misura.
- **Inspector** di gpui-component (feature `inspector`, verificata nell'elenco delle feature): attivarla nelle vetrine in debug per
  vedere bounds e stili dell'elemento sotto il mouse.

## 8. Fonti

- Every Layout, Switcher: https://every-layout.dev/layouts/switcher/ · elenco dei layout: https://every-layout.dev/layouts
- Radix Colors, scala a 12 passi: https://www.radix-ui.com/colors/docs/palette-composition/understanding-the-scale
- Radix HoverCard: https://www.radix-ui.com/primitives/docs/components/hover-card
- Tailwind font-size: https://tailwindcss.com/docs/font-size
- Material 3: https://m3.material.io/styles/typography/type-scale-tokens
- Linear, redesign (LCH, tre variabili): https://linear.app/now/how-we-redesigned-the-linear-ui
- Vercel Geist colori: https://examples.vercel.com/geist/colors · https://vercel.com/geist
- Mantine Input: https://mantine.dev/core/input/
- Motion (molle): https://motion.dev/docs/react-transitions
- Tremor visualizzazioni: https://www.tremor.so/docs/visualizations/progress-circle
- egui_plot: https://docs.rs/egui_plot/latest/egui_plot/
- gpui-component: https://github.com/longbridge/gpui-component
- Zed `ui` componenti: https://github.com/zed-industries/zed/tree/main/crates/ui/src/components
- Zed storybook rimosso: https://git.secluded.site/zed/commit/1391918bc705c7b67816c86b612d519f7b535529
- Dioxus subsecond: https://docs.rs/subsecond/latest/subsecond/
- Slint: https://docs.slint.dev/latest/docs/slint/guide/tooling/live-preview/
- Taffy `Style` (griglia): https://docs.rs/taffy/latest/taffy/style/struct.Style.html
- Playwright: https://playwright.dev/docs/api/class-snapshotassertions
- Codice locale: `gpui-pre-0.3.7/src/{styled,style,taffy}.rs`, `src/elements/animation.rs`.

- Altri: Zed test visivi https://git.secluded.site/zed/commit/8c0b088366545e5050711066a4be666266f28110 · Freya https://github.com/marc2332/freya · Desmos https://help.desmos.com/hc/en-us/articles/45626286213517-Desmos-Notebook-User-Guide · Makepad (comunitaria) https://publish.obsidian.md/makepad-docs

**Non verificato**: valori M3, Raycast, Observable Plot/visx/Recharts, contributi GitHub, iced, Vizia, Xilem, Radix Tooltip `skipDelay`, gradienti su path, cifre tabulari e `aspect_ratio` in GPUI, pattern Wolfram/GeoGebra, tempi di `subsecond` su GPUI, valori OKLCH di §4 (da calibrare).
