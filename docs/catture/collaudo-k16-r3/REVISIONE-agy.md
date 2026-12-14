# Terza Revisione UI/UX — Vetrina Kosmos (`collaudo-k16-r3`)

Il progresso verso il gate `v1.0.0` è netto: su **7 punti ALTA** aperti nella seconda revisione ([REVISIONE-agy.md](docs/catture/collaudo-k16/REVISIONE-agy.md#L92-L123)), **5 sono completamente risolti** e **2 sono parzialmente risolti** (mancano pochi pixel di rifinitura su *Calendario* e *Banco*). Dall'ispezione completa di tutte le 21 pagine nei 3 temi (`63` catture a `1280×900`) emerge **1 solo punto ALTA nuovo** (il campo di ricerca deformato in verticale in `MasterDetail` nella pagina *Viste*). Restano quindi **3 interventi puntuali** per arrivare a **zero punti ALTA**.

---

## §1. Verifica dei 7 Punti ALTA Precedenti

1. **[D2 — Dashboard Hero: collisione `RadialBar` e doppia legenda]** → **RISOLTO**
   - **Cosa si vede**: In [dashboard-scuro.png](docs/catture/collaudo-k16-r3/dashboard-scuro.png), [dashboard-chiaro.png](docs/catture/collaudo-k16-r3/dashboard-chiaro.png) e [dashboard-mono.png](docs/catture/collaudo-k16-r3/dashboard-mono.png), grazie a `.show_legend(false)` ([round.rs](crates/kosmos/src/plot/chart/round.rs#L86-L89) e [dashboard.rs](crates/kosmos/examples/vetrina/dashboard.rs#L23)) e alle due `Pill` disposte in riga sotto l'anello (`Cluster::new()` in [dashboard.rs](crates/kosmos/examples/vetrina/dashboard.rs#L102)), la legenda duplicata è sparita e il testo centrale **`"27"` / `"giorni"`** ha ampio respiro nel foro centrale senza toccare l'anello interno.

2. **[N1 — Virgola spaziata nei numeri (`8 , 2`, `1 , 4`, `1.284 , 6`, `+1 , 2`)]** → **RISOLTO**
   - **Cosa si vede**: In [dashboard-scuro.png](docs/catture/collaudo-k16-r3/dashboard-scuro.png), [dashboard-chiaro.png](docs/catture/collaudo-k16-r3/dashboard-chiaro.png), [banco-scuro.png](docs/catture/collaudo-k16-r3/banco-scuro.png), [banco-chiaro.png](docs/catture/collaudo-k16-r3/banco-chiaro.png), [grafici-scuro.png](docs/catture/collaudo-k16-r3/grafici-scuro.png) e [grafici-chiaro.png](docs/catture/collaudo-k16-r3/grafici-chiaro.png), l'introduzione di `mono_number` ([mono_number.rs](crates/kosmos/src/components/mono_number.rs#L32-L37), collegato in [metric.rs](crates/kosmos/src/plot/metric.rs#L225), [badge.rs](crates/kosmos/src/components/badge.rs#L128) e [shared.rs](crates/kosmos/src/plot/chart/shared.rs#L77)) mantiene le cifre in `Geist Mono` ma rende `,` e `.` nel font proporzionale `Geist`. I valori **`8,2 h`**, **`↑ +1,2`**, **`1,4 s`**, **`0,07`**, **`1.284,6`**, **`0,31`** e **`42,47`** sono ora compatti e naturali.

3. **[C1 — Calendario Settimanale: soglia `CARD_TIME` su eventi da 60 min e taglio negli eventi affiancati]** → **PARZIALE**
   - **Cosa è risolto**: Con `CARD_TWO = 36.` ([geom.rs](crates/kosmos/src/modules/calendar/geom.rs#L78)) gli eventi non affiancati da 60 minuti (*Ripasso: matrici* Mer 11 e *Ripasso: cinematica* Gio 12) vanno su 2 righe complete in tutti e tre i temi; in [calendario-scuro.png](docs/catture/collaudo-k16-r3/calendario-scuro.png) e [calendario-chiaro.png](docs/catture/collaudo-k16-r3/calendario-chiaro.png) gli eventi affiancati *Analisi 1* e *Fisica 1* mostrano titolo su 1 riga + ora d'inizio (`09:00`, `10:30`).
   - **Cosa resta aperto**:
     1. In [calendario-scuro.png](docs/catture/collaudo-k16-r3/calendario-scuro.png) e [calendario-chiaro.png](docs/catture/collaudo-k16-r3/calendario-chiaro.png), nell'evento affiancato di **Giovedì 12, 09:30–10:30 (*Gruppo di studio*)**, la seconda riga **`"di studio"` è tagliata verticalmente a destra a metà della `"o"` (`"di studic"`)** perché i `4 px + 4 px` di padding interno ([geom.rs](crates/kosmos/src/modules/calendar/geom.rs#L102)) più i `2 px + 2 px` di padding della corsia ([week.rs](crates/kosmos/src/modules/calendar/week.rs#L173)) sottraggono `12 px` a una mezza colonna larga `~60 px`.
     2. In [calendario-mono.png](docs/catture/collaudo-k16-r3/calendario-mono.png), poiché [mono.rs](crates/kosmos/src/presets/mono.rs#L94) ha ancora `content_max_w: px(1080.)` anziché `px(1440.)`, il calendario perde `156 px` di larghezza rispetto ad Athena e tutti gli eventi affiancati si rompono: **`"Analisi"` / `"1"`**, **`"Fisica"` / `"1"`** e **`"Grupp"` / `"o di stu"`** (parola spezzata a metà e troncata).

4. **[D1 — Dashboard KPI: 2ª card (`Serie`) più bassa di ~38 px rispetto alle altre 3]** → **RISOLTO**
   - **Cosa si vede**: In [dashboard-scuro.png](docs/catture/collaudo-k16-r3/dashboard-scuro.png), [dashboard-chiaro.png](docs/catture/collaudo-k16-r3/dashboard-chiaro.png) e [dashboard-mono.png](docs/catture/collaudo-k16-r3/dashboard-mono.png) tutte le 4 card KPI hanno esattamente la stessa altezza e sono allineate sul filo inferiore ([dashboard.rs](crates/kosmos/src/modules/dashboard.rs#L119), [dashboard.rs](crates/kosmos/src/modules/dashboard.rs#L185)).

5. **[B1 — Banco / Workbench: `Card` dell'ispettore che non vincola l'altezza e viene tagliata sul fondo]** → **PARZIALE**
   - **Cosa è risolto**: In [banco-v2-scuro.png](docs/catture/collaudo-k16-r3/banco-v2-scuro.png), [banco-v2-chiaro.png](docs/catture/collaudo-k16-r3/banco-v2-chiaro.png) e [banco-v2-mono.png](docs/catture/collaudo-k16-r3/banco-v2-mono.png) tutti i 4 pannelli e la card `PARAMETRI` entrano per intero nella finestra senza alcun taglio. Anche in [banco-scuro.png](docs/catture/collaudo-k16-r3/banco-scuro.png) e [banco-chiaro.png](docs/catture/collaudo-k16-r3/banco-chiaro.png) il bordo inferiore della `Card` dell'ispettore ([workbench/render.rs](crates/kosmos/src/modules/workbench/render.rs#L50)) è ora visibile e allineato alla Console.
   - **Cosa resta aperto**: In [banco-scuro.png](docs/catture/collaudo-k16-r3/banco-scuro.png) e [banco-chiaro.png](docs/catture/collaudo-k16-r3/banco-chiaro.png), [examples/vetrina/banco.rs](crates/kosmos/examples/vetrina/banco.rs#L87) vincola ancora il banco a `div().h(px(720.))` dentro una finestra da `900 px` (lasciando una fascia vuota di `~130 px` sotto il banco): a causa di quei `720 px`, in basso a sinistra dentro la card dell'ispettore **la riga `"Facoltativo: compare nella scheda del grafico."` viene segata orizzontalmente a metà delle lettere**, nascondendo anche i due controlli sottostanti (*Integratore* e *Tabella dei valori*, visibili invece in [banco-mono.png](docs/catture/collaudo-k16-r3/banco-mono.png)).

6. **[S2 / M1 — `CardGrid` e `MetricTile` annidati dentro una `Card` in tema chiaro restano bianco su bianco]** → **RISOLTO**
   - **Cosa si vede**: In [movimento-chiaro.png](docs/catture/collaudo-k16-r3/movimento-chiaro.png) sia le 8 card di `CardGrid` (*Card 1..8*) sia le 3 `MetricTile` (*Ripassi*, *Esercizi giusti*, *Parole*) usano `.level(Level::Raised)` (`#EEF1F6`, [grid.rs](crates/kosmos/src/modules/grid.rs#L41-L44), [metric.rs](crates/kosmos/src/plot/metric.rs#L121-L124)) e staccano con chiarezza dal fondo `#FFFFFF` della `Card` contenitore.

7. **[N2 — `BarChart`: linea tratteggiata `media 12` che taglia le cifre `11` e `10` sopra le barre]** → **RISOLTO**
   - **Cosa si vede**: In [bars.rs](crates/kosmos/src/plot/chart/bars.rs#L397) e [bars_geom.rs](crates/kosmos/src/plot/chart/bars_geom.rs#L127-L132) la funzione `clear_of_line` sposta sopra la linea di riferimento (`line - len - 3.`) qualsiasi etichetta numerica la cui quota intersechi o disti meno di `3 px` dalla linea tratteggiata.

---

## §2. Punti ALTA Nuovi

### V1. Pagina «Viste» (`MasterDetail` e `SettingsForm`): campo di ricerca esploso verticalmente a `~140 px` di altezza e card interne bianco su bianco in tema chiaro
- **Gravità**: **ALTA**
- **Catture e posizione**:
  - [viste-scuro.png](docs/catture/collaudo-k16-r3/viste-scuro.png), [viste-chiaro.png](docs/catture/collaudo-k16-r3/viste-chiaro.png), [viste-mono.png](docs/catture/collaudo-k16-r3/viste-mono.png) — prima sezione in alto (**`MasterDetail`**, metà sinistra) e seconda sezione (**`SettingsForm`**, card interne *Profilo* e *Aspetto* in tema chiaro).
  - Codice: [master_detail.rs](crates/kosmos/src/modules/master_detail.rs#L215-L221), [field.rs](crates/kosmos/src/components/field.rs#L101-L113), [settings_form.rs](crates/kosmos/src/modules/settings_form.rs#L180), [viste.rs](crates/kosmos/examples/vetrina/viste.rs#L85).
- **Cosa si vede**:
  1. Nella colonna sinistra di `MasterDetail`, il campo di ricerca `"Cerca una materia"` è alto **`~140 px`** (metà dell'intera card da `300 px`!), diventando una gigantesca capsula ovale in `scuro`/`chiaro` e un enorme blocco nero in `mono` che schiaccia le 3 materie (`Analisi 1`, `Fisica 1`, `Geometria`) nella metà inferiore. Ciò accade perché in [master_detail.rs](crates/kosmos/src/modules/master_detail.rs#L221) `Field::new(i).icon(IconName::Search)` è inserito in un `.flex().flex_col().size_full()` senza `.full_width()`: il default di `Field` ([field.rs](crates/kosmos/src/components/field.rs#L112)) applica `.flex_1()`, che in una colonna (`flex_col`) espande la dimensione lungo l'**asse verticale** sovrascrivendo `.h(s.control_h)`.
  2. Sempre in [viste-chiaro.png](docs/catture/collaudo-k16-r3/viste-chiaro.png), sotto `MasterDetail`, `VistePage` avvolge `SettingsForm` in una `Card::new()` (`#FFFFFF`, [viste.rs](crates/kosmos/examples/vetrina/viste.rs#L85)) e `SettingsForm` disegna a sua volta `Card::new()` (`#FFFFFF`, [settings_form.rs](crates/kosmos/src/modules/settings_form.rs#L180)), lasciando le card *Profilo* e *Aspetto* bianco su bianco.

---

## §3. Elenco Numerato dei Soli Punti ALTA Ancora Aperti

1. **[V1 — `MasterDetail` e `SettingsForm` in pagina «Viste»: campo di ricerca deformato a `~140 px` di altezza e card annidate bianco su bianco]**
   - **Gravità**: **ALTA**
   - **Dove**: [viste-scuro.png](docs/catture/collaudo-k16-r3/viste-scuro.png), [viste-chiaro.png](docs/catture/collaudo-k16-r3/viste-chiaro.png), [viste-mono.png](docs/catture/collaudo-k16-r3/viste-mono.png) — [master_detail.rs](crates/kosmos/src/modules/master_detail.rs#L221), [field.rs](crates/kosmos/src/components/field.rs#L101-L113), [settings_form.rs](crates/kosmos/src/modules/settings_form.rs#L180), [viste.rs](crates/kosmos/examples/vetrina/viste.rs#L85).
   - **Problema osservato**: Il campo `"Cerca una materia"` in `MasterDetail` usa `.flex_1()` dentro un `flex_col` a tutta altezza (`300 px`) e si dilata verticalmente a `~140 px`; in `viste-chiaro.png` le card di sezione di `SettingsForm` sono `#FFFFFF` su `#FFFFFF`.
   - **Correzione concreta**:
     1. In [master_detail.rs](crates/kosmos/src/modules/master_detail.rs#L221) aggiungere `.full_width()`: `Field::new(i).icon(IconName::Search).full_width()`.
     2. In [field.rs](crates/kosmos/src/components/field.rs#L101) aggiungere `.max_h(s.control_h)` accanto a `.h(s.control_h)` per impedire che un `Field` senza `.full_width()` possa mai espandersi in verticale dentro un `flex_col`.
     3. In [settings_form.rs](crates/kosmos/src/modules/settings_form.rs#L180) usare `Card::new().level(Level::Raised).children(rows)` (o aggiungere `.level(Level)` a `SettingsForm`).

2. **[C1 — Calendario Settimanale: taglio di `"di studio"` in `scuro`/`chiaro` e rottura degli eventi affiancati in `mono` per `content_max_w: 1080`]**
   - **Gravità**: **ALTA**
   - **Dove**: [calendario-scuro.png](docs/catture/collaudo-k16-r3/calendario-scuro.png), [calendario-chiaro.png](docs/catture/collaudo-k16-r3/calendario-chiaro.png), [calendario-mono.png](docs/catture/collaudo-k16-r3/calendario-mono.png) — [mono.rs](crates/kosmos/src/presets/mono.rs#L94), [geom.rs](crates/kosmos/src/modules/calendar/geom.rs#L102), [week.rs](crates/kosmos/src/modules/calendar/week.rs#L173) e [week.rs](crates/kosmos/src/modules/calendar/week.rs#L338).
   - **Problema osservato**: In `scuro` e `chiaro` l'evento affiancato *Gruppo di studio* (Gio 12, 09:30–10:30) taglia a metà la `"o"` finale (`"di studic"`). In `mono`, il tetto `content_max_w: px(1080.)` restringe la pagina di `156 px` (lasciando bande nere ai lati anche in [dashboard-mono.png](docs/catture/collaudo-k16-r3/dashboard-mono.png) e [launcher-mono.png](docs/catture/collaudo-k16-r3/launcher-mono.png)) e manda a capo gli eventi affiancati come `"Analisi" / "1"`, `"Fisica" / "1"` e `"Grupp" / "o di stu"`.
   - **Correzione concreta**:
     1. In [mono.rs](crates/kosmos/src/presets/mono.rs#L94) portare `content_max_w` da `px(1080.)` a **`px(1440.)`** (allineato ad [athena.rs](crates/kosmos/src/presets/athena.rs#L94)).
     2. In [week.rs](crates/kosmos/src/modules/calendar/week.rs#L173) usare `.px(px(if lane.cols > 1 { 1. } else { 2. }))`, in [geom.rs](crates/kosmos/src/modules/calendar/geom.rs#L102) portare `pad_x` per `narrow` da `4.` a **`3.`**, e in [week.rs](crates/kosmos/src/modules/calendar/week.rs#L338) usare `FontWeight::MEDIUM` quando `fit.compact` è `true` (recuperando `5 px` utili così che `"di studio"` entri intero).

3. **[B1 — Banco (`Oscillatore armonico smorzato`): altezza fissa `720 px` che taglia a metà la riga `"Facoltativo: compare nella scheda del grafico"` nell'ispettore]**
   - **Gravità**: **ALTA**
   - **Dove**: [banco-scuro.png](docs/catture/collaudo-k16-r3/banco-scuro.png), [banco-chiaro.png](docs/catture/collaudo-k16-r3/banco-chiaro.png) — [examples/vetrina/banco.rs](crates/kosmos/examples/vetrina/banco.rs#L87).
   - **Problema osservato**: Mentre la finestra è alta `900 px` (e resta una fascia vuota di `~130 px` sotto il banco), `BancoPage::render` fissa `div().h(px(720.))`, facendo sì che il contenitore `#wb-inspector` seghi orizzontalmente a metà le lettere di `"Facoltativo: compare nella scheda del grafico."` e nasconda *Integratore* e *Tabella dei valori*.
   - **Correzione concreta**: In [examples/vetrina/banco.rs](crates/kosmos/examples/vetrina/banco.rs#L87) portare il contenitore da `div().h(px(720.))` a **`div().h(px(850.))`** (oppure ridurre `.gap_4()` a `.gap_3()` tra i gruppi in [inspector.rs](crates/kosmos/src/instruments/inspector.rs#L181)), così che l'intero gruppo *Analisi* (*Titolo del grafico*, *Integratore*, *Tabella dei valori*) entri senza tagli a metà riga.

---

## §4. Note Rapide MEDIA / BASSA (≤ 10 righe)

- **Dashboard ([dashboard-scuro.png](docs/catture/collaudo-k16-r3/dashboard-scuro.png), [dashboard.rs](crates/kosmos/examples/vetrina/dashboard.rs#L101))**: ridurre `self.anelli` da `176×176 px` a `152×152 px` evita che il titolo della card inferiore *"Padronanza nel tempo"* cada esattamente a cavallo del bordo inferiore della finestra a `900 px`.
- **Dati ([dati-scuro.png](docs/catture/collaudo-k16-r3/dati-scuro.png), [dati.rs](crates/kosmos/examples/vetrina/dati.rs#L128))**: avvolgere `Pill::new(sub)` (*"Nessuna riga selezionata"*) in `div().pt_2().flex()` anziché `div().pt_2()` (che la stira a `1200 px` per tutta la larghezza della card), e regolare l'altezza della tabella da `420 px` a `408 px` per non mostrare `6 px` tagliati della 9ª riga.
- **Tipografia ([tipografia-scuro.png](docs/catture/collaudo-k16-r3/tipografia-scuro.png), [tipografia.rs](crates/kosmos/examples/vetrina/tipografia.rs#L20))**: portare la colonna delle specifiche da `.w(px(200.))` a `.w(px(224.))` così che `"600"` in `body_strong · 14.5/22 · 600` non vada a capo da solo.
- **Navigazione ([navigazione-scuro.png](docs/catture/collaudo-k16-r3/navigazione-scuro.png), [navigazione.rs](crates/kosmos/examples/vetrina/navigazione.rs#L57))**: usare `.flex_none().w(px(52.))` sull'etichetta `"{w} px"` per allineare perfettamente il 4° breadcrumb (`170 px`) ai primi tre.
- **Agenda ([agenda-scuro.png](docs/catture/collaudo-k16-r3/agenda-scuro.png), [agenda.rs](crates/kosmos/examples/vetrina/agenda.rs#L52))**: nella card *"Tre tipi di voce"*, l'intestazione di giorno `"Esempi TRE TIPI"` sotto il titolo della card resta ridondante.

---

## I 3 Interventi che Cambiano di Più

1. **Aggiungere `.full_width()` al `Field` di ricerca in `MasterDetail` e `.max_h(s.control_h)` in `Field` (Punto 1 / V1)**: corregge istantaneamente la voragine di `140 px` nella pagina *Viste* (`scuro`, `chiaro`, `mono`) e mette in sicurezza `Field` in tutti i layout verticali.
2. **Allineare `content_max_w: px(1440.)` in `mono.rs` e ridurre di `2 px` il padding degli eventi affiancati in `week.rs` / `geom.rs` (Punto 2 / C1)**: elimina il taglio di `"di studio"` nel Calendario `scuro`/`chiaro` e risolve in un colpo solo i troncamenti (`"Analisi / 1"`, `"Grupp / o di stu"`) e le bande nere laterali del tema `mono`.
3. **Portare a `850 px` l'altezza di `BancoPage` in `examples/vetrina/banco.rs:87` (Punto 3 / B1)**: elimina il taglio a metà riga su `"Facoltativo: compare nella scheda del grafico."` e mostra per intero l'ispettore in `banco-scuro` e `banco-chiaro`.

---

## Ciò che Funziona Già e Va Preservato

- **Risoluzione chirurgica dei numeri con `mono_number` ([mono_number.rs](crates/kosmos/src/components/mono_number.rs), [dashboard-scuro.png](docs/catture/collaudo-k16-r3/dashboard-scuro.png), [grafici-scuro.png](docs/catture/collaudo-k16-r3/grafici-scuro.png))**: mantenere le cifre in `Geist Mono` e i soli separatori `,`/`.` tra due cifre in `Geist` ha risolto il difetto tipografico più visibile dell'intera vetrina conservando il carattere tecnico dei numeri.
- **Dashboard Hero e riga KPI ([dashboard-scuro.png](docs/catture/collaudo-k16-r3/dashboard-scuro.png), [dashboard-chiaro.png](docs/catture/collaudo-k16-r3/dashboard-chiaro.png), [dashboard-mono.png](docs/catture/collaudo-k16-r3/dashboard-mono.png))**: il doppio anello `176×176 px` senza legenda interna duplicata e le 4 `MetricTile` allineate alla stessa altezza danno alla Dashboard un equilibrio visivo da prodotto finito.
- **Banco v2 e Movimento in tema chiaro ([banco-v2-scuro.png](docs/catture/collaudo-k16-r3/banco-v2-scuro.png), [banco-v2-chiaro.png](docs/catture/collaudo-k16-r3/banco-v2-chiaro.png), [movimento-chiaro.png](docs/catture/collaudo-k16-r3/movimento-chiaro.png))**: `Banco v2` entra ora per intero nei `900 px` con gerarchia e spaziature impeccabili, e la stratificazione `Level::Raised` dentro `Card` in `movimento-chiaro.png` rende il tema chiaro solido quanto lo scuro.
