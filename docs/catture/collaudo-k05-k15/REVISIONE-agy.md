# Revisione UI/UX Senior — Vetrina Kosmos (Athena v2 & Riftgate Mono)

## Diagnosi Esecutiva

Kosmos ha già una fondazione rara per un toolkit desktop in Rust: la palette colore di [athena.rs](crates/kosmos/src/presets/athena.rs#L17-L76), la gerarchia delle superfici in tema scuro (`#090B10` → `#0D1016` → `#141821` → `#1C222E` → `#242C3D`) e l'architettura a token zero-hardcoding sono di ottimo livello. Tuttavia, guardando le 31 catture a `1280 px` e confrontandole con i mockup approvati ([oggi.html](docs/mockup/athena-v2/oggi.html), [calendario.html](docs/mockup/athena-v2/calendario.html), [strumenti.html](docs/mockup/athena-v2/strumenti.html), [banco.html](docs/mockup/athena-v2/banco.html), [primo-avvio.html](docs/mockup/athena-v2/primo-avvio.html)), **tre difetti sistemici** tradiscono ancora l'origine "toolkit nativo" e impediscono il salto di qualità verso Linear / Vercel / Raycast:

1. **Gabbia di larghezza troppo stretta (`content_max_w: 1080 px`) che soffoca i layout a 12 colonne**: a `1280 px` la pagina lascia ~200 px di margini vuoti laterali, stringendo la colonna principale della Dashboard sotto la soglia `bp_lg` (`760 px`) e dimezzando la griglia KPI da `1×4` a `2×2`, oltre a comprimere le 7 colonne del Calendario fino a troncare i titoli a 2 lettere (`"An"`, `"Fis"`, `"Grup|"`).
2. **Assenza del bordo perimetrale `1px` (`p.line`) sulle `Card` quando `card_shadow == true`**: in [card.rs](crates/kosmos/src/components/card.rs#L124-L125) il bordo `p.line` è disegnato solo se `!s.card_shadow`. Nel tema chiaro di Athena (`surface = #FFFFFF` su `bg = #F5F7FA`), e ancora di più nelle card annidate (`Card` dentro `Card` in Movimento e Colore), le superfici perdono ogni contorno netto e diventano macchie bianche su bianco.
3. **Mancata applicazione del `tracking` (`letter-spacing`) in GPUI e collisioni nei componenti data-dense**: senza tracking negativo sui titoli (`hero`/`display`) e positivo sugli occhielli (`eyebrow` uppercase), la tipografia perde la tensione editoriale del mockup; nei grafici e nel calendario, etichette e legende collidono direttamente con i tracciati o vengono tagliate senza ellissi.

Di seguito trovi l'analisi ordinata per impatto sull'utente: prima i **3 problemi sistemici trasversali**, poi l'**analisi pagina per pagina** (con confronto puntuale rispetto ai mockup), la valutazione dedicata al preset **`mono` (Riftgate)**, l'**elenco numerato dei soli punti ALTA**, **i 3 interventi a maggior leva** e **ciò che funziona già e va preservato**.

---

## 0. Problemi Sistemici Trasversali (Impatto su tutte le schermate)

### S1. Larghezza massima del contenitore (`content_max_w: 1080 px`) che rompe le griglie a 1280 px
- **Gravità**: **ALTA**
- **Dove**:
  - Tutte le catture di pagina ([dashboard-scuro.png](docs/catture/collaudo-k05-k15/dashboard-scuro.png), [calendario-scuro.png](docs/catture/collaudo-k05-k15/calendario-scuro.png), [launcher-scuro.png](docs/catture/collaudo-k05-k15/launcher-scuro.png), [agenda-scuro.png](docs/catture/collaudo-k05-k15/agenda-scuro.png))
  - Token: [athena.rs](crates/kosmos/src/presets/athena.rs#L94), [mono.rs](crates/kosmos/src/presets/mono.rs#L94), [shape.rs](crates/kosmos/src/tokens/shape.rs#L35)
  - Calcolo colonne: [dashboard.rs](crates/kosmos/src/modules/dashboard.rs#L48-L63)
- **Problema osservato & Differenza dal mockup**:
  - Nei mockup ([oggi.html](docs/mockup/athena-v2/oggi.html#L45-L69), [calendario.html](docs/mockup/athena-v2/calendario.html#L45)) il contenitore `.inner` ha `max-width: 1600px` con `padding: 28px 36px`, sfruttando tutti i `1280 px` della finestra.
  - In Kosmos `content_max_w` è fissato a `px(1080.)` in Athena e `px(1200.)` in Mono. Su una finestra da `1280 px` (tolta la rail sinistra da `64 px`), l'area utile si restringe a `~1040 px` lasciando due bande vuote ai lati.
  - Effetto a catena: in `dashboard_plan` ([dashboard.rs](crates/kosmos/src/modules/dashboard.rs#L52-L55)), `main_w` (`68%` di `1040 px` ≈ `696 px`) scende sotto `bp_lg` (`760 px`), facendo calcolare `fit = 3` che la funzione `even()` arrotonda per difetto a **2 colonne invece di 4**! Di conseguenza i 4 KPI finiscono su 2 righe (2×2) e spingono il grafico principale *Padronanza nel tempo* fuori dallo schermo in basso. Nel Calendario le 7 colonne settimanali scendono a `~88 px` ciascuna; nel Launcher le 4 card per riga scendono sotto la soglia di leggibilità dei titoli.
- **Correzione concreta**:
  - In [athena.rs](crates/kosmos/src/presets/athena.rs#L94) portare `content_max_w` da `px(1080.)` a **`px(1480.)`** (o `px(1600.)` come in `oggi.html`) e `bp_lg` da `px(760.)` a **`px(680.)`** (oppure in [dashboard.rs](crates/kosmos/src/modules/dashboard.rs#L14) ridurre `KPI_MIN_W` da `168.0` a **`152.0`**) così che a `1280 px` i 4 KPI stiano sempre su **una sola riga `1×4`**.
  - In [mono.rs](crates/kosmos/src/presets/mono.rs#L94) portare `content_max_w` da `px(1200.)` a **`px(1600.)`**.

### S2. Bordo perimetrale `1px` (`p.line`) assente sulle `Card` in Athena e padding interno sottodimensionato
- **Gravità**: **ALTA**
- **Dove**:
  - Tutte le schermate chiare ([dashboard-chiaro.png](docs/catture/collaudo-k05-k15/dashboard-chiaro.png), [movimento-chiaro.png](docs/catture/collaudo-k05-k15/movimento-chiaro.png), [colore-chiaro.png](docs/catture/collaudo-k05-k15/colore-chiaro.png)) e card annidate in scuro
  - Componente: [card.rs](crates/kosmos/src/components/card.rs#L121-L126)
- **Problema osservato & Differenza dal mockup**:
  - Nel mockup ([oggi.html](docs/mockup/athena-v2/oggi.html#L82-L83)) ogni `.card` ha **sia** il bordo perimetrale completo `border: 1px solid var(--line)`, **sia** il riflesso superiore `inset 0 1px 0 var(--hl)`, **sia** l'ombra `var(--sh-card)`.
  - In [card.rs](crates/kosmos/src/components/card.rs#L124-L125) è scritto `.when(!s.card_shadow, |d| d.border_1().border_color(p.line))` seguito da `.when(p.top_highlight.a > 0., |d| d.border_t_1().border_color(p.top_highlight))`. Poiché in Athena `card_shadow` è `true`, i lati sinistro, destro e inferiore delle card non hanno alcun bordo `1px`, oppure in GPUI `border_t_1` sovrascrive solo il lato superiore lasciando gli altri 3 lati scoperti. Nel tema chiaro (`#FFFFFF` su `#F5F7FA`) e nelle card annidate (`Card 1..8` in [movimento-chiaro.png](docs/catture/collaudo-k05-k15/movimento-chiaro.png)) le card spariscono nel fondo.
  - Inoltre [card.rs](crates/kosmos/src/components/card.rs#L121) usa `.p(s.r_md)` (`16 px`) come padding delle card, accoppiato a un raggio `s.r_xl` di `26 px` ([athena.rs](crates/kosmos/src/presets/athena.rs#L83)): geometricamente un padding di `16 px` dentro un raggio d'angolo di `26 px` fa sì che i contenuti negli angoli tocchino l'inizio della curvatura. Nel mockup `--r-xl` è `24 px` e `--pad` è `20 px`.
- **Correzione concreta**:
  - In [card.rs](crates/kosmos/src/components/card.rs#L124-L125) applicare **sempre** `.border_1().border_color(p.line)` su tutte le `Card` (anche quando `s.card_shadow == true`), e disegnare il `top_highlight` come linea interna superiore di `1 px` (`h(px(1.)).w_full().bg(p.top_highlight)`) in cima alla card (o combinare `border_1().border_color(p.line)` senza perdere i 3 lati).
  - In [card.rs](crates/kosmos/src/components/card.rs#L121) usare `.p(s.page_pad)` (**`20 px`** in Athena, **`12 px`** in Mono) invece di `.p(s.r_md)`, e in [athena.rs](crates/kosmos/src/presets/athena.rs#L83) portare `r_xl` da `px(26.)` a **`px(24.)`** per rispettare la relazione `r_inner = r_outer - pad`.

### S3. `CardAura` troncata a gradino e con artefatti scuri agli angoli inferiori
- **Gravità**: **ALTA**
- **Dove**:
  - [dashboard-scuro.png](docs/catture/collaudo-k05-k15/dashboard-scuro.png), [dashboard-chiaro.png](docs/catture/collaudo-k05-k15/dashboard-chiaro.png), [colore-scuro.png](docs/catture/collaudo-k05-k15/colore-scuro.png), [colore-chiaro.png](docs/catture/collaudo-k05-k15/colore-chiaro.png)
  - Componente: [card.rs](crates/kosmos/src/components/card.rs#L24-L35) e [card.rs](crates/kosmos/src/components/card.rs#L127-L140)
- **Problema osservato**:
  - In [dashboard-scuro.png](docs/catture/collaudo-k05-k15/dashboard-scuro.png) nella Hero card ("Prossima tappa · tra 27 giorni") si vede uno stacco orizzontale netto a `120 px` dall'alto dove finisce il div `CardAura::Accent`.
  - In [colore-chiaro.png](docs/catture/collaudo-k05-k15/colore-chiaro.png) e [colore-scuro.png](docs/catture/collaudo-k05-k15/colore-scuro.png) (sezione *Aura e alone*), poiché le mini-card dimostrative sono alte `~76 px` mentre `CardAura::Accent` ha altezza fissa `120 px` (`88 px` per `Series`) e arrotonda solo gli angoli superiori (`.rounded_tl(s.r_xl).rounded_tr(s.r_xl)` in [card.rs](crates/kosmos/src/components/card.rs#L133-L134)), il velo colorato straborda sugli angoli inferiori creando due antiestetiche orecchie scure/grigie sotto il bordo arrotondato della card!
- **Correzione concreta**:
  - In [card.rs](crates/kosmos/src/components/card.rs#L133-L134) applicare `.rounded(s.r_xl)` (tutti e 4 gli angoli, non solo `tl`/`tr`) al livello `CardAura`, oppure `inset_0().h_full()` con fermata del gradiente o riduzione dell'opacità iniziale in tema chiaro da `0.22` ([athena.rs](crates/kosmos/src/presets/athena.rs#L73)) a **`0.12`** e in tema scuro da `0.18` a **`0.13`**, portando l'altezza di `CardAura::Accent` a `px(160.)` ma contenuta da `.rounded(s.r_xl)`.

---

## 1. Dashboard (`dashboard-scuro.png`, `dashboard-chiaro.png` vs `oggi.html`)

### D1. KPI disposti su griglia 2×2 anziché 1×4, sparkline monocromatiche grigie e quarto KPI vuoto
- **Gravità**: **ALTA**
- **Dove**:
  - [dashboard-scuro.png](docs/catture/collaudo-k05-k15/dashboard-scuro.png), [dashboard-chiaro.png](docs/catture/collaudo-k05-k15/dashboard-chiaro.png)
  - Codice: [metric.rs](crates/kosmos/src/plot/metric.rs#L188-L225), [dashboard.rs](crates/kosmos/src/modules/dashboard.rs#L48-L63)
  - Riferimento mockup: [oggi.html](docs/mockup/athena-v2/oggi.html#L434-L438)
- **Problema osservato & Differenza dal mockup**:
  1. I 4 KPI (*Ripassi dovuti*, *Serie*, *Esercizi giusti*, *Studio in settimana*) sono disposti su **2 righe × 2 colonne** anziché **1 riga × 4 colonne**, tagliando completamente fuori dalla finestra il grafico *Padronanza nel tempo* (di cui si legge a malapena il titolo in fondo a `dashboard-scuro.png`).
  2. In [metric.rs](crates/kosmos/src/plot/metric.rs#L223) il metodo `MetricTile::render` istanzia forzatamente `Sparkline::new(t).tone(Tone::Neutral)`: di conseguenza tutte le sparkline dei KPI sono **grigio spento (`fg2`) senza pallino finale né colore semantico**, mentre in [oggi.html](docs/mockup/athena-v2/oggi.html#L631-L634) *Ripassi dovuti* è blu (`series(0)`), *Esercizi giusti* è verde acqua (`series(2)`), *Serie* usa una striscia discreta di 14 quadratini giornalieri (`strip`) e *Studio in settimana* mostra 7 barre verticali (`8 h 10` con obiettivo tratteggiato), non lo stato vuoto `"— nessun dato ancora: ignoto, non zero"`.
  3. Il delta (`↑ +3`, `↑ +4`) in [metric.rs](crates/kosmos/src/plot/metric.rs#L211-L220) è posto su una riga separata *sotto* il numero come testo semplice, aumentando l'altezza della card di `~24 px`, anziché come `Pill` semantica (`+3` warn, `record 19` gold, `+4 pt` ok) allineata a destra sulla stessa riga del valore principale (`.k-num` in [oggi.html](docs/mockup/athena-v2/oggi.html#L266-L270)).
- **Correzione concreta**:
  - In [metric.rs](crates/kosmos/src/plot/metric.rs#L25-L38) aggiungere a `MetricTile` un campo `.spark_color(Hsla)` (o `.spark_tone(Tone)` con `.end_dot()`) invece di forzare `Tone::Neutral` alla riga 223.
  - Spostare il badge `delta` sulla stessa riga (`flex().items_baseline().justify_between()`) a destra della cifra principale, racchiuso in una `Pill` (`px(8.)`, `py(2.)`, `rounded_full()`), risparmiando `22 px` di altezza verticale su ogni KPI.

### D2. Hero Card priva del doppio anello concentrico e della sotto-card «Riprendi da ieri»
- **Gravità**: **ALTA**
- **Dove**:
  - [dashboard-scuro.png](docs/catture/collaudo-k05-k15/dashboard-scuro.png), [dashboard-chiaro.png](docs/catture/collaudo-k05-k15/dashboard-chiaro.png)
  - Riferimento mockup: [oggi.html](docs/mockup/athena-v2/oggi.html#L421-L433)
- **Problema osservato & Differenza dal mockup**:
  - Nel mockup la Hero card è il pezzo forte dell'effetto "wow": combina a destra un **doppio anello concentrico** (`RadialBar` / `ProgressRing` doppio: esterno blu *Tempo trascorso 67%*, interno arancio *Padronanza 68%*, al centro `27 giorni`, più legenda a 2 righe sotto) e in basso una **sotto-card interattiva `resume`** (*"Riprendi da ieri, 18:40 · Limiti notevoli e forme indeterminate"*, con anteprima della formula matematica $\lim_{x\to 0}\frac{\sin x}{x}=1$, citazione oro della pagina e anello `62%`).
  - Nelle catture la Hero card contiene solo testo a sinistra e un singolo `ProgressRing` (`68%`) nudo a destra, senza la card *Riprendi da ieri* e senza il confronto visivo tra tempo rimasto e padronanza.
- **Correzione concreta**:
  - Sostituire il singolo `ProgressRing` a destra della Hero con `RadialBar` a 2 anelli (`size(px(140.))`, `thickness(px(10.))`, serie `p.accent` al `67%` e `p.series[1]` al `68%`, etichetta centrale `"27"` + `"giorni"`) accompagnato da 2 righe di legenda (`Dot` + `"Tempo trascorso 67%"` / `"Padronanza 68%"`).
  - Inserire nella parte inferiore della Hero una sotto-card `Card::new().level(Level::Raised)` (con bordo sinistro `3px` in `p.series[0]`) per il blocco *Riprendi da ieri*, come in [oggi.html](docs/mockup/athena-v2/oggi.html#L229-L246).

### D3. Colonna destra («Piano di oggi» e «Dubbi sulla lettura») appiattita a semplici liste e callout
- **Gravità**: **MEDIA**
- **Dove**:
  - [dashboard-scuro.png](docs/catture/collaudo-k05-k15/dashboard-scuro.png), [dashboard-chiaro.png](docs/catture/collaudo-k05-k15/dashboard-chiaro.png)
  - Riferimento mockup: [oggi.html](docs/mockup/athena-v2/oggi.html#L441-L447)
- **Problema osservato & Differenza dal mockup**:
  - *Piano di oggi* nella cattura usa 3 normali `ListRow` con chevron `>` a destra, perdendo: (a) la barra di avanzamento verde (`33%`, `1 di 3`) sotto l'intestazione; (b) la guida verticale temporale a sinistra con pallino verde spuntato per l'attività completata (con titolo barrato attenuato), pallino blu pulsante con alone per l'attività corrente (`now`) e pulsante primario `"Inizia ora"`, e divisore orario `14:12`.
  - *Dubbi sulla lettura* usa due `Callout` generici (`Warning` e `Info`) anziché la card di revisione OCR del mockup (confronto visivo `letto` barrato in rosso vs `atteso` in verde e bottoni rapidi `Conferma «1»` / `Correggi` / `Ignora`).
- **Correzione concreta**:
  - Aggiungere sotto il titolo di *Piano di oggi* una `ProgressBar::new(0.33).tone(Tone::Ok)` alta `5 px`, differenziare visivamente lo stato `done` (`opacity(0.6)`, icona `IconName::Check` su fondo `p.soft(p.ok)`) dallo stato `now` (`bg(p.soft(p.accent))`, bordo `p.accent`, bottone `Button::primary("Inizia ora").size(ButtonSize::Sm)`).

---

## 2. Calendario (`calendario-scuro.png`, `calendario-chiaro.png`, `calendario-passo3-trascina.png` vs `calendario.html`)

### C1. Troncamento distruttivo dei titoli degli eventi nella griglia settimanale (`"An"`, `"Fis"`, `"Grup|"`)
- **Gravità**: **ALTA**
- **Dove**:
  - [calendario-scuro.png](docs/catture/collaudo-k05-k15/calendario-scuro.png), [calendario-chiaro.png](docs/catture/collaudo-k05-k15/calendario-chiaro.png), [calendario-passo3-trascina.png](docs/catture/collaudo-k05-k15/calendario-passo3-trascina.png)
  - Codice: [week.rs](crates/kosmos/src/modules/calendar/week.rs#L165-L178) e [week.rs](crates/kosmos/src/modules/calendar/week.rs#L335-L345)
  - Riferimento mockup: [calendario.html](docs/mockup/athena-v2/calendario.html#L180-L198)
- **Problema osservato & Differenza dal mockup**:
  - Quando due eventi si sovrappongono nella stessa giornata (es. Lunedì 9: *Analisi 1* e *Fisica 1*; Giovedì 12: *Analisi 1* e *Gruppo*; Venerdì 13 in [calendario-passo3-trascina.png](docs/catture/collaudo-k05-k15/calendario-passo3-trascina.png): *Chimica* e *Ripasso*), `layout_overlaps` divide la colonna al 50% (`~42 px` per evento).
  - Poiché `event_body` ([week.rs](crates/kosmos/src/modules/calendar/week.rs#L338-L340)) mette su una sola riga un'icona da `13 px` + `gap(4 px)` + padding `px_1p5 (12 px)` + `.truncate()`, allo spazio residuo (`~13 px`) restano **2 caratteri senza ellissi**: nelle catture si leggono **`"An"`**, **`"Fis"`**, **`"Grup|"`** (con la `p` tagliata a metà!), **`"Ch"`**, **`"Rip"`**, e persino a colonna intera **`"Ripasso: m"`** e **`"Ripasso: ci"`**. Questo rende il calendario inutilizzabile per leggere il proprio orario.
- **Correzione concreta**:
  1. Con l'aumento di `content_max_w` a `1480 px` (punto **S1**), la griglia settimanale guadagna subito `+260 px` (`+37 px` per colonna).
  2. In [week.rs](crates/kosmos/src/modules/calendar/week.rs#L335-L345), quando un evento ha `cols > 1` (o larghezza colonna `< 110 px`): **nascondere l'icona iniziale** (`13 px + 4 px = 17 px` recuperati subito), ridurre il padding orizzontale a `px(px(4.))`, usare `ty.caption` (`12 px`) anziché `ty.small` (`13 px`), e consentire al titolo di andare a capo su 2 righe (`.line_clamp(2)` senza `.truncate()` su singola riga) quando la durata dell'evento è `>= 60 min`, esattamente come in [calendario.html](docs/mockup/athena-v2/calendario.html#L188).

### C2. Assenza della barra filtri per materia e della legenda visiva dei tipi di evento
- **Gravità**: **ALTA**
- **Dove**:
  - [calendario-scuro.png](docs/catture/collaudo-k05-k15/calendario-scuro.png), [calendario-chiaro.png](docs/catture/collaudo-k05-k15/calendario-chiaro.png)
  - Codice: [toolbar.rs](crates/kosmos/src/modules/calendar/toolbar.rs#L17-L71), [calendar/mod.rs](crates/kosmos/src/modules/calendar/mod.rs#L175-L210)
  - Riferimento mockup: [calendario.html](docs/mockup/athena-v2/calendario.html#L138-L152) e [calendario.html](docs/mockup/athena-v2/calendario.html#L344)
- **Problema osservato & Differenza dal mockup**:
  - Nel mockup, subito sotto la toolbar del calendario c'è la riga `.frow` con i chip filtro colorati per materia (*Analisi 1*, *Fisica 1*, *Geometria*, *Chimica*) a sinistra e la **legenda dei 4 stili visivi** (*Lezione* pieno, *Studio* tratteggiato, *Ripasso* pillola, *Esame* con anello oro) a destra.
  - Nella cattura questa riga manca del tutto: l'utente vede blocchi continui, blocchi tratteggiati e blocchi verdi senza alcuna chiave di lettura in pagina e senza possibilità di filtrare per corso.
- **Correzione concreta**:
  - Aggiungere in `Calendar` (sotto `toolbar`, o come barra opzionale in [calendar/mod.rs](crates/kosmos/src/modules/calendar/mod.rs#L195)) una riga `flex().items_center().justify_between().py_2().px_4().border_b_1().border_color(p.line)` con i chip delle serie/materie a sinistra e i 4 campioni di legenda (`EventKind::Block`, `Dashed`, `Review`, `Milestone`) a destra.

### C3. Dump `Debug` Rust grezzo nel sottotitolo pagina dopo il drag-and-drop
- **Gravità**: **MEDIA**
- **Dove**:
  - [calendario-passo3-trascina.png](docs/catture/collaudo-k05-k15/calendario-passo3-trascina.png) (in alto sotto il titolo `"Calendario"`)
- **Problema osservato**:
  - Dopo aver trascinato un evento, il sottotitolo della pagina stampa letteralmente la struct Rust formattata con `{:?}`:
    `Move { id: "r0-c", range: CalRange { start: CalMoment { date: CalDate { y: 2026, m: 11, d: 13 }, minute: 600 }, end: CalMoment { date: CalDate { y: 2026, m: 11, d: 13 }, minute: 660 } } }`.
  - Questo rompe immediatamente l'illusione "non sembra Rust" e fa sembrare l'interfaccia un tool di collaudo interno.
- **Correzione concreta**:
  - Formattare l'evento `CalendarEvent::Move` in linguaggio umano (`"Spostato «Ripasso: cinematica» a ven 13 nov, 10:00 – 11:00"`) con opzione `"Annulla"`, come nel toast di [calendario.html](docs/mockup/athena-v2/calendario.html#L214).

### C4. Fascia «Tutto il giorno» disallineata e pillola `"Consegna ese"` con artefatto a mezzaluna
- **Gravità**: **MEDIA**
- **Dove**:
  - [calendario-scuro.png](docs/catture/collaudo-k05-k15/calendario-scuro.png), [calendario-chiaro.png](docs/catture/collaudo-k05-k15/calendario-chiaro.png)
  - Codice: [week.rs](crates/kosmos/src/modules/calendar/week.rs#L114-L139) e [event_view.rs](crates/kosmos/src/modules/calendar/event_view.rs#L45-L64)
- **Problema osservato**:
  1. L'etichetta `"Tutto il giorno"` ([week.rs](crates/kosmos/src/modules/calendar/week.rs#L120)) usa `ty.eyebrow` ma **non chiama `.to_uppercase()`** (a differenza delle intestazioni dei giorni alla riga 95) e va a capo su 2 righe (`"Tutto il / giorno"`) schiacciandosi contro `"08:00"`.
  2. L'evento giornaliero `"Consegna ese"` (Venerdì 13) è alto `20 px` (`ALL_DAY_ROW_H`) con `rounded(s.r_xs)` (`9 px`) e `border_l_4()`: un bordo sinistro di `4 px` su un raggio di `9 px` alto `20 px` genera una mezzaluna rosa deformata a sinistra e taglia `"Consegna ese"` a destra senza ellissi.
- **Correzione concreta**:
  - In [week.rs](crates/kosmos/src/modules/calendar/week.rs#L120) sostituire `"Tutto il giorno"` con `"GIORNO"` in uppercase (`ty.caption`, `11 px`, `p.fg3`, allineato a destra con `.pr_2()`) come in [calendario.html](docs/mockup/athena-v2/calendario.html#L462), e portare `ALL_DAY_ROW_H` da `20.` a **`22.`**.
  - In [week.rs](crates/kosmos/src/modules/calendar/week.rs#L131) aggiungere `.overflow_hidden()` e `.truncate()` sul testo dell'evento all-day, usando `rounded(px(5.))` e `border_l_2()` (non `border_l_4`) per evitare l'effetto mezzaluna.

---

## 3. Agenda / Timeline (`agenda-scuro.png`, `agenda-chiaro.png` vs `oggi.html` & `calendario.html`)

### A1. Illeggibilità e incoerenza semantica del riquadro «Tre tipi di voce» (specialmente in tema chiaro)
- **Gravità**: **ALTA**
- **Dove**:
  - [agenda-chiaro.png](docs/catture/collaudo-k05-k15/agenda-chiaro.png), [agenda-scuro.png](docs/catture/collaudo-k05-k15/agenda-scuro.png) (card in alto a destra *"Tre tipi di voce"*)
  - Codice: [timeline/view.rs](crates/kosmos/src/modules/timeline/view.rs#L103-L140)
- **Problema osservato**:
  - Nella card a destra *"Tre tipi di voce"*, le tre strisce dimostrative (`Lezione: tinta piena`, `Ripasso: tratteggio`, `Prova: anello`) sono disegnate tutte e tre come barre piatte a tinta pastello: `Ripasso: tratteggio` **non ha alcun bordo tratteggiato** e `Prova: anello` **non ha alcun anello**, ma solo testo giallo/oro su fondo crema chiarissimo in [agenda-chiaro.png](docs/catture/collaudo-k05-k15/agenda-chiaro.png) (contrasto ~2.1:1, sotto la soglia minima WCAG AA!).
  - Inoltre nella Timeline a sinistra compaiono solo `Block` (*Analisi 1*, *Fisica 1*, *Chimica*) e `Outline` (*Ripasso: derivate*), mentre non c'è nessun elemento `Emphasis` (*Prova: anello*) che mostri il terzo tipo in azione.
- **Correzione concreta**:
  - Nella card *"Tre tipi di voce"* renderizzare tre veri mini-blocchi `TimelineItem` (con il bordo sinistro `3 px` per `Block`, il bordo tratteggiato `border_dashed()` per `Outline`, e il bordo `2 px` `p.highlight` + badge per `Emphasis`), usando `p.fg` per il testo in tema chiaro (mai `p.highlight` puro come colore testo su sfondo chiaro). Aggiungere una voce `TimelineStyle::Emphasis` (es. *Simulazione parziale Analisi 1*) nella timeline dimostrativa.

### A2. Colonna oraria con trattino a capo (`-10:30`) che sembra un numero negativo e bottone azione disallineato
- **Gravità**: **MEDIA**
- **Dove**:
  - [agenda-scuro.png](docs/catture/collaudo-k05-k15/agenda-scuro.png), [agenda-chiaro.png](docs/catture/collaudo-k05-k15/agenda-chiaro.png)
  - Codice: [timeline/view.rs](crates/kosmos/src/modules/timeline/view.rs#L91-L101) e [timeline/view.rs](crates/kosmos/src/modules/timeline/view.rs#L130-L133)
- **Problema osservato & Differenza dal mockup**:
  1. In [timeline/view.rs](crates/kosmos/src/modules/timeline/view.rs#L98-L100) l'orario di fine è formattato come `format!("–{end}")` su una seconda riga con lo stesso colore `p.fg2` dell'ora di inizio: visivamente `09:00` sopra e `-10:30` sotto sembra un valore negativo `-10:30`.
  2. Dentro ogni card della timeline, l'azione (`"Apri appunti"`, `"Ripassa"`) è un `Button::ghost(...).size(ButtonSize::Sm)` ([timeline/view.rs](crates/kosmos/src/modules/timeline/view.rs#L131)). Poiché `Button` ha un padding sinistro interno (`~15 px`) ma a riposo è trasparente, la scritta `"Apri appunti"` risulta **rientrata di 15 px a destra** rispetto al titolo `"Analisi 1"` e al sottotitolo `"Aula B2 · limiti notevoli"`, rompendo l'asse di allineamento sinistro della card! Nel mockup ([oggi.html](docs/mockup/athena-v2/oggi.html#L351)) l'azione è allineata a filo sinistro con una freccia finale `Apri appunti →`.
- **Correzione concreta**:
  - In [timeline/view.rs](crates/kosmos/src/modules/timeline/view.rs#L98-L100) omettere il trattino iniziale sulla seconda riga e colorare l'ora di fine in `p.fg3` con `ty.caption` (`09:00` in `p.fg2` sopra, `10:30` in `p.fg3` sotto), oppure allinearli su una riga `09:00 – 10:30` allargando `TIME_W` da `56 px` a `88 px`.
  - Per il bottone azione in [timeline/view.rs](crates/kosmos/src/modules/timeline/view.rs#L131), aggiungere `.icon_right(IconName::ArrowRight)` o compensare il margine sinistro (`.ml(-px(10.))`) così che l'etichetta a riposo sia perfettamente a filo con titolo e sottotitolo.

---

## 4. Launcher / Strumenti (`launcher-*.png` vs `strumenti.html`)

### L1. Ricerca sfocata (`"der"`) troppo permissiva (16 risultati su 18, metà falsi positivi) e senza evidenziazione del match
- **Gravità**: **ALTA**
- **Dove**:
  - [launcher-passo2-filtro.png](docs/catture/collaudo-k05-k15/launcher-passo2-filtro.png), [launcher-passo2-frecce-invio.png](docs/catture/collaudo-k05-k15/launcher-passo2-frecce-invio.png)
  - Codice: [tool_grid/plan.rs](crates/kosmos/src/modules/tool_grid/plan.rs#L63-L67), [overlays/fuzzy.rs](crates/kosmos/src/overlays/fuzzy.rs#L26-L59)
  - Riferimento mockup: [strumenti.html](docs/mockup/athena-v2/strumenti.html#L329-L343)
- **Problema osservato & Differenza dal mockup**:
  - Guardando [launcher-passo2-filtro.png](docs/catture/collaudo-k05-k15/launcher-passo2-filtro.png), cercando **`"der"`** compaiono **16 strumenti**, inclusi *Statistica descrittiva*, *Autovalori e autovettori*, *Calcolo con le matrici*, *Forze e dinamica*, *Circuiti*, *Urti*, *Rette e piani nello spazio*!
  - Perché *Urti* o *Circuiti* corrispondono a `"der"`? Perché `tool_score` ([plan.rs](crates/kosmos/src/modules/tool_grid/plan.rs#L65)) applica `fuzzy_score` (che accetta qualsiasi sottosequenza di caratteri `d...e...r` anche distanti tra loro) all'intera frase di `summary` ed `example`! Su una frase di 60 caratteri, trovare una `d`, poi una `e`, poi una `r` sparse è quasi garantito.
  - Inoltre: (1) a differenza di [strumenti.html](docs/mockup/athena-v2/strumenti.html#L164) (`mark.hl`), le lettere trovate non sono evidenziate (`MarkedText`) nel titolo/descrizione; (2) la ricerca appiattisce tutto in un'unica griglia `"Risultati 16"` facendo sparire le intestazioni di categoria.
- **Correzione concreta**:
  - In [tool_grid/plan.rs](crates/kosmos/src/modules/tool_grid/plan.rs#L63-L67), usare `fuzzy_score` (sottosequenza) **solo** su `t.name` (con una soglia minima o obbligo di match contiguo per query `<= 3` caratteri), mentre su `t.summary`, `category_name` e `t.example` richiedere una **sottostringa contigua** (case/accent-insensitive) anziché una sottosequenza sparsa.
  - Nelle card risultato ([cards.rs](crates/kosmos/src/modules/tool_grid/cards.rs#L71-L78)), usare il componente `MarkedText` già presente in Kosmos (`components/highlight.rs`) per evidenziare la corrispondenza in `p.soft(p.accent)` / `p.accent`.

### L2. Titoli delle card strumento troncati prematuramente (`"Equazioni differe..."`, `"Continuità e deri..."`)
- **Gravità**: **ALTA**
- **Dove**:
  - [launcher-scuro.png](docs/catture/collaudo-k05-k15/launcher-scuro.png), [launcher-chiaro.png](docs/catture/collaudo-k05-k15/launcher-chiaro.png), [launcher-passo2-filtro.png](docs/catture/collaudo-k05-k15/launcher-passo2-filtro.png)
  - Codice: [tool_grid/cards.rs](crates/kosmos/src/modules/tool_grid/cards.rs#L62-L72)
  - Riferimento mockup: [strumenti.html](docs/mockup/athena-v2/strumenti.html#L144-L163)
- **Problema osservato**:
  - In tutte le catture del Launcher, metà dei titoli sono troncati con `...`: `"Equazioni differe..."`, `"Continuità e deri..."`, `"Statistica descrit..."`, `"Calcolo con le m..."`, `"Autovalori e auto..."`, `"Rette e piani nell..."`.
  - Le cause sono due: (1) `content_max_w: 1080 px` stringe le 4 colonne a `~238 px` per card (nel mockup `minmax(272px, 1fr)` su `1600 px` dà `~310 px` per card); (2) in [cards.rs](crates/kosmos/src/modules/tool_grid/cards.rs#L62) l'intera colonna testo accanto all'icona ha `.pr(px(34.))` per lasciare spazio alla stellina in alto a destra, sottraendo `34 px` anche quando la stellina occupa solo l'angolo superiore destro sopra il nome della materia (`ANALISI`).
- **Correzione concreta**:
  - Oltre ad alzare `content_max_w` (punto **S1**) e portare `card_min_w` in [athena.rs](crates/kosmos/src/presets/athena.rs#L97) da `px(220.)` a **`px(260.)`**, in [cards.rs](crates/kosmos/src/modules/tool_grid/cards.rs#L62) applicare `.pr(px(28.))` **solo** alla riga dell'occhiello `category_name` (che è quella effettivamente affiancata alla stellina a `top: 12px`), lasciando a `t.name` tutta la larghezza della card (o permettendo al titolo fino a 2 righe).

### L3. Stella dei preferiti vuota (solo contorno) anche quando attiva e slot tratteggiato a capo da solo
- **Gravità**: **MEDIA**
- **Dove**:
  - [launcher-passo2-stella.png](docs/catture/collaudo-k05-k15/launcher-passo2-stella.png), [launcher-scuro.png](docs/catture/collaudo-k05-k15/launcher-scuro.png)
  - Codice: [tool_grid/cards.rs](crates/kosmos/src/modules/tool_grid/cards.rs#L21-L34), [tool_grid/mod.rs](crates/kosmos/src/modules/tool_grid/mod.rs#L247-L267)
- **Problema osservato & Differenza dal mockup**:
  1. Quando uno strumento è nei Preferiti, `star_button` ([cards.rs](crates/kosmos/src/modules/tool_grid/cards.rs#L31)) cambia il colore del tratto di `IconName::Star` in `p.highlight` (oro) ma lascia l'interno della stella **vuoto** e lo sfondo trasparente. A colpo d'occhio su 18 card è difficilissimo distinguere le stelle attive da quelle spente (in [strumenti.html](docs/mockup/athena-v2/strumenti.html#L159) la stella attiva ha riempimento pieno oro `fill: var(--gold)`).
  2. In [launcher-passo2-stella.png](docs/catture/collaudo-k05-k15/launcher-passo2-stella.png), quando i Preferiti diventano 4 (riempiendo la riga da 4 colonne), [tool_grid/mod.rs](crates/kosmos/src/modules/tool_grid/mod.rs#L249) aggiunge comunque come 5° elemento lo slot tratteggiato `"Aggiungi un altro strumento"`, creando una seconda riga quasi tutta vuota.
- **Correzione concreta**:
  - In `star_button` ([cards.rs](crates/kosmos/src/modules/tool_grid/cards.rs#L29-L33)), quando `favorite == true`, dare al bottone uno sfondo `p.soft(p.highlight)` (`#F5A52424`) e usare un'icona stella piena (`star-filled.svg`) o un bordo `1px` `p.highlight.opacity(0.4)`.
  - In [tool_grid/mod.rs](crates/kosmos/src/modules/tool_grid/mod.rs#L249), mostrare `favorite_slot()` solo quando `sec.items.len() < cols` (così completa la prima riga senza mai aprire una riga nuova da solo).

### L4. Barra di ricerca priva di gerarchia "Hero" e del badge scorciatoia `/`
- **Gravità**: **MEDIA**
- **Dove**:
  - [launcher-scuro.png](docs/catture/collaudo-k05-k15/launcher-scuro.png)
  - Codice: [tool_grid/mod.rs](crates/kosmos/src/modules/tool_grid/mod.rs#L314)
  - Riferimento mockup: [strumenti.html](docs/mockup/athena-v2/strumenti.html#L120-L128) e [strumenti.html](docs/mockup/athena-v2/strumenti.html#L235-L237)
- **Problema osservato**:
  - Nel mockup la barra di ricerca è un elemento Hero alto `56 px` (`font-size: 16.5px`, `border-radius: 20px`, `box-shadow: var(--sh-card)`) con il tasto `Kbd::new("/")` a destra. Nella cattura è un normale `Field` alto `38 px` senza `Kbd("/")` e senza ombra.
- **Correzione concreta**:
  - Avvolgere o configurare il campo di ricerca di `ToolGrid` con altezza `px(48.)` (`px(36.)` in Mono), testo `ty.lead`, ombra `Elevation::Card` e a destra (quando il campo è vuoto) il componente `Kbd::new("/")`.

---

## 5. Grafici (`grafici-*.png` — Athena Scuro/Chiaro e Riftgate Mono)

### G1. `Plot` scientifico 2D: legenda sovrapposta alle curve senza sfondo e canvas grigio sporco in tema chiaro
- **Gravità**: **ALTA**
- **Dove**:
  - [grafici-chiaro-fondo.png](docs/catture/collaudo-k05-k15/grafici-chiaro-fondo.png), [grafici-scuro-fondo.png](docs/catture/collaudo-k05-k15/grafici-scuro-fondo.png), [banco-chiaro.png](docs/catture/collaudo-k05-k15/banco-chiaro.png)
  - Codice: [plot/render.rs](crates/kosmos/src/plot/render.rs#L137) e [plot/render.rs](crates/kosmos/src/plot/render.rs#L187-L203)
- **Problema osservato & Differenza dal mockup**:
  1. In [plot/render.rs](crates/kosmos/src/plot/render.rs#L187-L203), `draw_legend` disegna i tratti e i testi della legenda (`"segnale (1e5 punti)"`, `"gradini"`, `"misure"`) direttamente sopra l'area del grafico a `(area.origin.x + 10., area.origin.y + 8.)` **senza alcun riquadro di sfondo**! In [grafici-chiaro-fondo.png](docs/catture/collaudo-k05-k15/grafici-chiaro-fondo.png) la sinusoide blu ad alta frequenza e i gradini arancioni attraversano in pieno le parole `"segnale (1e5 punti)"` e `"gradini"`, rendendole illeggibili.
  2. In [plot/render.rs](crates/kosmos/src/plot/render.rs#L137) il fondo del grafico usa `fill_rect(w, area, p.desk)`. Nel tema chiaro `p.desk` è `#DCE1EA` (il grigio-azzurro scuro della scrivania esterna): inserito dentro una `Card` bianca `#FFFFFF` ([grafici-chiaro-fondo.png](docs/catture/collaudo-k05-k15/grafici-chiaro-fondo.png) e [banco-chiaro.png](docs/catture/collaudo-k05-k15/banco-chiaro.png)), crea una toppa grigia pesante e datata. Nel mockup [banco.html](docs/mockup/athena-v2/banco.html#L313) il canvas usa `var(--bg)` (`#F5F7FA` in chiaro, `#0D1016` in scuro).
- **Correzione concreta**:
  - In [plot/render.rs](crates/kosmos/src/plot/render.rs#L137) sostituire `p.desk` con **`p.bg`**.
  - In `draw_legend` ([plot/render.rs](crates/kosmos/src/plot/render.rs#L187-L203)), calcolare il bounding box della legenda e disegnare prima un rettangolo di sfondo `p.surface.opacity(0.88)` con bordo `1px` `p.line` e padding `6 px`, così che le curve non buchino mai il testo della legenda.

### G2. `RadialBar` tagliato ai bordi superiore/inferiore e privo di legenda per gli anelli
- **Gravità**: **ALTA**
- **Dove**:
  - [grafici-scuro-fondo.png](docs/catture/collaudo-k05-k15/grafici-scuro-fondo.png) (in alto a destra, *"69% di oggi"*)
  - Codice: [plot/chart/rounds.rs](crates/kosmos/src/plot/chart/rounds.rs#L219-L263)
- **Problema osservato & Differenza dal mockup**:
  - In [grafici-scuro-fondo.png](docs/catture/collaudo-k05-k15/grafici-scuro-fondo.png) il componente `RadialBar` (anello esterno blu e anello interno arancione con `"69% di oggi"` al centro) tocca ed è parzialmente tagliato sul bordo superiore e inferiore del suo box, e **non mostra le etichette (`Ring.label`)** passate a `RadialBar::new`! L'utente vede due cerchi concentrici colorati ma non può sapere cosa significhi l'anello blu e cosa significhi l'anello arancione (mentre `Ring` in [rounds.rs](crates/kosmos/src/plot/chart/rounds.rs#L183) possiede il campo `label: SharedString`, che viene usato solo nell'eventuale tooltip hover!).
- **Correzione concreta**:
  - In `RadialBar::render` ([rounds.rs](crates/kosmos/src/plot/chart/rounds.rs#L223-L262)), lasciare un margine radiale di almeno `stroke / 2. + 4.` dal bordo di `b`, e affiancare a destra (o sotto) dei cerchi la lista delle serie (`Dot` col colore dell'anello + `ring.label` in `p.fg2` + percentuale in `mono` `p.fg`), come in [oggi.html](docs/mockup/athena-v2/oggi.html#L255-L262).

### G3. Bug critico in preset `mono`: `metric_compact` azzera le percentuali decimali (`0,31 %` diventa `0 %`!)
- **Gravità**: **ALTA**
- **Dove**:
  - [grafici-mono-scuro.png](docs/catture/collaudo-k05-k15/grafici-mono-scuro.png) (in alto al centro, card *"Errori"*) rispetto a [grafici-scuro.png](docs/catture/collaudo-k05-k15/grafici-scuro.png)
  - Codice: [plot/metric.rs](crates/kosmos/src/plot/metric.rs#L158-L160), [presets/mono.rs](crates/kosmos/src/presets/mono.rs#L242)
- **Problema osservato**:
  - Confrontando la prima riga di [grafici-scuro.png](docs/catture/collaudo-k05-k15/grafici-scuro.png) con [grafici-mono-scuro.png](docs/catture/collaudo-k05-k15/grafici-mono-scuro.png):
    - In Athena: `Errori = 0,31 %` con delta `↑ +0,05`.
    - In Mono: **`Errori = 0 %`** con delta `↑ +0,05`!
  - La causa è in [plot/metric.rs](crates/kosmos/src/plot/metric.rs#L158-L160): quando `c.metric_compact` è `true` (attivo in `mono.rs`), il codice sovrascrive `shown` con `format!("{:.0}", value.unwrap_or_default())`. Arrotondare all'intero qualsiasi numero `< 0.5` trasforma un tasso d'errore di `0,31 %` in `0 %` proprio nel tema pensato per la telemetria tecnica ad alta densità (Riftgate), creando inoltre un assurdo logico col delta `↑ +0,05` subito sotto!
- **Correzione concreta**:
  - In [plot/metric.rs](crates/kosmos/src/plot/metric.rs#L158-L160), applicare l'arrotondamento intero `{:.0}` di `metric_compact` **solo quando `value.abs() >= 100.0`** (es. `1.284,6 req/s` → `1285 req/s`), preservando sempre `self.decimals` per i valori `< 100.0` (e usando `format_number` per mantenere la virgola decimale coerente col resto della UI).

### G4. Sovrapposizione fangosa dei riempimenti in `AreaChart` a 4 serie e collisione dell'etichetta `"obiettivo"` in `BandChart`
- **Gravità**: **MEDIA**
- **Dove**:
  - [grafici-scuro.png](docs/catture/collaudo-k05-k15/grafici-scuro.png), [grafici-chiaro.png](docs/catture/collaudo-k05-k15/grafici-chiaro.png), [grafici-scuro-fondo.png](docs/catture/collaudo-k05-k15/grafici-scuro-fondo.png)
  - Codice: [plot/chart/mod.rs](crates/kosmos/src/plot/chart/mod.rs#L278-L283) e [plot/chart/band.rs](crates/kosmos/src/plot/chart/band.rs#L255-L261)
- **Problema osservato**:
  1. In `AreaChart` ([plot/chart/mod.rs](crates/kosmos/src/plot/chart/mod.rs#L278)), `FILL_TOP: f32 = 0.32` è ottimo per 1 o 2 serie, ma con 4 serie sovrapposte (*Analisi 1*, *Fisica 1*, *Geometria*, *Chimica*) la somma delle 4 trasparenze genera al centro del grafico una fascia grigio-marrone torbida (particolarmente visibile in [grafici-chiaro.png](docs/catture/collaudo-k05-k15/grafici-chiaro.png)).
  2. In `BandChart` ([grafici-scuro-fondo.png](docs/catture/collaudo-k05-k15/grafici-scuro-fondo.png)), l'etichetta `"obiettivo"` della linea di riferimento a `85%` è allineata a destra (`Align::Right` in [band.rs](crates/kosmos/src/plot/chart/band.rs#L260)), proprio dove la curva ascendente raggiunge l'`85%` e disegna il pallino finale, toccando le lettere `"vo"` di `"obiettivo"`. Nel mockup [oggi.html](docs/mockup/athena-v2/oggi.html#L619) l'etichetta `"obiettivo 80%"` è posta a **sinistra** (`Align::Left`, in colore oro `p.highlight`), dove la curva parte bassa e non collide mai.
- **Correzione concreta**:
  - In [plot/chart/mod.rs](crates/kosmos/src/plot/chart/mod.rs#L278), scalare l'opacità superiore del riempimento in base al numero di serie: `let fill_top = if series.len() > 2 { 0.16 } else { 0.28 };`.
  - In [plot/chart/band.rs](crates/kosmos/src/plot/chart/band.rs#L260), spostare l'etichetta della linea `Reference` a sinistra (`point(area.origin.x + px(6.), y - ink.size * 1.4)`, `Align::Left`) o darle una pillola di sfondo `p.surface.opacity(0.85)`.

---

## 6. Banco / Workbench (`banco-scuro.png`, `banco-chiaro.png` vs `banco.html`)

### B1. Layout del Banco sbilanciato: Console vuota che divora il 30% dello schermo, Readout disallineati in altezza e testo tagliato nell'Ispettore
- **Gravità**: **ALTA**
- **Dove**:
  - [banco-scuro.png](docs/catture/collaudo-k05-k15/banco-scuro.png), [banco-chiaro.png](docs/catture/collaudo-k05-k15/banco-chiaro.png)
  - Codice: [workbench/render.rs](crates/kosmos/src/modules/workbench/render.rs#L81-L86), [workbench/render.rs](crates/kosmos/src/modules/workbench/render.rs#L165-L185), [workbench/mod.rs](crates/kosmos/src/modules/workbench/mod.rs#L82-L108)
  - Riferimento mockup: [banco.html](docs/mockup/athena-v2/banco.html#L44-L115) e [banco.html](docs/mockup/athena-v2/banco.html#L204-L384)
- **Problema osservato & Differenza dal mockup**:
  1. **Differenza architetturale dal mockup**: [banco.html](docs/mockup/athena-v2/banco.html) usa il nuovo layout v2 (già implementato in Kosmos tramite `CompactBar` + `panels` a 12 colonne + `guide_open` in [workbench/render.rs](crates/kosmos/src/modules/workbench/render.rs#L130-L152)), mentre la vetrina in [banco-scuro.png](docs/catture/collaudo-k05-k15/banco-scuro.png) mostra ancora il layout classico con `Console` in basso.
  2. **Console sovradimensionata e doppio bordo in basso**: in [banco-scuro.png](docs/catture/collaudo-k05-k15/banco-scuro.png) la `Console` occupa `200 px` verticali (quasi un terzo dell'area di lavoro) per mostrare una sola riga grigia (`"Prova «k = 5»..."`), schiacciando il grafico `x(t)` in una striscia orizzontale; inoltre la barra di input `>>` in fondo alla console mette un `Field` a pillola dentro il bordo arrotondato della `Card`, creando una collisione di bordi concentrici nell'angolo inferiore destro.
  3. **Card di Readout ad altezze diverse**: nella riga dei 3 risultati (`Periodo 1,4 s`, `Smorzamento relativo ζ 0,07`, `Regime sottosmorzato`), la terza card (`"Regime sottosmorzato"`) usa `ts.title` (`19 px`) anziché `ts.display` (`30 px`) ([workbench/mod.rs](crates/kosmos/src/modules/workbench/mod.rs#L101)) e non ha `.h_full()`, risultando **`~14 px` più bassa** delle due card affiancate!
  4. **Testo tagliato in fondo a `ParamInspector`**: in basso a sinistra di [banco-scuro.png](docs/catture/collaudo-k05-k15/banco-scuro.png) e [banco-chiaro.png](docs/catture/collaudo-k05-k15/banco-chiaro.png), la descrizione `"Una riga ogni 0,25 s, per controllare i numeri del grafico."` sotto `"Tabella dei valori"` tocca/viene tagliata dal bordo inferiore della card dell'ispettore.
- **Correzione concreta**:
  - In [workbench/render.rs](crates/kosmos/src/modules/workbench/render.rs#L169) avvolgere ogni `r.tile()` in `div().flex_1().min_w_0().h_full()` e in [workbench/mod.rs](crates/kosmos/src/modules/workbench/mod.rs#L94) aggiungere `.h_full().justify_between()` alla `Card` di `Readout::tile` così che tutte le card della riga abbiano esattamente la stessa altezza.
  - In `ParamInspector` (`instruments/inspector.rs`), aggiungere `.pb_3()` in fondo alla colonna scrollabile dei parametri per evitare che l'ultima riga descrittiva tocchi il bordo curvo della card.
  - Nella vetrina del Banco, usare `.compact_bar(...)` e i pannelli v2 (o ridurre l'altezza iniziale dello split inferiore della Console da `200 px` a **`120 px`**).

---

## 7. Campi (`campi-scuro.png`, `campi-chiaro.png` vs `banco.html`)

### F1. Campi numerici di `ParamRow` troppo larghi (`129 px`), in font proporzionale e con punto decimale incoerente
- **Gravità**: **MEDIA**
- **Dove**:
  - [campi-scuro.png](docs/catture/collaudo-k05-k15/campi-scuro.png), [campi-chiaro.png](docs/catture/collaudo-k05-k15/campi-chiaro.png), [banco-scuro.png](docs/catture/collaudo-k05-k15/banco-scuro.png)
  - Codice: [instruments/param.rs](crates/kosmos/src/instruments/param.rs#L211-L217), [instruments/numeric.rs](crates/kosmos/src/instruments/numeric.rs)
- **Problema osservato**:
  - Nella card *"Ispettore: scheda e unità nel campo"* ([campi-scuro.png](docs/catture/collaudo-k05-k15/campi-scuro.png)) e nel Banco ([banco-scuro.png](docs/catture/collaudo-k05-k15/banco-scuro.png)), il campo numerico a destra di ogni parametro (`Massa`, `Costante elastica`, `Smorzamento`) è largo `s.control_h * 3.4 = 129.2 px` ([param.rs](crates/kosmos/src/instruments/param.rs#L212)). Dentro questa pillola enorme, `1.0` è allineato a sinistra in font proporzionale e `kg` è a estrema destra, con **`~60 px` di vuoto al centro**.
  - Inoltre i campi dell'ispettore mostrano il punto decimale inglese (`1.0`, `20.0`, `0.60`, `1.00`), mentre a pochi centimetri di distanza i Readout e le didascalie usano la virgola italiana (`1,4 s`, `0,07`, `0,25 s`).
- **Correzione concreta**:
  - In [instruments/param.rs](crates/kosmos/src/instruments/param.rs#L211-L217), applicare `.font_family(k.theme.fonts.mono)` al contenitore del `Field` numerico e ridurre la larghezza da `s.control_h * 3.4` (`129 px`) a **`s.control_h * 2.5` (`95 px`)** (come i `78–92 px` del mockup [banco.html](docs/mockup/athena-v2/banco.html#L258)).

### F2. Forma a capsula (`pill_controls: true`) su tutti gli input di testo e icona di svuotamento nel campo «Intervallo del grafico»
- **Gravità**: **MEDIA**
- **Dove**:
  - [campi-scuro.png](docs/catture/collaudo-k05-k15/campi-scuro.png), [campi-chiaro.png](docs/catture/collaudo-k05-k15/campi-chiaro.png)
  - Codice: [field.rs](crates/kosmos/src/components/field.rs#L103), [athena.rs](crates/kosmos/src/presets/athena.rs#L86)
  - Riferimento mockup: [banco.html](docs/mockup/athena-v2/banco.html#L230) e [banco.html](docs/mockup/athena-v2/banco.html#L394-L412)
- **Problema osservato & Differenza dal mockup**:
  1. Nel mockup [banco.html](docs/mockup/athena-v2/banco.html#L230) i bottoni e i chip sono a pillola (`999px`), ma i **campi di testo (`.inp`) hanno `border-radius: var(--r-sm)` (`12 px`)**. In Kosmos [field.rs](crates/kosmos/src/components/field.rs#L103) usa `.rounded(s.control_radius())` (`999px` in Athena): quando si impilano 4 campi di modulo (*Funzione f(x)*, *Passi*, *Intervallo*, *Vincolo*), la colonna di capsule `999px` fa sembrare gli input di testo dei bottoni o delle barre di ricerca.
  2. Nel campo *"Intervallo del grafico"* (`-5 : 5`) con `.unit("x")` o `.clearable(true)`, la `"x"` a destra appare identica a un'unità di misura testuale (`x`) anziché a un bottone di svuotamento distinguibile.
  3. Nel campo in errore (*"Vincolo aggiuntivo"*, `x > 3 e`), il bordo diventa `p.err` (`1 px`), ma manca l'alone diffuso `box-shadow: 0 0 0 3px color-mix(in srgb, var(--err) 18%, transparent)` previsto in [banco.html](docs/mockup/athena-v2/banco.html#L294).
- **Correzione concreta**:
  - In [field.rs](crates/kosmos/src/components/field.rs#L103) usare `.rounded(s.r_sm)` (`12 px` in Athena, `6 px` in Mono) per i `Field` standard (riservando `s.control_radius()` a pillola ai soli campi con `.icon(IconName::Search)` o ai bottoni).

---

## 8. Navigazione (`navigazione-scuro.png`, `navigazione-chiaro.png`)

### N1. `PageHeader` dentro una Card somma doppio padding (`36 px`) e sovrappone 4 livelli testuali ridondanti (`← Materie` + `MATERIA`)
- **Gravità**: **MEDIA**
- **Dove**:
  - [navigazione-scuro.png](docs/catture/collaudo-k05-k15/navigazione-scuro.png), [navigazione-chiaro.png](docs/catture/collaudo-k05-k15/navigazione-chiaro.png) (3ª card *"PageHeader con indietro"*)
  - Codice: [page_header.rs](crates/kosmos/src/modules/page_header.rs#L69-L95)
- **Problema osservato**:
  - `PageHeader::render` ([page_header.rs](crates/kosmos/src/modules/page_header.rs#L81-L82)) applica `.px(s.page_pad).pt(s.page_pad).pb_4()` (`20 px` in Athena) perché è pensato per stare in testa a una pagina intera. Quando viene inserito dentro una `Card` o all'interno di un contenitore già dotato di padding, crea un rientro eccessivo a sinistra e in alto.
  - Inoltre, impilare in verticale `← Materie` (`13 px fg2`), seguito a `4 px` da `MATERIA` (`11.5 px fg3`), seguito da `Analisi 1` (`30 px fg`), seguito da `Il dettaglio torna all'elenco` (`16.5 px fg2`) crea 4 stili tipografici diversi in `90 px` e ripete due volte la parola *"Materie / MATERIA"*.
- **Correzione concreta**:
  - In `PageHeader` ([page_header.rs](crates/kosmos/src/modules/page_header.rs#L81)), rendere opzionale il padding esterno (o rimuovere `.px(s.page_pad).pt(s.page_pad)` lasciando che sia il contenitore `Page` a gestire il padding di pagina), e quando `.back(...)` è presente posizionare l'eventuale `eyebrow` sulla stessa riga del bottone `← Materie` (separato da `·`) anziché su una quarta riga impilata.

### N2. Stima della larghezza in `Breadcrumb::fit` basata sul conteggio caratteri anziché sulla larghezza reale
- **Gravità**: **BASSA**
- **Dove**:
  - [navigazione-scuro.png](docs/catture/collaudo-k05-k15/navigazione-scuro.png)
  - Codice: [breadcrumb.rs](crates/kosmos/src/components/breadcrumb.rs#L94-L100)
- **Problema osservato**:
  - `crumb_w` moltiplica `chars().count()` per `font_size * 0.56`. Con etichette ricche di lettere strette (`"Limiti"`, `"Analisi 1"`) sovrastima lo spazio e collassa in `…` prima del necessario; nella cattura, inoltre, l'etichetta `"170 px"` a sinistra è più stretta delle prime tre (`"760 px"`) spostando l'inizio del 4° breadcrumb a sinistra di qualche pixel.
- **Correzione concreta**:
  - Dare larghezza fissa (`w(px(56.))`) alle etichette di misura nella vetrina e in `crumb_w` pesare i caratteri stretti (`i, l, I, 1, ., :, space` = `0.32 * font_size`) separatamente dagli altri (`0.58 * font_size`).

---

## 9. Movimento (`movimento-scuro.png`, `movimento-chiaro.png`)

### M1. Card annidate («Card cliccabile» e «Card 1..8») quasi invisibili in tema chiaro (bianco su bianco senza bordo)
- **Gravità**: **ALTA**
- **Dove**:
  - [movimento-chiaro.png](docs/catture/collaudo-k05-k15/movimento-chiaro.png)
  - Codice: [card.rs](crates/kosmos/src/components/card.rs#L119-L125)
- **Problema osservato**:
  - Guardando [movimento-chiaro.png](docs/catture/collaudo-k05-k15/movimento-chiaro.png), le card interne (*"Card cliccabile: il velo sale in 'fast'"*, *"Card 1"* … *"Card 8"*, e le 3 card *"Numeri che contano"*) sono poste dentro una `Card` di sezione bianca (`#FFFFFF`). Poiché anche le card figlie usano `Level::Surface` (`#FFFFFF`) e non hanno il bordo `1px` `p.line` (vedi punto **S2**), in tema chiaro **spariscono completamente nel fondo bianco**, lasciando visibile solo una debolissima ombra inferiore!
- **Correzione concreta**:
  - Oltre a riattivare sempre `.border_1().border_color(p.line)` su `Card` (punto **S2**), tutte le `Card` annidate dentro un'altra `Card` devono usare `.level(Level::Raised)` (`#EEF1F6` in chiaro, `#1C222E` in scuro), come fatto nel mockup [banco.html](docs/mockup/athena-v2/banco.html#L168-L169) (`.mcard { background: var(--raised); border: 1px solid var(--line); }`).

### M2. Disallineamento d'altezza e di font nella riga «Numeri che contano» (`Ripassi 14` vs `87 %` e `1.250`)
- **Gravità**: **MEDIA**
- **Dove**:
  - [movimento-scuro.png](docs/catture/collaudo-k05-k15/movimento-scuro.png), [movimento-chiaro.png](docs/catture/collaudo-k05-k15/movimento-chiaro.png) (3ª sezione *"Numeri che contano"*)
  - Codice: [count_up.rs](crates/kosmos/src/components/count_up.rs) vs [plot/metric.rs](crates/kosmos/src/plot/metric.rs#L188-L210)
- **Problema osservato**:
  - Nella riga a 3 colonne (*Ripassi 14*, *Esercizi giusti 87 %*, *Parole 1.250*), la prima card (*Ripassi 14*) usa `CountUp` diretto con font proporzionale (`Geist`) ed è più bassa di `~6 px` rispetto alle altre due card (che usano `MetricTile` con font `Geist Mono`), creando uno scalino evidente sul bordo inferiore della prima colonna.
- **Correzione concreta**:
  - Renderizzare `CountUp` con `.font_family(k.theme.fonts.mono)` quando mostra una metrica numerica e dare `.h_full()` alle 3 card della riga.

---

## 10. Tipografia (`tipografia-scuro.png`, `tipografia-chiaro.png` vs `banco.html`)

### T1. Mancata applicazione del `tracking` in GPUI: occhielli (`OCCHIELLO DI SEZIONE`) troppo compressi e titoli `hero`/`display` troppo larghi
- **Gravità**: **ALTA**
- **Dove**:
  - [tipografia-scuro.png](docs/catture/collaudo-k05-k15/tipografia-scuro.png), [tipografia-chiaro.png](docs/catture/collaudo-k05-k15/tipografia-chiaro.png) e tutti gli occhielli delle schermate
  - Codice: [type_scale.rs](crates/kosmos/src/tokens/type_scale.rs#L11-L13) e [text.rs](crates/kosmos/src/components/text.rs#L183-L195)
  - Riferimento mockup: [banco.html](docs/mockup/athena-v2/banco.html#L126-L141)
- **Problema osservato & Differenza dal mockup**:
  - Come documentato nel commento in [type_scale.rs](crates/kosmos/src/tokens/type_scale.rs#L11-L13), GPUI 0.7 non applica il campo `tracking` (`letter-spacing`).
  - L'effetto visivo in [tipografia-scuro.png](docs/catture/collaudo-k05-k15/tipografia-scuro.png) è evidente soprattutto su **`eyebrow` (`OCCHIELLO DI SEZIONE`)**: un testo tutto maiuscolo a `11.5 px` in grassetto (`700`) **senza `letter-spacing: +0.06em`** ha le lettere incollate tra loro (`OCCHIELLO` sembra un blocco unico congestionato).
  - Inoltre nella tabella *"Ruoli"*:
    1. Le etichette a sinistra (`hero`, `display`, `h1`...) sono centrate verticalmente (`items_center`) invece che allineate sulla linea di base (`items_baseline`) del testo d'esempio.
    2. Mancano le specifiche tecniche (`38 / 44 · 700`, `30 / 36 · 600`) presenti nel mockup [banco.html](docs/mockup/athena-v2/banco.html#L134), senza le quali `h2` (`19 px`), `h3` (`16.5 px`) e `body_strong` (`14.5 px`) appaiono come una scala monotona priva di contesto.
- **Correzione concreta**:
  - Finché GPUI non espone `letter_spacing`, compensare sugli occhielli (`eyebrow` / `SectionLabel` / `Subhead`): portare il peso di `eyebrow` in [athena.rs](crates/kosmos/src/presets/athena.rs#L111) da `700` (`BOLD`) a **`600` (`SEMIBOLD`)** con `size: px(11.)` (il peso `700` senza tracking chiude gli occhielli delle lettere maiuscole come `O`, `C`, `E`, `S`), oppure inserire uno spazio sottile (`\u{200A}` hair space) nella funzione helper che formatta gli occhielli uppercase.
  - Nella vetrina Tipografia, allineare le righe della scala con `.items_baseline()`, aggiungere una linea divisoria `1px` `p.line` tra i ruoli e mostrare nella colonna sinistra `"hero · 38/44 · 700"` in `mono` `p.fg3` come in [banco.html](docs/mockup/athena-v2/banco.html#L510-L522).

### T2. Dimostrazione «Cifre tabulari» allineata a sinistra anziché in colonna a destra
- **Gravità**: **MEDIA**
- **Dove**:
  - [tipografia-scuro.png](docs/catture/collaudo-k05-k15/tipografia-scuro.png), [tipografia-chiaro.png](docs/catture/collaudo-k05-k15/tipografia-chiaro.png) (card in basso *"Cifre tabulari"*)
  - Riferimento mockup: [banco.html](docs/mockup/athena-v2/banco.html#L138-L140) e [banco.html](docs/mockup/athena-v2/banco.html#L525-L535)
- **Problema osservato**:
  - Nella card *"Cifre tabulari"* le 5 righe (`1 111,11`, `8 888,88`, `0 000,00`, `1 111,11 (proporzionale)`, `8 888,88 (proporzionale)`) sono tutte stampate in un unico elenco verticale allineato a sinistra senza contenitore. In questo modo il confronto tra `tnum` e proporzionale è confuso e l'etichetta `(proporzionale)` sulla stessa riga impedisce di vedere l'allineamento a destra delle cifre decimali.
- **Correzione concreta**:
  - Affiancare **due riquadri distinti** (`Level::Raised`, `w(px(180.))`, `p_3`, testo allineato a destra): a sinistra *"Con `tnum` (Geist Mono / Tabular)"* dove le virgole di `1 111,11` e `8 888,88` cadono perfettamente incolonnate, e a destra *"Proporzionale"* dove si vede lo slittamento, come in [banco.html](docs/mockup/athena-v2/banco.html#L526-L534).

---

## 11. Colore (`colore-scuro.png`, `colore-chiaro.png` vs `banco.html`)

### K1. Campioni `surface` e `float` indistinguibili dallo sfondo della Card in tema chiaro e privi di ombra `Elevation::Float`
- **Gravità**: **ALTA**
- **Dove**:
  - [colore-chiaro.png](docs/catture/collaudo-k05-k15/colore-chiaro.png) (2ª sezione *"Livelli di superficie"*)
  - Codice: [athena.rs](crates/kosmos/src/presets/athena.rs#L49-L54)
  - Riferimento mockup: [banco.html](docs/mockup/athena-v2/banco.html#L143-L152) e [banco.html](docs/mockup/athena-v2/banco.html#L540-L561)
- **Problema osservato**:
  - In [athena.rs](crates/kosmos/src/presets/athena.rs#L51-L53) per il tema chiaro, sia `surface` sia `float` valgono `#FFFFFF`. Nella sezione *"Livelli di superficie"* di [colore-chiaro.png](docs/catture/collaudo-k05-k15/colore-chiaro.png), i 5 rettangoli (`desk`, `bg`, `surface`, `raised`, `float`) sono appoggiati direttamente sopra una `Card` bianca (`#FFFFFF`) senza che al campione `float` sia applicata l'ombra `Elevation::Float`!
  - Risultato: `surface` e `float` appaiono come due riquadri bianchi vuoti identici allo sfondo della card che li ospita, contraddicendo il sottotitolo della pagina (*"La profondità viene dai cinque livelli di superficie"*).
- **Correzione concreta**:
  - Nella sezione *"Livelli di superficie"*, porre il contenitore dei 5 campioni su sfondo `p.desk` (con bordo `1px` `p.line_strong`), applicare `Elevation::Card` al campione `surface` ed **`Elevation::Float` + `border_color(p.line_strong)`** al campione `float` (oppure mostrare i 5 livelli annidati uno dentro l'altro `desk → bg → surface → raised → float` come in [banco.html](docs/mockup/athena-v2/banco.html#L543-L550)).

### K2. Card «Aura e alone» sottodimensionate con testo compresso e taglio netto del gradiente
- **Gravità**: **ALTA** (vedi anche causa radice in **S3**)
- **Dove**:
  - [colore-scuro.png](docs/catture/collaudo-k05-k15/colore-scuro.png), [colore-chiaro.png](docs/catture/collaudo-k05-k15/colore-chiaro.png) (ultima sezione in basso *"Aura e alone"*)
- **Problema osservato**:
  - Le 3 card dimostrative (*Hero con aura*, *Materia*, *Alone*) sono larghe appena `~170 px` e alte `~76 px` (meno dei `120 px` dell'aura `CardAura::Accent`). In [colore-chiaro.png](docs/catture/collaudo-k05-k15/colore-chiaro.png) l'aura blu e l'aura verde acqua riempiono l'intera card senza sfumare a zero e sbordano sugli angoli inferiori con due macchie grigie scure.
- **Correzione concreta**:
  - Dare alle 3 card dimostrative `.flex_1().min_h(px(136.))` così che occupino tutta la larghezza della riga (`~310 px` ciascuna) e superino i `120 px` di altezza di `CardAura::Accent`, permettendo di apprezzare la sfumatura verticale verso `surface` e applicando il fix di clipping del punto **S3**.

---

## 12. Valutazione dedicata al Preset `mono` (Riftgate: `grafici-mono-scuro.png`, `launcher-mono-scuro.png`)

Giudicato sul suo metro specifico (**denso, monospazio, tecnico, zero gradienti o ombre decorative**), il preset `riftgate-mono` ([mono.rs](crates/kosmos/src/presets/mono.rs)) è **molto convincente**:
- La palette carbonio/ambra (`accent: #E5A00D`, `bg: #0D0F13`, `surface: #12151B`, bordi `1px` netti, raggi stretti `3–8 px`, altezze controllo `30 px`) ha un'eccellente personalità "strumento di ingegneria / terminale Bloomberg".
- In [launcher-mono-scuro.png](docs/catture/collaudo-k05-k15/launcher-mono-scuro.png), grazie al padding compatto (`10 px`) e al corpo `13 px`, i titoli delle card che in Athena venivano troncati (*"Equazioni differenziali"*, *"Continuità e derivabilità"*, *"Statistica descrittiva"*, *"Calcolo con le matrici"*) **entrano tutti per intero senza troncamenti!**
- **Gli unici 2 difetti da correggere in `mono` sono**:
  1. **Il bug di `metric_compact` (Gravità ALTA — punto G3)**: in [grafici-mono-scuro.png](docs/catture/collaudo-k05-k15/grafici-mono-scuro.png) `0,31 %` di errori viene formattato come `0 %` a causa di `format!("{:.0}", ...)` in [plot/metric.rs](crates/kosmos/src/plot/metric.rs#L159).
  2. **Contrasto delle etichette `fg3` (`#5E6472`) su `desk` (`#090A0D`) nei grafici (Gravità MEDIA)**: in [grafici-mono-scuro.png](docs/catture/collaudo-k05-k15/grafici-mono-scuro.png) le cifre degli assi e le etichette del `Gauge` (`0`, `100`) in `#5E6472` a `10 px` sono al limite della leggibilità (~3.2:1). Portare `fg3` in [mono.rs](crates/kosmos/src/presets/mono.rs#L27) da `0x5E6472` a **`0x737B8C`** (~4.6:1).

---

## Elenco Numerato dei Soli Punti ad ALTA Gravità

1. **[S1 — Layout Globale / Dashboard / Calendario / Launcher]** `content_max_w: px(1080.)` in [athena.rs](crates/kosmos/src/presets/athena.rs#L94) spreca ~200 px a `1280 px`, facendo scendere la colonna principale della Dashboard sotto `bp_lg` (`760 px`) e disponendo i 4 KPI in una griglia **2×2 anziché 1×4** (con il grafico *Padronanza nel tempo* tagliato fuori dallo schermo) e comprimendo le colonne di Calendario e Launcher. → *Portare `content_max_w` a `px(1480.)` e `KPI_MIN_W` a `152.0`*.
2. **[S2 / M1 — Card & Tema Chiaro]** In [card.rs](crates/kosmos/src/components/card.rs#L124-L125) il bordo `1px` `p.line` è disattivato quando `card_shadow == true`, facendo sparire i bordi laterali/inferiori delle card e rendendo invisibili (bianco `#FFFFFF` su bianco `#FFFFFF`) le card annidate in [movimento-chiaro.png](docs/catture/collaudo-k05-k15/movimento-chiaro.png) e [colore-chiaro.png](docs/catture/collaudo-k05-k15/colore-chiaro.png). → *Applicare sempre `.border_1().border_color(p.line)` su ogni `Card`, usare `Level::Raised` per le card annidate, portare il padding di `Card` a `s.page_pad` (`20 px`) e `r_xl` a `24 px`*.
3. **[S3 / K2 — CardAura]** In [card.rs](crates/kosmos/src/components/card.rs#L127-L140) `CardAura` ha altezza fissa (`120 px` / `88 px`) e arrotonda solo gli angoli superiori (`rounded_tl`/`rounded_tr`), creando uno stacco a gradino nella Hero card di [dashboard-scuro.png](docs/catture/collaudo-k05-k15/dashboard-scuro.png) e due orecchie grigie scure agli angoli inferiori delle card basse in [colore-chiaro.png](docs/catture/collaudo-k05-k15/colore-chiaro.png). → *Applicare `.rounded(s.r_xl)` su tutti e 4 gli angoli dell'aura, ridurre l'opacità iniziale a `0.12` (chiaro) / `0.13` (scuro) e alzare le card dimostrative in Colore a `min_h(px(136.))`*.
4. **[D1 — Dashboard KPI & MetricTile]** In [metric.rs](crates/kosmos/src/plot/metric.rs#L223) tutte le sparkline dei KPI sono forzate a `Tone::Neutral` (grigio spento senza colore di serie né pallino finale), il delta è su una riga separata invece che come `Pill` a destra del numero, e il 4° KPI mostra uno stato vuoto testuale invece delle barre settimanali del mockup [oggi.html](docs/mockup/athena-v2/oggi.html#L434). → *Aggiungere `.spark_color(Hsla)` + `.end_dot()` a `MetricTile`, affiancare il delta in una `Pill` sulla riga del valore e popolare il 4° KPI*.
5. **[D2 — Dashboard Hero]** Nella Hero card di [dashboard-scuro.png](docs/catture/collaudo-k05-k15/dashboard-scuro.png) mancano sia il doppio anello concentrico (*Tempo trascorso 67%* + *Padronanza 68%* con legenda) sia la sotto-card *«Riprendi da ieri»* con anteprima formula e citazione oro previsti da [oggi.html](docs/mockup/athena-v2/oggi.html#L421-L433). → *Usare `RadialBar` a 2 anelli con legenda e inserire la sotto-card `Level::Raised` in basso nella Hero*.
6. **[C1 — Calendario Settimanale]** In [week.rs](crates/kosmos/src/modules/calendar/week.rs#L335-L345) gli eventi affiancati in [calendario-scuro.png](docs/catture/collaudo-k05-k15/calendario-scuro.png) e [calendario-passo3-trascina.png](docs/catture/collaudo-k05-k15/calendario-passo3-trascina.png) vengono troncati su singola riga a 2 caratteri (**`"An"`**, **`"Fis"`**, **`"Grup|"`**, **`"Ch"`**). → *Quando `cols > 1` (o larghezza `< 110 px`), omettere l'icona da `13 px`, ridurre il padding a `4 px`, usare `ty.caption` (`12 px`) e consentire 2 righe (`.line_clamp(2)`)*.
7. **[C2 — Calendario Filtri e Legenda]** In [calendario-scuro.png](docs/catture/collaudo-k05-k15/calendario-scuro.png) manca l'intera barra secondaria (`.frow` in [calendario.html](docs/mockup/athena-v2/calendario.html#L344)) con i chip filtro per materia a sinistra e la legenda dei 4 tipi di evento (*Lezione*, *Studio*, *Ripasso*, *Esame*) a destra. → *Aggiungere la barra filtri/legenda sotto la toolbar di `Calendar`*.
8. **[A1 — Agenda / Timeline]** In [agenda-chiaro.png](docs/catture/collaudo-k05-k15/agenda-chiaro.png) il riquadro *"Tre tipi di voce"* mostra 3 barre piatte (senza tratteggio né anello) con contrasto insufficiente (~2.1:1) su `"Prova: anello"`, e la Timeline non contiene alcuna voce di tipo `Emphasis`. → *Usare i veri stili `Block`/`Outline`/`Emphasis` con testo `p.fg` e inserire una voce `Emphasis` nella timeline*.
9. **[L1 — Launcher Ricerca Sfocata]** In [launcher-passo2-filtro.png](docs/catture/collaudo-k05-k15/launcher-passo2-filtro.png) la ricerca `"der"` restituisce 16 strumenti su 18 (inclusi *Urti*, *Circuiti*, *Autovalori*) perché [tool_grid/plan.rs](crates/kosmos/src/modules/tool_grid/plan.rs#L65) cerca sottosequenze di lettere sparse anche nelle descrizioni lunghe, e non evidenzia il testo trovato. → *Limitare il match per sottosequenza al solo `name` (richiedendo sottostringa contigua su `summary`/`example`) ed evidenziare i match con `MarkedText`*.
10. **[L2 — Launcher Card Strumenti]** In [launcher-scuro.png](docs/catture/collaudo-k05-k15/launcher-scuro.png) metà dei titoli sono troncati (`"Equazioni differe..."`, `"Continuità e deri..."`) perché [cards.rs](crates/kosmos/src/modules/tool_grid/cards.rs#L62) sottrae `.pr(px(34.))` anche alla riga del titolo per far posto alla stellina (che sta solo sulla riga dell'occhiello). → *Applicare `.pr(px(28.))` solo alla riga dell'occhiello e portare `card_min_w` a `px(260.)`*.
11. **[G1 — Grafico 2D `Plot`]** In [grafici-chiaro-fondo.png](docs/catture/collaudo-k05-k15/grafici-chiaro-fondo.png) e [banco-chiaro.png](docs/catture/collaudo-k05-k15/banco-chiaro.png) ([plot/render.rs](crates/kosmos/src/plot/render.rs#L137-L203)) la legenda è disegnata senza riquadro di sfondo direttamente sopra le curve che la attraversano, e il fondo del canvas usa `p.desk` (`#DCE1EA`, grigio scuro) anziché `p.bg` (`#F5F7FA`). → *Usare `p.bg` come sfondo del canvas e disegnare un box `p.surface.opacity(0.88)` con bordo `1px` `p.line` dietro la legenda*.
12. **[G2 — `RadialBar`]** In [grafici-scuro-fondo.png](docs/catture/collaudo-k05-k15/grafici-scuro-fondo.png) ([rounds.rs](crates/kosmos/src/plot/chart/rounds.rs#L223)) l'anello esterno di `RadialBar` tocca i bordi superiore/inferiore del contenitore e le etichette degli anelli (`Ring.label`) non vengono mostrate in una legenda. → *Aggiungere margine radiale `stroke/2 + 4px` e renderizzare la legenda laterale delle serie*.
13. **[G3 — MetricTile in Preset `mono`]** In [grafici-mono-scuro.png](docs/catture/collaudo-k05-k15/grafici-mono-scuro.png) ([plot/metric.rs](crates/kosmos/src/plot/metric.rs#L158-L160)) `metric_compact: true` formatta ogni valore con `{:.0}`, trasformando **`Errori = 0,31 %` in `0 %`**. → *Applicare `{:.0}` in modalità compatta solo per valori con `value.abs() >= 100.0`*.
14. **[B1 — Banco / Workbench]** In [banco-scuro.png](docs/catture/collaudo-k05-k15/banco-scuro.png) e [banco-chiaro.png](docs/catture/collaudo-k05-k15/banco-chiaro.png) la Console vuota occupa il 30% dell'altezza, la terza card di Readout (`"Regime sottosmorzato"`) è più bassa delle prime due per assenza di `.h_full()`, e l'ultima riga dell'ispettore parametri è tagliata dal bordo inferiore. → *Allineare l'altezza dei Readout con `.h_full()`, aggiungere `.pb_3()` a `ParamInspector` e adottare nella vetrina il layout v2 con `CompactBar`*.
15. **[T1 — Tipografia & Occhielli]** In [tipografia-scuro.png](docs/catture/collaudo-k05-k15/tipografia-scuro.png) ([type_scale.rs](crates/kosmos/src/tokens/type_scale.rs#L11-L13)) l'assenza di `letter-spacing` in GPUI rende gli occhielli maiuscoli (`eyebrow` a `11.5 px` bold `700`) troppo serrati e faticosi da leggere, e la tabella dei ruoli non è allineata sulla baseline né mostra i valori `px/line-height/weight`. → *Passare `eyebrow` a peso `600` (`11 px`), allineare la tabella tipografica con `.items_baseline()` e mostrare le metriche di ciascun ruolo*.
16. **[K1 — Livelli di Superficie in Tema Chiaro]** In [colore-chiaro.png](docs/catture/collaudo-k05-k15/colore-chiaro.png) i campioni `surface` e `float` (entrambi `#FFFFFF`) sono disegnati piatti dentro una card `#FFFFFF` senza ombra `Elevation::Float`, risultando invisibili e identici tra loro. → *Porre la striscia dei campioni su fondo `p.desk` e applicare `Elevation::Card` a `surface` ed `Elevation::Float` a `float`*.

---

## I 3 Interventi che Cambiano di Più (Massima Leva)

1. **Sbloccare la larghezza pagina (`content_max_w: 1480 px`) e il responsive plan di Dashboard, Calendario e Launcher (Punti S1, C1, L2)**:
   Basta modificare due token in [athena.rs](crates/kosmos/src/presets/athena.rs#L94) e il layout degli eventi sovrapposti in [week.rs](crates/kosmos/src/modules/calendar/week.rs#L335-L345) per far tornare i 4 KPI su una riga sola (rivelando il grafico *Padronanza nel tempo* oggi nascosto sotto la piega), eliminare i troncamenti `"An"` / `"Fis"` / `"Grup|"` nel Calendario e far respirare tutti i titoli delle card nel Launcher.
2. **Ripristinare il bordo `1px` (`p.line`) su tutte le `Card`, correggere il clipping di `CardAura` e usare `Level::Raised` per le card annidate (Punti S2, S3, M1, K1, K2)**:
   In un'interfaccia desktop senza `backdrop-filter`, la precisione dei contorni `1px` combinata al riflesso superiore `top_highlight` è ciò che separa Linear/Raycast da un pannello generico. Correggere [card.rs](crates/kosmos/src/components/card.rs#L121-L140) risolve in un colpo solo tutte le patologie del tema chiaro e gli artefatti sugli angoli dell'aura.
3. **Dare colore semantico alle Sparkline dei KPI, sfondo alla legenda di `Plot` e filtro rigoroso alla ricerca del Launcher (Punti D1, G1, G3, L1)**:
   Passare il colore di serie alle `Sparkline` dentro `MetricTile`, disegnare la pillola semitrasparente dietro la legenda di `Plot` (con sfondo `p.bg`), correggere l'arrotondamento `{:.0}` in `mono` e richiedere sottostringhe contigue sulle descrizioni nel Launcher trasforma i componenti dati da "bozza funzionante" a "prodotto rifinito nei dettagli".

---

## Ciò che Funziona Già e Va Preservato

- **Architettura del tema e Palette Scura di Athena ([athena.rs](crates/kosmos/src/presets/athena.rs#L17-L44))**: i toni ossidiana-blu (`#090B10` → `#141821` → `#1C222E`), il blu cobalto `#4C82FB` e gli 8 colori di serie per le materie hanno una saturazione calibrata benissimo, riposante per sessioni di studio prolungate e mai acida.
- **Identità del preset `riftgate-mono` ([mono.rs](crates/kosmos/src/presets/mono.rs))**: non sembra affatto un ripiego del tema Athena, ma un vero design system gemello con carattere proprio (alta densità, zero ombre, bordi industriali netti, ambra `#E5A00D` su carbonio).
- **Navigazione da tastiera e interazioni nel Launcher ([launcher-passo2-frecce-invio.png](docs/catture/collaudo-k05-k15/launcher-passo2-frecce-invio.png), [launcher-passo2-esc.png](docs/catture/collaudo-k05-k15/launcher-passo2-esc.png))**: l'anello di focus `2px` `p.accent` durante la navigazione con le frecce sulla griglia 2D, il flusso a due stadi di `Esc` (svuota ricerca → toglie focus) e i conteggi live dentro i chip di categoria sono progettati con grande cura per l'utente reale.
- **Qualità del rendering di `Heatmap`, `GaugeChart` e `DonutChart` ([grafici-scuro.png](docs/catture/collaudo-k05-k15/grafici-scuro.png), [grafici-chiaro.png](docs/catture/collaudo-k05-k15/grafici-chiaro.png))**: la matrice di ritenzione per materia (con i valori percentuali leggibili dentro ogni cella), l'arco del Gauge e il Donut con totale centrale sono puliti, nitidi e reggono il confronto diretto con librerie web mature.
- **`MiniMonth` nel Calendario ([mini.rs](crates/kosmos/src/modules/calendar/mini.rs))**: l'evidenziazione continua a pillola dell'intera settimana selezionata (`9..15`), il pallino pieno per oggi (`12`) e i puntini colorati degli eventi sotto i numeri dei giorni sono eleganti e immediatamente comprensibili.
