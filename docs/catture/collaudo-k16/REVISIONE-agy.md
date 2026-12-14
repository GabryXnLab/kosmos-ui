# Seconda Revisione UI/UX — Vetrina Kosmos (`collaudo-k16`)

Il salto di qualità rispetto al primo giro è netto: lo sblocco di `content_max_w` a `1440 px`, la barra filtri/legenda del Calendario, il nuovo `Banco v2`, la ricerca con `MarkedText`, la scala tipografica allineata sulla baseline e i campioni di superficie su fondo `desk` hanno cambiato volto alla vetrina. Su **16 punti ALTA** della prima revisione, **11 sono risolti** e **5 sono parzialmente risolti** (con alcune regressioni introdotte dalle correzioni stesse, come la collisione nel `RadialBar` della Hero e la spaziatura della virgola in `Geist Mono` a corpo `display`).

---

## 1. Verifica dei 16 Punti ALTA Precedenti

1. **[S1 — Layout Globale `content_max_w`]** → **RISOLTO**
   - **Cosa si vede**: In [athena.rs](crates/kosmos/src/presets/athena.rs#L94) `content_max_w` è ora `px(1440.)` e in [metric.rs](crates/kosmos/src/plot/metric.rs#L94) `MetricTile::MIN_W` è `152.0`. In [dashboard-scuro.png](docs/catture/collaudo-k16/dashboard-scuro.png), [dashboard-chiaro.png](docs/catture/collaudo-k16/dashboard-chiaro.png) e [dashboard-mono.png](docs/catture/collaudo-k16/dashboard-mono.png) i 4 KPI stanno finalmente su **una sola riga `1×4`** e tutte le pagine sfruttano i `1280 px` senza bande vuote laterali. *(Nota: allineare per coerenza anche `content_max_w` in [mono.rs](crates/kosmos/src/presets/mono.rs#L94), rimasto a `px(1080.)`).*

2. **[S2 / M1 — Bordo `1px` sulle Card e Card annidate in Tema Chiaro]** → **PARZIALE**
   - **Cosa si vede**: In [card.rs](crates/kosmos/src/components/card.rs#L128-L134) il bordo `.border_1().border_color(p.line)` è sempre attivo, il padding usa `card_pad: Some(px(20.))` e `r_xl` è `px(24.)`. In [movimento-chiaro.png](docs/catture/collaudo-k16/movimento-chiaro.png) la prima card interna (*"Card cliccabile: il velo sale in `fast`"*) usa ora `Level::Raised` (`#EEF1F6`) ed è ben visibile. **Restano però bianco `#FFFFFF` su bianco `#FFFFFF`** sia le 8 card di `CardGrid` (*"Card 1" .. "Card 8"*) sia le 3 `MetricTile` (*"Numeri che contano"*) in [movimento-chiaro.png](docs/catture/collaudo-k16/movimento-chiaro.png), perché [grid.rs](crates/kosmos/src/modules/grid.rs#L103) e [metric.rs](crates/kosmos/src/plot/metric.rs#L191) cablano `Level::Surface` / `p.surface` senza possibilità di passare `Level::Raised` quando sono annidati dentro una `Card`.

3. **[S3 / K2 — `CardAura` e sezione «Aura e alone»]** → **RISOLTO**
   - **Cosa si vede**: In [card.rs](crates/kosmos/src/components/card.rs#L140-L150) l'aura è contenuta da `.overflow_hidden()`, `.max_h_full()` e `.rounded(Shape::inner(s.r_xl, px(1.)))`. In [dashboard-scuro.png](docs/catture/collaudo-k16/dashboard-scuro.png) e [dashboard-chiaro.png](docs/catture/collaudo-k16/dashboard-chiaro.png) lo stacco a gradino è sparito e in [colore.rs](crates/kosmos/examples/vetrina/colore.rs#L58-L60) le 3 card hanno `.fill().min_h(px(136.)).level(Level::Raised)` senza più sbordature sugli angoli.

4. **[D1 — Dashboard KPI & `MetricTile`]** → **PARZIALE**
   - **Cosa si vede**: In [dashboard-scuro.png](docs/catture/collaudo-k16/dashboard-scuro.png) e [dashboard-chiaro.png](docs/catture/collaudo-k16/dashboard-chiaro.png) i 4 KPI sono in riga `1×4`, le sparkline hanno tinta di serie + area sfumata + pallino finale, il delta è una `Pill` allineata a destra del valore e il 4° KPI è popolato. **Resta però un disallineamento evidente d'altezza**: la 2ª card (**`Serie · 12 giorni`**, che ha `.bar(Some(86))` alta `3 px` invece della sparkline alta `36 px`) è **~38 px più bassa** delle altre 3 card KPI della stessa riga, lasciando un gradino vuoto sotto di sé. Inoltre il 4° KPI mostra uno spazio anomalo attorno alla virgola (`8 , 2` e `+1 , 2`, vedi Punto Nuovo **N1**).

5. **[D2 — Dashboard Hero Card]** → **PARZIALE (con regressione visiva)**
   - **Cosa si vede**: In [dashboard-scuro.png](docs/catture/collaudo-k16/dashboard-scuro.png), [dashboard-chiaro.png](docs/catture/collaudo-k16/dashboard-chiaro.png) e [dashboard-mono.png](docs/catture/collaudo-k16/dashboard-mono.png) la sotto-card *"RIPRENDI DA IERI, 18:40"* è presente e ben strutturata, ma **il doppio anello in alto a destra (`self.anelli`) è rotto**:
     1. In [examples/vetrina/dashboard.rs](crates/kosmos/examples/vetrina/dashboard.rs#L100-L102) `RadialBar` è chiuso in `w(px(156.)).h(px(156.))`. Poiché `Round::render` ([round.rs](crates/kosmos/src/plot/chart/round.rs#L165-L185)) disegna già dentro quei `156 px` la propria legenda su 2 righe (`— Tempo trascorso`, `— Padronanza`), al canvas restano solo `~100 px` (`r_in` dell'anello interno = `12 px`, diametro interno `24 px`): il testo centrale **`"27"` / `"giorni"` collide e si stampa sopra l'anello blu interno**, diventando illeggibile.
     2. La legenda compare **due volte**: sopra l'anello (generata da `RadialBar`) e sotto l'anello (le due `Pill` in [dashboard.rs](crates/kosmos/examples/vetrina/dashboard.rs#L101-L102)).
     3. L'altezza eccessiva della Hero spinge l'intera sezione principale (*Padronanza nel tempo*) **fuori dal bordo inferiore della finestra** in [dashboard-scuro.png](docs/catture/collaudo-k16/dashboard-scuro.png) e [dashboard-chiaro.png](docs/catture/collaudo-k16/dashboard-chiaro.png).

6. **[C1 — Calendario Settimanale: troncamento eventi]** → **PARZIALE**
   - **Cosa si vede**: In [calendario-scuro.png](docs/catture/collaudo-k16/calendario-scuro.png) e [calendario-chiaro.png](docs/catture/collaudo-k16/calendario-chiaro.png) `card_fit` toglie l'icona quando `cols > 1`, ma **restano due problemi strutturali in [week.rs](crates/kosmos/src/modules/calendar/week.rs#L14-L19) e [week.rs](crates/kosmos/src/modules/calendar/week.rs#L344-L347)**:
     1. `MIN_HOUR_H` vale `40.0`, quindi ogni evento da **1 ora** (es. *Gruppo di studio* 09:30–10:30, *Ripasso: matrici* 10:00–11:00, *Ripasso: cinematica* 16:00–17:00) è alto `h = 38 px`, che è **minore di `CARD_TIME` (`44 px`)**! Di conseguenza per tutti gli eventi da 60 minuti `h >= CARD_TIME` è `false`, `.line_clamp(2)` non scatta mai, l'orario viene omesso e i titoli restano troncati su 1 riga sola (**`"Grup..."`**, **`"Ripasso: ma..."`**, **`"Ripasso: cin..."`**).
     2. Negli eventi affiancati da 2 ore (Lunedì 9 e Giovedì 12), `"Analisi 1"` a `13 px` (`ty.small`) va a capo come **`"Analisi"` / `"1"`** (una cifra sola a capo), spingendo `"09:00..."` e **`"Aula..."` a tagliarsi a metà contro il bordo inferiore della card**.

7. **[C2 — Calendario Barra Filtri e Legenda]** → **RISOLTO**
   - **Cosa si vede**: In [calendario-scuro.png](docs/catture/collaudo-k16/calendario-scuro.png) e [calendario-chiaro.png](docs/catture/collaudo-k16/calendario-chiaro.png) la barra secondaria ([filters.rs](crates/kosmos/src/modules/calendar/filters.rs#L27-L75)) mostra i 4 chip materia a sinistra e i 3 campioni di legenda (*Lezione*, *Studio*, *Esame*) a destra.

8. **[A1 — Agenda / Timeline «Tre tipi di voce»]** → **RISOLTO**
   - **Cosa si vede**: In [agenda-chiaro.png](docs/catture/collaudo-k16/agenda-chiaro.png) e [agenda-scuro.png](docs/catture/collaudo-k16/agenda-scuro.png) il riquadro *"Tre tipi di voce"* usa una vera `Timeline` con i 3 stili distinti (`Block`, `Outline` tratteggiato, `Emphasis` con fondo pieno, anello oro `2 px` e testo ad alto contrasto). Risolti anche l'orario senza trattino negativo e l'allineamento dei bottoni ghost `"Apri appunti"` / `"Ripassa"`.

9. **[L1 — Launcher Ricerca Sfocata e `MarkedText`]** → **RISOLTO**
   - **Cosa si vede**: In [tool_grid/plan.rs](crates/kosmos/src/modules/tool_grid/plan.rs#L64-L68) `fuzzy_score` (sottosequenza) è limitato a `t.name`, mentre `summary`, `category_name` ed `example` richiedono `substring_score` (sottostringa contigua), eliminando i falsi positivi; in [tool_grid/cards.rs](crates/kosmos/src/modules/tool_grid/cards.rs#L11-L15) `MarkedText` evidenzia i match.

10. **[L2 — Launcher Troncamento Titoli Card]** → **RISOLTO**
    - **Cosa si vede**: In [launcher-scuro.png](docs/catture/collaudo-k16/launcher-scuro.png), [launcher-chiaro.png](docs/catture/collaudo-k16/launcher-chiaro.png) e [launcher-mono.png](docs/catture/collaudo-k16/launcher-mono.png) tutti i titoli (*Equazioni differenziali*, *Polinomio di Taylor*, *Calcolo con le matrici*, *Studio di funzione*) entrano per intero senza troncamenti `...`.

11. **[G1 — Grafico 2D `Plot`: sfondo canvas e legenda]** → **RISOLTO**
    - **Cosa si vede**: In [banco-chiaro.png](docs/catture/collaudo-k16/banco-chiaro.png) e [banco-v2-chiaro.png](docs/catture/collaudo-k16/banco-v2-chiaro.png) ([plot/render.rs](crates/kosmos/src/plot/render.rs#L137-L197)) il canvas usa `p.bg` (`#F5F7FA` invece del grigio scuro `p.desk`) e la legenda ha un riquadro `p.surface.opacity(0.88)` con bordo `1px` `p.line`.

12. **[G2 — `RadialBar`: margine radiale e legenda]** → **RISOLTO**
    - **Cosa si vede**: In [grafici-1.png](docs/catture/collaudo-k16/grafici-1.png) e [grafici-2.png](docs/catture/collaudo-k16/grafici-2.png) ([arcs.rs](crates/kosmos/src/plot/chart/arcs.rs#L55-L59)) `RING_MARGIN = 6.` evita qualsiasi taglio dell'anello esterno e la legenda a 4 voci sopra gli anelli è chiara e cliccabile.

13. **[G3 — `MetricTile` in Preset `mono` (`0,31 %`)]** → **RISOLTO**
    - **Cosa si vede**: In [grafici-mono.png](docs/catture/collaudo-k16/grafici-mono.png) ([metric.rs](crates/kosmos/src/plot/metric.rs#L48-L50)) la card *Errori* mostra correttamente **`0,31 %`** (e *Throughput* `1285 req/s`).

14. **[B1 — Banco / Workbench: Readout, Console e taglio Ispettore]** → **PARZIALE**
    - **Cosa si vede**: In [banco-scuro.png](docs/catture/collaudo-k16/banco-scuro.png) e [banco-chiaro.png](docs/catture/collaudo-k16/banco-chiaro.png) i 3 Readout (`Periodo`, `Smorzamento relativo ζ`, `Regime`) hanno ora la stessa altezza e il nuovo [banco-v2-scuro.png](docs/catture/collaudo-k16/banco-v2-scuro.png) / [banco-v2-chiaro.png](docs/catture/collaudo-k16/banco-v2-chiaro.png) è eccellente. **Tuttavia, in basso a sinistra di [banco-scuro.png](docs/catture/collaudo-k16/banco-scuro.png) e [banco-chiaro.png](docs/catture/collaudo-k16/banco-chiaro.png), la `Card` dell'ispettore è ancora tagliata sul fondo** (la parola `"grafico."` tocca l'ultimo pixel e il bordo inferiore della card sparisce fuori quadro), perché in [workbench/render.rs](crates/kosmos/src/modules/workbench/render.rs#L50) `Card::new()` non ha `.h_full().min_h_0().overflow_hidden()`, quindi si espande oltre il contenitore invece di far scorrere `#wb-inspector`. Analogamente in [banco-v2-scuro.png](docs/catture/collaudo-k16/banco-v2-scuro.png) `div().h(px(900.))` ([banco_v2.rs](crates/kosmos/examples/vetrina/banco_v2.rs#L122)) eccede l'altezza finestra (`860 px`) tagliando a metà la riga `"concavità verso l'alto, Δ = 16"`.

15. **[T1 — Tipografia: tabella Ruoli e baseline]** → **RISOLTO**
    - **Cosa si vede**: In [tipografia-scuro.png](docs/catture/collaudo-k16/tipografia-scuro.png) e [tipografia-chiaro.png](docs/catture/collaudo-k16/tipografia-chiaro.png) ([tipografia.rs](crates/kosmos/examples/vetrina/tipografia.rs#L11-L22)) i ruoli sono allineati sulla baseline con divisori `1px` e specifiche `size/lh · weight`.

16. **[K1 — Colore: Livelli di Superficie in Tema Chiaro]** → **RISOLTO**
    - **Cosa si vede**: In [colore-chiaro.png](docs/catture/collaudo-k16/colore-chiaro.png) ([colore.rs](crates/kosmos/examples/vetrina/colore.rs#L38-L51)) i 5 campioni poggiano su fondo `p.desk` con `Elevation::Card` su `surface` ed `Elevation::Float` su `float`, rendendo tutti i 5 gradini chiaramente distinguibili.

---

## 2. Punti ALTA Nuovi (Introdotti dalle Correzioni o Non Visti Prima)

### N1. Spazio bianco anomalo attorno alla virgola nei numeri in `Geist Mono` (`8 , 2`, `1 , 4`, `1.284 , 6`, `+1 , 2`)
- **Gravità**: **ALTA**
- **Dove**:
  - [dashboard-chiaro.png](docs/catture/collaudo-k16/dashboard-chiaro.png) e [dashboard-scuro.png](docs/catture/collaudo-k16/dashboard-scuro.png) (4° KPI: `8 , 2 h` e pillola `↑ +1 , 2`)
  - [banco-chiaro.png](docs/catture/collaudo-k16/banco-chiaro.png) e [banco-scuro.png](docs/catture/collaudo-k16/banco-scuro.png) (Readout: `1 , 4 s` e `0 , 07`)
  - [grafici-chiaro.png](docs/catture/collaudo-k16/grafici-chiaro.png) e [grafici-scuro.png](docs/catture/collaudo-k16/grafici-scuro.png) (`1.284 , 6`, `0 , 31`, `↓ -3 , 2`, `↑ +0 , 05`, tooltip `42 , 47`)
  - Codice: [metric.rs](crates/kosmos/src/plot/metric.rs#L215), [metric.rs](crates/kosmos/src/plot/metric.rs#L223), [athena.rs](crates/kosmos/crates/kosmos/src/presets/athena.rs#L211)
- **Problema osservato**:
  - Nel font `Geist Mono`, il glifo della virgola `,` (e del punto `.`) occupa un'intera cella monospazio (`0.6 em` ≈ `18 px` a corpo `30 px`) con la virgola disegnata al centro/sinistra e un enorme vuoto ai lati. Di conseguenza `8,2` si legge come **`8 , 2`** (sembra quasi una coppia di numeri separati da virgola!).
  - La riprova è in [dashboard-mono.png](docs/catture/collaudo-k16/dashboard-mono.png) e [grafici-mono.png](docs/catture/collaudo-k16/grafici-mono.png): poiché [mono.rs](crates/kosmos/src/presets/mono.rs#L211) ha `metric_value_mono: false`, lì il valore usa `Geist` e **`8,2`** / **`0,31`** sono compatti e perfetti! Anche in [tipografia-scuro.png](docs/catture/collaudo-k16/tipografia-scuro.png) (`Text::numeric`, che usa `Geist` + `.tabular()`) `1 234,56` e `1 111,11` hanno cifre tabulari di larghezza identica ma punteggiatura proporzionale stretta.
- **Correzione concreta**:
  - In [athena.rs](crates/kosmos/src/presets/athena.rs#L211) impostare `metric_value_mono: false` e in [metric.rs](crates/kosmos/src/plot/metric.rs#L215) applicare sempre `.tabular()` (`font-variant-numeric: tabular-nums` su `Geist`) quando `!textual`: in questo modo tutte le cifre `0..9` restano rigorosamente tabulari (nessun jitter durante `CountUp`), ma la virgola decimale non apre una voragine di `18 px`.
  - Analogamente, per la `Pill` del delta in [metric.rs](crates/kosmos/src/plot/metric.rs#L223) e i valori del tooltip in [plot/chart/shared.rs](crates/kosmos/src/plot/chart/shared.rs#L77), usare `.tabular()` sul font UI (`Geist`) invece di `.mono(true)` / `.font_family(mono)`.

### N2. `BarChart` con linea di riferimento: la linea tratteggiata taglia a metà le etichette numeriche sopra le barre (`11`, `10`, `11`)
- **Gravità**: **ALTA**
- **Dove**:
  - [grafici-2.png](docs/catture/collaudo-k16/grafici-2.png) e [grafici-3.png](docs/catture/collaudo-k16/grafici-3.png) (grafico *"BarChart con media tratteggiata: ripassi dei prossimi 14 giorni"*, barre di `Sab = 11`, `Gio = 10`, `Mar = 11`)
  - Codice: [plot/chart/bars.rs](crates/kosmos/src/plot/chart/bars.rs#L375-L402)
- **Problema osservato**:
  - Quando una barra ha un valore leggermente inferiore alla `reference` (`media 12`), l'etichetta del valore sopra la barra (`area.origin.y + px(at) - ink.size * 1.5` in [bars.rs](crates/kosmos/src/plot/chart/bars.rs#L397)) cade esattamente alla quota `y` della linea tratteggiata gialla (`media 12`), che **attraversa orizzontalmente a metà le cifre `"11"`, `"10"` e `"11"`**.
- **Correzione concreta**:
  - In [plot/chart/bars.rs](crates/kosmos/src/plot/chart/bars.rs#L389-L402), prima di disegnare l'etichetta `label` sopra una barra verticale (o quando `| (at - ink.size * 0.85) - ref_y | < ink.size * 0.8`), disegnare dietro il testo una piccola pillola di mascheramento `Bounds::new(point(x - w*0.5 - px(3.), y - px(1.)), size(w + px(6.), ink.size * 1.2))` con colore `p.surface.opacity(0.9)` (oppure spostare l'etichetta `4 px` più in alto se collide con `ref_y`), così che la linea tratteggiata si interrompa visivamente dietro alle cifre.

---

## 3. Elenco Finale dei Soli Punti ALTA Ancora Aperti (Numerati)

1. **[D2 — Dashboard Hero: collisione `RadialBar` e doppia legenda]**
   - **Dove**: [dashboard-scuro.png](docs/catture/collaudo-k16/dashboard-scuro.png), [dashboard-chiaro.png](docs/catture/collaudo-k16/dashboard-chiaro.png), [dashboard-mono.png](docs/catture/collaudo-k16/dashboard-mono.png) — [examples/vetrina/dashboard.rs](crates/kosmos/examples/vetrina/dashboard.rs#L94-L103), [plot/chart/round.rs](crates/kosmos/src/plot/chart/round.rs#L165-L185).
   - **Correzione concreta**: Aggiungere a `Round<F>` ([round.rs](crates/kosmos/src/plot/chart/round.rs#L60)) un metodo `.show_legend(false)` (o nascondere la legenda interna quando `b.size.height < px(180.)`) e usarlo in [examples/vetrina/dashboard.rs](crates/kosmos/examples/vetrina/dashboard.rs#L19-L23) e [dashboard.rs](crates/kosmos/examples/vetrina/dashboard.rs#L100-L102), disponendo le due `Pill` sotto l'anello su una sola riga (`Cluster::new()`) anziché in colonna: il diametro utile del doppio anello sale da `~96 px` a `152 px`, `"27 / giorni"` sta comodamente nel foro centrale senza toccare l'anello blu, sparisce la legenda duplicata e la Hero recupera `~64 px` verticali facendo rientrare nella finestra il grafico *Padronanza nel tempo*.

2. **[N1 — Virgola spaziata nei numeri (`8 , 2`, `1 , 4`, `1.284 , 6`, `+1 , 2`)]**
   - **Dove**: [dashboard-scuro.png](docs/catture/collaudo-k16/dashboard-scuro.png), [banco-scuro.png](docs/catture/collaudo-k16/banco-scuro.png), [grafici-scuro.png](docs/catture/collaudo-k16/grafici-scuro.png) — [athena.rs](crates/kosmos/src/presets/athena.rs#L211), [metric.rs](crates/kosmos/src/plot/metric.rs#L215-L223), [plot/chart/shared.rs](crates/kosmos/src/plot/chart/shared.rs#L77).
   - **Correzione concreta**: Impostare `metric_value_mono: false` in [athena.rs](crates/kosmos/src/presets/athena.rs#L211) e usare `.tabular()` (su `Geist`) in [metric.rs](crates/kosmos/src/plot/metric.rs#L215) per il valore principale, in [metric.rs](crates/kosmos/src/plot/metric.rs#L223) per la `Pill` del delta (`.mono(false)` + `.tabular()`) e in [shared.rs](crates/kosmos/src/plot/chart/shared.rs#L77) per i valori numerici delle schede hover.

3. **[C1 — Calendario Settimanale: soglia `CARD_TIME` che blocca su 1 riga gli eventi da 60 min e taglio negli eventi affiancati]**
   - **Dove**: [calendario-scuro.png](docs/catture/collaudo-k16/calendario-scuro.png), [calendario-chiaro.png](docs/catture/collaudo-k16/calendario-chiaro.png) — [modules/calendar/week.rs](crates/kosmos/src/modules/calendar/week.rs#L17-L19) e [modules/calendar/week.rs](crates/kosmos/src/modules/calendar/week.rs#L335-L348).
   - **Correzione concreta**:
     1. In [week.rs](crates/kosmos/src/modules/calendar/week.rs#L17-L19) abbassare `CARD_TIME` da `44.` a **`36.`** (poiché con `MIN_HOUR_H = 40.` un evento di 1 ora è alto `38 px`), così che gli eventi da 60 minuti (*Gruppo di studio*, *Ripasso: matrici*, *Ripasso: cinematica*) attivino `.line_clamp(2)` anziché troncarsi a `"Grup..."` / `"Ripasso: ma..."`.
     2. In [week.rs](crates/kosmos/src/modules/calendar/week.rs#L325-L347), quando `cols > 1`: usare `ty.eyebrow` (`11.5 px`) invece di `ty.small` (`13 px`), mostrare solo l'ora di inizio `format_time(range.start.minute)` (`"09:00"` invece di `"09:00–11:00..."`) e omettere `e.subtitle` (`when(h >= CARD_SUB && cols == 1, ...)`) così che `"Analisi 1"` stia su una riga sola e `"Aula..."` non venga mai segato a metà dal bordo inferiore.

4. **[D1 — Dashboard KPI: 2ª card (`Serie`) più bassa di ~38 px rispetto alle altre 3]**
   - **Dove**: [dashboard-scuro.png](docs/catture/collaudo-k16/dashboard-scuro.png), [dashboard-chiaro.png](docs/catture/collaudo-k16/dashboard-chiaro.png), [dashboard-mono.png](docs/catture/collaudo-k16/dashboard-mono.png) — [modules/dashboard.rs](crates/kosmos/src/modules/dashboard.rs#L119) e [modules/dashboard.rs](crates/kosmos/src/modules/dashboard.rs#L185), [plot/metric.rs](crates/kosmos/src/plot/metric.rs#L228-L237).
   - **Correzione concreta**: In [dashboard.rs](crates/kosmos/src/modules/dashboard.rs#L119) dare alle celle della griglia `.flex().flex_col()` e alla riga 185 `Stagger::new(base.clone(), i).w_full().h_full().flex_1().child(t.w_full().h_full().flex_1())`; in [metric.rs](crates/kosmos/src/plot/metric.rs#L235) aggiungere `.mt_auto()` al contenitore della sparkline, allineando tutte le 4 card KPI alla stessa altezza inferiore.

5. **[B1 — Banco / Workbench: `Card` dell'ispettore che non vincola l'altezza e viene tagliata sul fondo]**
   - **Dove**: [banco-scuro.png](docs/catture/collaudo-k16/banco-scuro.png), [banco-chiaro.png](docs/catture/collaudo-k16/banco-chiaro.png) — [modules/workbench/render.rs](crates/kosmos/src/modules/workbench/render.rs#L44-L51), [examples/vetrina/banco.rs](crates/kosmos/examples/vetrina/banco.rs#L87), [examples/vetrina/banco_v2.rs](crates/kosmos/examples/vetrina/banco_v2.rs#L122).
   - **Correzione concreta**: In [workbench/render.rs](crates/kosmos/src/modules/workbench/render.rs#L50) aggiungere `.h_full().min_h_0().overflow_hidden()` a `Card::new().padding(s.r_sm)` dell'ispettore (così che `#wb-inspector` scrolli davvero dentro la card anziché far sbordare la card oltre il fondo della finestra), e in [examples/vetrina/banco_v2.rs](crates/kosmos/examples/vetrina/banco_v2.rs#L122) rimuovere l'altezza fissa `.h(px(900.))` (o portarla a `.min_h(px(760.))`) per non tagliare a metà le card *Considerazioni* e *Passaggi* a `860 px`.

6. **[S2 / M1 — `CardGrid` e `MetricTile` annidati dentro una `Card` in tema chiaro restano bianco su bianco]**
   - **Dove**: [movimento-chiaro.png](docs/catture/collaudo-k16/movimento-chiaro.png) (sezioni *"Ingresso a cascata"* `Card 1..8` e *"Numeri che contano"*) — [modules/grid.rs](crates/kosmos/src/modules/grid.rs#L11-L15) e [modules/grid.rs](crates/kosmos/src/modules/grid.rs#L103), [plot/metric.rs](crates/kosmos/src/plot/metric.rs#L191).
   - **Correzione concreta**: Aggiungere il metodo `.level(Level)` a `CardGrid` ([grid.rs](crates/kosmos/src/modules/grid.rs#L103)) e a `MetricTile` ([metric.rs](crates/kosmos/src/plot/metric.rs#L191)), e passarvi `.level(Level::Raised)` in [examples/vetrina/movimento.rs](crates/kosmos/examples/vetrina/movimento.rs#L81) e [movimento.rs](crates/kosmos/examples/vetrina/movimento.rs#L104-L106).

7. **[N2 — `BarChart`: linea tratteggiata `media 12` che taglia le cifre `11` e `10` sopra le barre]**
   - **Dove**: [grafici-2.png](docs/catture/collaudo-k16/grafici-2.png), [grafici-3.png](docs/catture/collaudo-k16/grafici-3.png) — [plot/chart/bars.rs](crates/kosmos/src/plot/chart/bars.rs#L389-L402).
   - **Correzione concreta**: In [bars.rs](crates/kosmos/src/plot/chart/bars.rs#L397) disegnare un piccolo fondino `p.surface.opacity(0.9)` dietro all'etichetta numerica della barra (o alzare l'etichetta di `4 px` quando la sua quota `y` dista meno di `ink.size * 0.8` dalla linea `reference`).

---

## Note Rapide MEDIA / BASSA (max 5 righe)

- **Tipografia ([tipografia-scuro.png](docs/catture/collaudo-k16/tipografia-scuro.png), [tipografia.rs](crates/kosmos/examples/vetrina/tipografia.rs#L20))**: portare la colonna delle specifiche da `.w(px(200.))` a `.w(px(224.))` per evitare che `"600"` in `body_strong · 14.5/22 · 600` vada a capo da solo; in *Cifre tabulari* affiancare in 2 colonne con allineamento a destra `tnum` e proporzionale.
- **Agenda ([agenda-scuro.png](docs/catture/collaudo-k16/agenda-scuro.png), [agenda.rs](crates/kosmos/examples/vetrina/agenda.rs#L52))**: nella card *"Tre tipi di voce"*, `TimelineDay::new("Esempi", "tre tipi")` aggiunge un sottotitolo ridondante `"Esempi TRE TIPI"` subito sotto l'header della card.
- **Campi ([campi-scuro.png](docs/catture/collaudo-k16/campi-scuro.png), [param.rs](crates/kosmos/src/instruments/param.rs#L212))**: le pillole numeriche nell'ispettore (`1.0 kg`, `20.0 N/m`) usano ancora il punto inglese invece della virgola e sono larghe `129 px` (`control_h * 3.4`, meglio `2.5` = `95 px`).
- **Navigazione ([navigazione-scuro.png](docs/catture/collaudo-k16/navigazione-scuro.png), [navigazione.rs](crates/kosmos/examples/vetrina/navigazione.rs))**: dare larghezza fissa `w(px(52.))` all'etichetta `"170 px"` per allineare il 4° breadcrumb ai primi tre.

---

## I 3 Interventi che Cambiano di Più

1. **Passare i numeri grandi di `MetricTile` e `Pill` da `Geist Mono` a `Geist` con `.tabular()` (Punto 2 / N1)**: elimina all'istante l'effetto `8 , 2` / `1 , 4` / `1.284 , 6` da Dashboard, Banco e Grafici mantenendo l'incolonnamento tabulare perfetto delle cifre.
2. **Disattivare la legenda interna del `RadialBar` nella Hero della Dashboard e pareggiare l'altezza dei 4 KPI con `.h_full()` (Punti 1 / D2 e 4 / D1)**: risolve la collisione `"27 / giorni"` sull'anello blu, elimina la doppia legenda, allinea la card *Serie* alle altre 3 e recupera ~64 px verticali rendendo visibile *Padronanza nel tempo*.
3. **Abbassare `CARD_TIME` a `36.` nel Calendario e aggiungere `.h_full().min_h_0().overflow_hidden()` alla `Card` dell'ispettore nel Banco (Punti 3 / C1 e 5 / B1)**: sblocca le 2 righe per tutti gli eventi da 60 minuti nel Calendario (addio `"Grup..."` e `"Ripasso: ma..."`) e impedisce il taglio sul fondo dell'ispettore nel Banco.

---

## Ciò che Funziona Già e Va Preservato

- **`Banco v2` ([banco-v2-scuro.png](docs/catture/collaudo-k16/banco-v2-scuro.png), [banco-v2-chiaro.png](docs/catture/collaudo-k16/banco-v2-chiaro.png))**: è la schermata più matura dell'intera vetrina — la barra superiore compatta con icona `Σ`, breadcrumb, i 4 pannelli bilanciati (5+7 colonne), la tipografia della disequazione `x < −2 ∨ x > 2`, il grafico con sfondo `p.bg` e i passaggi numerati con pillola `verificato` non sembrano affatto un toolkit Rust nativo.
- **Launcher a `1440 px` ([launcher-scuro.png](docs/catture/collaudo-k16/launcher-scuro.png), [launcher-chiaro.png](docs/catture/collaudo-k16/launcher-chiaro.png), [launcher-mono.png](docs/catture/collaudo-k16/launcher-mono.png))**: con tutti i titoli completi, i conteggi nei chip di filtro, le card compatte per *Recenti*/*Preferiti* e i box d'esempio in monospazio con freccia `↳` colorata per materia, la pagina ha un ritmo visivo impeccabile in tutti e tre i temi.
- **Preset `riftgate-mono` ([dashboard-mono.png](docs/catture/collaudo-k16/dashboard-mono.png), [grafici-mono.png](docs/catture/collaudo-k16/grafici-mono.png), [launcher-mono.png](docs/catture/collaudo-k16/launcher-mono.png))**: ora che `0,31 %` è risolto e la Dashboard è in `1×4`, il tema `mono` (nero profondo `#0B0B0B`, ciano `#38D9FF`, zero gradienti, bordi `1px` taglienti) ha una coerenza estetica da strumento professionale di altissimo livello.
- **Barra filtri/legenda del Calendario e Timeline dell'Agenda ([calendario-scuro.png](docs/catture/collaudo-k16/calendario-scuro.png), [agenda-scuro.png](docs/catture/collaudo-k16/agenda-scuro.png))**: l'allineamento dei bottoni ghost con il testo delle card, la distinzione netta fra *Tinta piena*, *Tratteggio* e *Anello* e la nuova barra filtri del calendario chiudono perfettamente il cerchio semantico tra Agenda e Calendario.
