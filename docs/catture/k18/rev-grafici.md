# Revisione UI/UX — Pagina «Grafici» (Scuro e Chiaro, 1280 px) contro `oggi.html`

Ho esaminato le catture allegate ([grafici-s.png](file:///tmp/k18c/grafici-s.png) e [grafici-c.png](file:///tmp/k18c/grafici-c.png), `1280×1600 px`), confrontandole punto per punto con il mockup di riferimento [oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html) (e le relative catture [oggi-scuro-1440.png](.claude/worktrees/k18b/docs/mockup/athena-v2/catture/oggi-scuro-1440.png) / [oggi-chiaro-1440.png](.claude/worktrees/k18b/docs/mockup/athena-v2/catture/oggi-chiaro-1440.png)) e con l'implementazione in `crates/kosmos/src/plot/` ed `examples/vetrina/grafici*.rs`.

---

## Elenco dei difetti ordinato per impatto sull'utente

### 1. `BarChart` («Ripassi dei prossimi 14 giorni»): mancano le sotto-etichette della data, le categorie si dimezzano e il riferimento tratteggiato usa `Tone::Info` (blu su blu) invece dell'oro `--gold`
- **Gravità**: **ALTA**
- **Dove**:
  - Catture: [grafici-s.png](file:///tmp/k18c/grafici-s.png) e [grafici-c.png](file:///tmp/k18c/grafici-c.png) (card in basso *«BarChart con media tratteggiata: ripassi dei prossimi 14 giorni»*, il cui grafico è inoltre spinto fuori dal bordo inferiore di `1600 px`)
  - Codice vetrina: [grafici_b.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/grafici_b.rs#L41-L44) e [grafici_b.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/grafici_b.rs#L84)
  - Codice componente: [bars.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars.rs#L95-L103), [bars.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars.rs#L364-L377), [bars_marks.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars_marks.rs#L15-L27)
  - Mockup di riferimento: [oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L438) e [oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L566-L579)
- **Problema osservato**:
  1. **Manca la doppia etichetta (giorno + data) proprio sul grafico dei 14 giorni per cui è stata progettata**: in [oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L576) il grafico *«Ripassi dei prossimi 14 giorni»* mostra per tutte le 14 barre l'iniziale del giorno (`G V S D L M M...`) sulla prima riga e il numero del mese (`12..25`) sulla seconda riga. In [grafici_b.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/grafici_b.rs#L41-L44) `.sub_labels(...)` è stato aggiunto a `week` (7 giorni) ma **dimenticato su `ripassi` (14 giorni)**, che usa invece `["Oggi", "Ven", "Sab", ...]`. Poiché `"Oggi"` è lungo 4 caratteri (`~32 px`), `label_step` ([bars.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars.rs#L364)) quando la card si stringe calcola `skip = 2` e sopprime un giorno sì e uno no.
  2. **Colore della linea di riferimento tratteggiata indistinguibile dalle barre**: in [grafici_b.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/grafici_b.rs#L44) viene forzato `.reference_tone(Tone::Info)`. Nel preset Athena ([athena.rs](.claude/worktrees/k18b/crates/kosmos/src/presets/athena.rs#L38)) `p.info` è `#86B8FF` in scuro e `#2F6BDB` in chiaro — **esattamente lo stesso colore di `p.series(0)` usato dalle barre di «Ripassi»**. Nel mockup ([oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L572)) la linea media usa `stroke="var(--gold)"` (`Tone::Highlight`, `#E2BC63` / `#A87A16`), che è già il default di `BarChart` ([bars.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars.rs#L123)) e garantisce contrasto cromatico netto sulle barre blu.
  3. **Arrotondamento incoerente del valore medio e margine destro sprecato**: `rip` ha media `152 / 14 = 10,857`, ma `bars.rs` ([bars.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars.rs#L408)) formatta l'etichetta della linea di riferimento con `self.v_text(*v, None, dec)` che applica `value_format(|v| format!("{}", v.round() as i64))`, stampando `"media 11"` (intero) mentre nel mockup ([oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L578)) il totale con media a 1 decimale (`"152 (media 10,9 al giorno)"`) sta in una `Pill` nell'intestazione della card e il grafico usa `m.r = 0` anziché sprecare `64 px` di margine destro ([bars.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars.rs#L98)).
- **Correzione concreta**:
  - In [grafici_b.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/grafici_b.rs#L41-L44):
    - Impostare su `ripassi` le iniziali dei giorni `.categories(["G", "V", "S", "D", "L", "M", "M", "G", "V", "S", "D", "L", "M", "M"])` (oppure `["Gio", "Ven", "Sab", "Dom", ...]` a 3 lettere tutte uguali così `longest` è `24 px` e `skip == 1`) e aggiungere `.sub_labels(["12", "13", "14", "15", "16", "17", "18", "19", "20", "21", "22", "23", "24", "25"])`.
    - Rimuovere `.reference_tone(Tone::Info)` lasciando il default `Tone::Highlight` (`#E2BC63` in scuro, `#A87A16` in chiaro).
    - Aggiungere nell'intestazione `SectionHeader` della card (`grafici_b.rs#L84`) l'azione `.action(Pill::new("152 · media 10,9/g"))` come in [oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L438).

---

### 2. `BarChart` (doppia etichetta e colonna evidenziata): la banda `p.raised` cancella la griglia orizzontale, quasi tocca il bordo card in basso e inverte il colore/peso dell'etichetta «oggi»
- **Gravità**: **ALTA**
- **Dove**:
  - Catture: [grafici-s.png](file:///tmp/k18c/grafici-s.png) e [grafici-c.png](file:///tmp/k18c/grafici-c.png) (card *«BarChart impilato: studio per giorno»*, colonna evidenziata `Gio 12`)
  - Codice: [bars.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars.rs#L352-L381) e [bars_marks.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars_marks.rs#L29-L36)
  - Mockup di riferimento: [oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L575-L576)
- **Problema osservato**:
  1. **La colonna di evidenziazione (`band`) cancella le linee della griglia**: in [bars.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars.rs#L352-L375) il ciclo disegna prima le linee orizzontali della griglia (`0`, `50 min`, `1h 40`, `2h 30`, `3h 20`) e **dopo** (riga 374) dipinge sopra un rettangolo pieno opaco `p.raised` (`#1C222E` in scuro, `#EEF1F6` in chiaro) per la categoria evidenziata (`Gio 12`). Visivamente, dentro la colonna `Gio 12` tutte le linee di riferimento orizzontali spariscono, interrompendo la lettura dell'altezza della barra.
  2. **Altezza della `band` eccessiva in basso**: in [bars.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars.rs#L369) la `band` parte da `area.origin.y - 8px` con altezza `area.size.height + 34. + marks::SUB_EXTRA` (cioè sporge di `44 px` sotto `area.bottom()`, mentre il margine inferiore riservato da `margins()` alla riga 102 è solo `26. + 18. = 44 px`). Di conseguenza il fondo arrotondato della `band` arriva a filo del bordo inferiore del canvas e quasi taglia la base delle cifre `"12"`.
  3. **Gerarchia cromatica e tipografica della doppia etichetta difforme dal mockup**: in [bars_marks.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars_marks.rs#L33-L35), per la categoria attiva (`on == true`) il giorno (`"Gio"`) è disegnato in `p.fg` con peso normale (`400`) e solo la sotto-etichetta (`"12"`) è in `p.accent`; per le altre categorie, la data sotto è in `p.fg3` (più spenta del giorno in `p.fg2`). Nel mockup ([oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L576)):
     - Sulla colonna di oggi (`on == true`), **sia** la riga del giorno **sia** la riga della data sotto sono in **`p.accent`** (`#86B8FF` / `#2F6BDB`), e la riga del giorno è in **grassetto (`FontWeight::SEMIBOLD`, `600`)**.
     - Se un `BarChart` con `.highlight(i)` non ha `sub_labels`, oggi l'etichetta attiva non riceve mai `p.accent`.
- **Correzione concreta**:
  - In [bars.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars.rs#L352-L375):
    - Dipingere il rettangolo `band` **prima** del ciclo delle tacche/griglia (`for &v in &ticks`), oppure usare `p.raised.opacity(0.55)` in scuro / `p.raised.opacity(0.7)` in chiaro così che le linee della griglia restino visibili attraverso la colonna evidenziata.
    - Portare il margine inferiore base in `margins()` ([bars.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars.rs#L97-L98)) da `26.` a **`28.`** (con `SUB_EXTRA = 18.` → totale `46 px`) e limitare l'altezza della `band` alla riga 369 a `area.size.height + px(if self.sub.is_empty() { 30. } else { 30. + marks::SUB_EXTRA })` così da lasciare `8 px` di aria sotto il numero `"12"`.
  - In [bars_marks.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars_marks.rs#L31-L36):
    - Quando `on == true` (categoria evidenziata), colorare **entrambe** le righe (`name` e `sub`) in `p.accent` (o `p.accent` per `highlight == Some(c)` e `p.fg` per il solo `hover == Some(c)`), applicando `FontWeight::SEMIBOLD` (`600`) a `name`.

---

### 3. `AreaChart` («Padronanza nel tempo»): collisione potenziale di `x_end_label("oggi")` con le tacche X, passo X a `10` invece che `14` giorni, font degli assi e delle etichette finali
- **Gravità**: **ALTA**
- **Dove**:
  - Catture: [grafici-s.png](file:///tmp/k18c/grafici-s.png) e [grafici-c.png](file:///tmp/k18c/grafici-c.png) (prime due card `AreaChart`)
  - Codice: [chart/mod.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/mod.rs#L343-L346), [chart/mod.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/mod.rs#L380-L387), [axes.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/axes.rs#L41-L58), [grafici.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/grafici.rs#L50-L68)
  - Mockup di riferimento: [oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L229-L238), [oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L435) e [oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L501-L519)
- **Problema osservato**:
  1. **Mancata esclusione delle tacche X vicine a `x_end_label` e passo non settimanale (`10` vs `14`)**:
     - In [chart/mod.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/mod.rs#L343-L346), `draw_axes` disegna tutte le tacche `xt` calcolate da `nice_ticks(xr.0, xr.1, ...)` e subito dopo `Chart::paint` scrive `x_end` (`"oggi"`) in `p.accent` ad `area.right()` (`Align::Right`). Se l'estremo destro `xr.1` cade su una tacca di `nice_ticks` (es. dominio `0..50` o `0..60`) o a meno di `~45 px` dall'estremo destro, **l'etichetta della tacca in `p.fg2` e l'etichetta `x_end` in `p.accent` vengono disegnate l'una sopra l'altra**!
     - Nelle catture ([grafici-s.png](file:///tmp/k18c/grafici-s.png)), sul dominio `0..56` `nice_ticks` sceglie passo `10` (`17 set`, `27 set`, `7 ott`, `17 ott`, `27 ott`, `6 nov` a `t=50`), lasciando tra `6 nov` (`t=50`) e `oggi` (`t=56`) uno spazio di soli 6 giorni (visibilmente compresso rispetto ai 10 giorni delle altre tacche), mentre la riga `56 => "oggi".to_string()` in [grafici.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/grafici.rs#L51) resta codice morto. Nel mockup ([oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L507)) le tacche sono bisettimanali (`x_step = 14`: `0, 14, 28, 42, 56` → `17 set`, `1 ott`, `15 ott`, `29 ott`, `oggi`).
     - Inoltre nella seconda card (*«AreaChart senza legenda interna»*, [grafici.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/grafici.rs#L65)) `.x_end_label("oggi")` non è stato chiamato, perciò l'asse X termina nel vuoto dopo `6 nov`.
  2. **Etichette di fine serie (`69 %`, `63 %`, `55 %`, `32 %`) prive di grassetto e legende nell'header non allineate al mockup**:
     - Nel mockup ([oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L231) e [L514](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L514)) le percentuali finali a destra delle curve usano `.axb { font: 600 12px var(--mono) }` (grassetto `600`, attaccate `68%`). In [chart/mod.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/mod.rs#L384) usano lo stesso `ink` (`FontWeight::NORMAL`, `13px`) degli assi, risultando sottili.
     - Nella seconda card ([grafici.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/grafici.rs#L103)), l'intestazione usa `Pill::new("Analisi 1").dot(0)` invece del nuovo componente `LegendChip` ([legend_chip.rs](.claude/worktrees/k18b/crates/kosmos/src/components/legend_chip.rs#L10)) creato appositamente per riprodurre `.lg` di [oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L234-L238) (quadratino `8×8 px` con `rounded(px(3.))`, nome in `fg2` e valore corrente in `Geist Mono` `600` `fg`, cliccabile per spegnere/accendere la serie).
- **Correzione concreta**:
  - In [chart/mod.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/mod.rs) / [axes.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/axes.rs#L49-L57):
    - Quando `self.x_end` è `Some(label)`, omettere in `draw_axes` qualsiasi tacca `v` la cui posizione `area.origin.x + px(xs.to_px(v))` disti da `area.right()` meno di `text_width(w, ink, label) + px(16.)`, così che nessuna tacca ordinaria possa mai collidere con `x_end_label`.
    - Aggiungere un metodo `.x_step(step: f64)` su `Chart<K>` (analogo a `.y_step(25.)` già presente alla riga 166) e usarlo con `.x_step(14.)` in [grafici.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/grafici.rs#L57-L65) (su entrambi gli `AreaChart`, aggiungendo `.x_end_label("oggi")` anche al secondo).
    - Disegnare le `end_labels` ([chart/mod.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/mod.rs#L384)) con `FontWeight::SEMIBOLD` (`600`) e `size: px(12.)`.
  - In [grafici.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/grafici.rs#L103), sostituire i due `Pill::new(...).dot(...)` nell'header del secondo `AreaChart` con `LegendChip::new("Analisi 1").series(0).value("69")` e `LegendChip::new("Fisica 1").series(1).value("55")` collegati a `area_chips.update(cx, |c, cx| c.toggle_series(i, cx))`.

---

### 4. `BarChart` (`zero_stub`): il segnaposto a zero usa la tinta piena della serie (`95%` di opacità) e omette l'etichetta `"0"`, sembrando un valore reale non nullo
- **Gravità**: **MEDIA**
- **Dove**:
  - Codice: [bars.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars.rs#L22), [bars.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars.rs#L318-L328), [bars.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars.rs#L393-L405), [bars_marks.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars_marks.rs#L50-L60)
  - Codice vetrina: [grafici_b.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/grafici_b.rs#L42-L44) (giorni 6 e 10 a valore `0.`)
- **Problema osservato**:
  - Il commento di documentazione di `zero_stub` ([bars.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars.rs#L200)) specifica: *«Un valore a zero mostra un segnaposto basso e tenue invece di niente»*.
  - Nell'implementazione ([bars.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars.rs#L323-L327) e [L396-L404](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars.rs#L396-L404)), quando `from == to` (`flat == true`), viene invece creata una normale barra `Placed` alta `STUB = 3.0 px` dipinta con lo **stesso gradiente saturo al `95% → 50%` del colore della serie (`#86B8FF`)** delle barre con dati reali, mentre `marks::values` ([bars_marks.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars_marks.rs#L52)) salta l'etichetta (`if end <= 0. { continue; }`).
  - L'effetto per l'utente è ambiguo: una barretta blu accesa alta `3 px` senza numero sopra sembra un giorno con `1` ripasso di cui si è persa l'etichetta, non uno slot vuoto a zero.
- **Correzione concreta**:
  - In [bars.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars.rs#L47-L51), aggiungere `pub(super) stub: bool` a `Placed` (impostato a `flat` alla riga 327).
  - In `BarChart::paint` ([bars.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars.rs#L397-L404)), quando `bar.stub == true`, dipingere il rettangolo con tinta neutra/tenue **`p.line_strong`** (o `c.opacity(0.22)`) anziché col gradiente `0.95 → 0.50` della serie.
  - Quando `self.zero_stub && self.labels` è attivo, mostrare in `marks::values` ([bars_marks.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars_marks.rs#L52-L59)) anche `"0"` in colore `p.fg3` sopra il segnaposto (`at - STUB - sz * 1.4`), così che lo zero sia esplicito e leggibile.

---

### 5. `RadialBar` («Copertura dei concetti»): nella card principale manca la legenda laterale a 2 righe del mockup e il testo centrale `24 px` invade l'anello interno
- **Gravità**: **MEDIA**
- **Dove**:
  - Catture: [grafici-s.png](file:///tmp/k18c/grafici-s.png) e [grafici-c.png](file:///tmp/k18c/grafici-c.png) (in basso a destra, card *«RadialBar: copertura dei concetti»*)
  - Codice: [grafici_b.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/grafici_b.rs#L53-L58), [round.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/round.rs#L195-L205), [beside.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/beside.rs#L38-L46)
  - Mockup di riferimento: [oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L255-L262), [oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L437) e [oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L550-L564)
- **Problema osservato**:
  1. In [oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L550-L564) *«Copertura dei concetti»* affianca agli anelli (`168×168 px`) la legenda laterale `.rlg` con nome materia in grassetto e dettaglio `52/94 consolidati · 86% visti`. Sebbene Kosmos abbia già `.legend_beside(px(168.))` e `Ring::detail(...)` (usati in `grafici_c.rs#L73-L86`), nella card principale visibile in [grafici-s.png](file:///tmp/k18c/grafici-s.png) ([grafici_b.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/grafici_b.rs#L53-L58)) `copertura` usa la legenda orizzontale minimale in alto (con trattini `10×3 px` e senza frazioni `52/94`), lasciando due grandi vuoti laterali nella card.
  2. Al centro degli anelli, `"33 %"` è renderizzato con `TypeRole::Heading` (`24 px` in Athena, [round.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/round.rs#L203)): dentro il foro centrale di 4 anelli concentrici, `24 px` + `"solidi"` (`13 px`) riempie quasi interamente il buco fino a sfiorare l'anello viola di Chimica. Nel mockup ([oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L561)) il centro usa `font: 600 17px var(--font)` per il numero e `10px` (`caption`) per `"solidi"`.
  3. In [beside.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/beside.rs#L38) il quadratino colore è un cerchio `size(px(8.)).rounded_full()` allineato in alto (`mt(px(5.))`), mentre nel mockup ([oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L257)) è un quadratino `10×10 px` con `border-radius: 3px`.
- **Correzione concreta**:
  - In [grafici_b.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/grafici_b.rs#L53-L58), configurare `copertura` con `.legend_beside(px(168.))` e aggiungere `.detail("52/94 consolidati · 86 % visti")` (e analoghi per Fisica 1, Geometria, Chimica) a ciascun `Ring`, proprio come in `oggi.html#L563`.
  - In [round.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/round.rs#L203-L204), usare `TypeRole::Title` (`19 px`, `FontWeight::SEMIBOLD`) invece di `TypeRole::Heading` (`24 px`) quando il grafico ha `>= 3` anelli concentrici (o raggio del foro `< 36 px`), e `TypeRole::Eyebrow` / `px(11.)` per la riga secondaria `"solidi"`.
  - In [beside.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/beside.rs#L38), cambiare il marcatore da `size(px(8.)).rounded_full()` a `size(px(10.)).rounded(px(3.))`.

---

### 6. `BarChart` impilato («Studio per giorno»): etichette sopra le barre attraversate dalla linea di griglia `2h 30` e segmenti interni tutti arrotondati con gap disomogeneo
- **Gravità**: **MEDIA**
- **Dove**:
  - Catture: [grafici-s.png](file:///tmp/k18c/grafici-s.png) e [grafici-c.png](file:///tmp/k18c/grafici-c.png) (in basso a sinistra, card *«BarChart impilato: studio per giorno»*)
  - Codice: [bars.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars.rs#L324-L327), [bars.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars.rs#L411-L415), [bars_marks.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars_marks.rs#L50-L64)
- **Problema osservato**:
  1. **Collisione tra etichette di valore e linee della griglia**: in [grafici-s.png](file:///tmp/k18c/grafici-s.png) e [grafici-c.png](file:///tmp/k18c/grafici-c.png), la linea orizzontale della griglia `2h 30` (`150 min`) taglia o tocca il bordo superiore delle scritte `"2h 10"` (Mar 10), `"2h 15"` (Mer 11) e `"2h 20"` (Gio 12). La funzione `clear_of_line` ([bars_marks.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars_marks.rs#L58)) evita solo la linea `reference` tratteggiata, non le linee della griglia, e non ha uno sfondo dietro le cifre.
  2. **Peso tipografico del valore evidenziato e del picco**: in [oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L575) il valore in cima alla barra di oggi (`t`) e quello della barra di picco (`pk`) hanno `fill: var(--fg); font-weight: 600`. In [bars_marks.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars_marks.rs#L59) cambia solo il colore (`p.fg` su `highlight`), ma il peso resta `400` (`NORMAL`) e il picco (`Sab 14`, `2h 45`) resta `p.fg2`.
- **Correzione concreta**:
  - In [bars_marks.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars_marks.rs#L58-L59):
    - Applicare `FontWeight::SEMIBOLD` (`600`) e colore `p.fg` sia alla categoria `v.highlight == Some(c)` sia alla categoria con il valore massimo (`end == max_end`).
    - Posizionare l'etichetta verticale a `at - sz * 1.35` (più vicina di `2 px` alla sommità della barra, a `~4–6 px` dal bordo superiore come `y(v) - 6` in [oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L575)), evitando che `2h 10` e `2h 15` salgano fino alla linea dei `150 min` (`2h 30`).

---

### 7. `LineChart` e `OverlayCard` (scheda al passaggio): intestazione del tooltip spenta (`fg3` invece di `fg` semibold), righe non ordinate per valore, assi privi di unità/date e legende con trattini `10×3 px`
- **Gravità**: **MEDIA**
- **Dove**:
  - Catture: [grafici-s.png](file:///tmp/k18c/grafici-s.png) e [grafici-c.png](file:///tmp/k18c/grafici-c.png) (card centrale *«LineChart: mirino e scheda al passaggio»* e legende di tutti i grafici)
  - Codice: [shared.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/shared.rs#L62), [shared.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/shared.rs#L69-L80), [chart/mod.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/mod.rs#L404-L407), [grafici.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/grafici.rs#L70-L75)
  - Mockup di riferimento: [oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L236-L240), [oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L263-L266) e [oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L525)
- **Problema osservato**:
  1. **Gerarchia invertita nella scheda tooltip**: in [shared.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/shared.rs#L79) l'intestazione del tooltip (`"30"`) è scritta in `p.fg3` con peso normale, risultando più debole delle righe sottostanti. Nel mockup ([oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L265)) `.tip b` è in **`p.fg` con `font: 600 13px/1.3 var(--font)` (`FontWeight::SEMIBOLD`)**.
  2. **Ordine delle serie nel tooltip opposto all'ordine visivo sul grafico**: in `LineChart` a `x = 30`, la curva arancione *Latenza p99* (`119,3`) sta in alto e la curva blu *Latenza p50* (`42,47`) sta in basso, ma nella scheda tooltip *Latenza p50* compare sopra *Latenza p99*. In [oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L525) le righe del tooltip sono ordinate per valore decrescente (`.sort((a, b) => S[b].d[t] - S[a].d[t])`) così l'ordine di lettura verticale nella scheda coincide sempre con l'ordine verticale delle curve.
  3. **Campioni colore incoerenti nelle legende e nei tooltip**: in [shared.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/shared.rs#L62) la legenda usa una lineetta `w(px(10.)).h(px(3.)).rounded_full()` anche per `BarChart` e `RadialBar`, e nel tooltip ([shared.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/shared.rs#L75)) usa un cerchio `size(px(8.)).rounded_full()`. Nel mockup ([oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L240) e [L266](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L266)) sono sempre **quadratini stondati** (`size(px(8.)).rounded(px(3.))` nel tooltip, `size(px(9.)).rounded(px(3.))` nella legenda).
  4. **Assi di `LineChart` anonimi**: in [grafici.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/grafici.rs#L70-L75) `LineChart` non imposta `.x_format(date)` né `.y_format(|v| format!("{} ms", v as i64))`, mostrando numeri grezzi (`0..50` e `30` nel tooltip).
- **Correzione concreta**:
  - In [shared.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/shared.rs#L62), sostituire `w(px(10.)).h(px(3.)).rounded_full()` con **`size(px(9.)).rounded(px(3.))`**.
  - In [shared.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/shared.rs#L75-L79), usare `size(px(8.)).rounded(px(3.))` per il quadratino serie e dare all'intestazione `header` **`text_color(p.fg).font_weight(FontWeight::SEMIBOLD)`**.
  - In [chart/mod.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/mod.rs#L404-L407), ordinare le righe del tooltip per valore `y` decrescente prima di passarle a `card(...)`.
  - In [grafici.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/grafici.rs#L70-L75), aggiungere `.x_format(date).y_format(|v| format!("{} ms", v.round() as i64))` a `LineChart`.

---

### 8. Riga superiore delle 4 `MetricTile` e layout verticale della pagina `Grafici`: tile raggruppate a sinistra con vuoto a destra, sparkline grigie e metà dei grafici fuori dall'inquadratura `1600 px`
- **Gravità**: **BASSA**
- **Dove**:
  - Catture: [grafici-s.png](file:///tmp/k18c/grafici-s.png) e [grafici-c.png](file:///tmp/k18c/grafici-c.png) (riga in alto dei 4 KPI e taglio inferiore a `1600 px`)
  - Codice: [grafici.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/grafici.rs#L91-L105)
- **Problema osservato**:
  1. Le 4 `MetricTile` in cima a [grafici.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/grafici.rs#L91-L96) sono messe in un `div().flex().flex_wrap().gap_3()` senza `.flex_1()` su ciascuna cella: occupano solo `~750 px` lasciando `~280 px` di buco vuoto a destra, e le due sparkline (`Latenza` e `Throughput`) non specificano `.series(0)` / `.series(2)`, apparendo grigie anziché colorate come in [oggi.html](.claude/worktrees/k18b/docs/mockup/athena-v2/oggi.html#L434).
  2. Impilando a tutta larghezza (`100%`) tutte e tre le prime card (`AreaChart` 300 px + `AreaChart senza legenda` 220 px + `LineChart` 240 px), nella cattura `1280×1600 px` la card *«BarChart con media tratteggiata: ripassi dei prossimi 14 giorni»* finisce a `y = 1565 px` e mostra solo il titolo, nascondendo completamente le barre, il riferimento tratteggiato e i segnaposto a zero.
- **Correzione concreta**:
  - In [grafici.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/grafici.rs#L91-L96), avvolgere ciascuna delle 4 `MetricTile` in `div().flex_1().min_w(px(180.))` e aggiungere `.series(0)` a `Latenza` e `.series(2)` a `Throughput`.
  - In [grafici.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/grafici.rs#L103-L104), affiancare su una stessa riga a 2 colonne (`div().flex().gap_4()` con due figli `div().flex_1()`) la card *«AreaChart senza legenda interna»* e la card *«LineChart: mirino e scheda al passaggio»* (altezza `240 px`): si risparmiano `~280 px` verticali e il `BarChart` dei 14 giorni entra per intero nella cattura a `1600 px`.

---

## I 3 interventi che cambiano di più

1. **Completare il `BarChart` dei 14 giorni (`ripassi` in [grafici_b.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/grafici_b.rs#L41-L44)) e rifinire la doppia etichetta + `zero_stub` in [bars.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars.rs) / [bars_marks.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars_marks.rs)**: aggiungere `.sub_labels(["12".."25"])` con categorie corte (`"G", "V", "S", "D"...`), togliere `.reference_tone(Tone::Info)` per ripristinare il tratteggio oro `Tone::Highlight` (`#E2BC63`), disegnare la `band` evidenziata prima della griglia (così non la cancella), colorare sia giorno (in semibold) sia data in `p.accent` sulla colonna evidenziata, e rendere il segnaposto `zero_stub` neutro (`p.line_strong` con etichetta `"0"` in `p.fg3`).
2. **Blindare `x_end_label("oggi")` e le legende di `AreaChart` ([chart/mod.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/mod.rs#L343-L387), [axes.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/axes.rs#L49-L57), [grafici.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/grafici.rs#L57-L68))**: sopprimere le tacche X ordinarie che cadono sopra o a ridosso di `x_end_label`, supportare `.x_step(14.)` per avere tacche bisettimanali regolari come nel mockup, rendere le `end_labels` in `FontWeight::SEMIBOLD` (`12 px`) e usare `LegendChip` con valori numerici nell'intestazione.
3. **Allineare `RadialBar` («Copertura dei concetti») e i tooltip `OverlayCard` al mockup ([grafici_b.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/grafici_b.rs#L53-L58), [round.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/round.rs#L203), [shared.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/shared.rs#L62-L80))**: attivare `.legend_beside(px(168.))` con i dettagli `consolidati · % visti` sulla card `copertura`, ridurre il testo centrale da `24 px` a `19 px` per non toccare l'anello interno, e nei tooltip usare titolo `p.fg` semibold, quadratini `8×8 px` (`r = 3 px`) e righe ordinate per valore decrescente.

---

## Ciò che funziona già e va preservato

- **Qualità delle curve monotone e dei gradienti di `AreaChart`**: l'interpolazione cubica monotona di Fritsch-Carlson ([geom.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/geom.rs#L122-L153)), i pallini finali con anello `2 px` del colore di superficie (`dot` in [axes.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/axes.rs#L70-L73)) e l'algoritmo `spread` ([ends_geom.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/ends_geom.rs#L6-L21)) che evita collisioni verticali tra le percentuali finali delle serie (`69 %`, `63 %`, `55 %`, `32 %`) funzionano in modo impeccabile sia in scuro che in chiaro.
- **Doppio arco concentrico nei `RadialBar` (`soft` + valore pieno)**: la resa degli archi con estremità arrotondate e doppio livello di opacità (`0.34` per i concetti visti sotto a `1.0` per i consolidati in [rounds.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/rounds.rs#L248-L251)) è pulitissima, senza scalettature e fedele al linguaggio visivo di Athena v2.
- **Superfici, bordi e contrasto nei due temi**: la stratificazione tra sfondo pagina (`bg`), `Card` (`surface` con gradiente sottile e filetto perimetrale `1 px` visibile anche nel tema chiaro) e `OverlayCard` flottante del mirino in `LineChart` mantiene un'eccellente leggibilità e coerenza cromatica sia in [grafici-s.png](file:///tmp/k18c/grafici-s.png) che in [grafici-c.png](file:///tmp/k18c/grafici-c.png).
- **Prevenzione delle collisioni `clear_of_line` in `BarChart`**: l'idea in [bars_geom.rs](.claude/worktrees/k18b/crates/kosmos/src/plot/chart/bars_geom.rs#L132-L137) di spostare automaticamente l'etichetta numerica sopra la barra quando la linea tratteggiata di riferimento la attraverserebbe è un dettaglio di cura raro e va assolutamente mantenuta.
