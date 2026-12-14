# Revisione UI/UX — Collaudo Fase F1 (Voce P-17: Nuova scala spaziatura e controlli)

Ho esaminato nel dettaglio tutte le 11 schermate della baseline (`athena-scuro-1280`, `athena-chiaro-760`, `mono-1280`) e il codice sorgente GPUI corrispondente. Il passaggio alla scala fissa a passo 4 px (`Space`) e l'adozione della densità «comoda» nel preset Mono donano all'interfaccia un respiro pulito, solido e contemporaneo. Tuttavia emergono alcuni difetti visivi evidenti di allineamento, gestione dei flussi responsivi a 760 px e calcolo delle griglie che richiedono correzioni puntuali.

Di seguito l'elenco dei rilievi ordinato per impatto decrescente sull'utente.

---

## 1. Elenco criticità ordinate per impatto

### [ALTA] 1. Ultima riga della matrice di stati tranciata a metà dal bordo inferiore
- **Dove:** [stati.rs](crates/kosmos/examples/vetrina/stati.rs#L80) — schermata `docs/baseline/athena-scuro-1280/38-stati.png`, riga 15 «Carta».
- **Problema osservato:** L'ultima riga della tabella («Carta») è tagliata a metà altezza dal margine inferiore della finestra (900 px): l'anello di focus sotto la colonna `FOCUS` appare come un semicerchio interrotto e i campioni di card sono mozzati. La tabella fissa un'altezza per cella rigida di `h(px(48.))` per 15 righe + intestazione (768 px complessivi); sommata all'intestazione di pagina e ai padding, supera l'altezza disponibile e viene troncata senza scorrimento calcolato.
- **Correzione concreta:** In [stati.rs](crates/kosmos/examples/vetrina/stati.rs#L80), ridurre l'altezza della cella da `h(px(48.))` a `h(px(38.))` (allineandola a `s.control_h_sm + sp.s2` = 30 + 8 px) oppure `h(px(36.))`. Con 15 righe × 38 px = 570 px, l'intera matrice entra con margine nel viewport da 900 px senza alcuna amputazione visiva.

---

### [ALTA] 2. Tile KPI orfana e voragine nera del 75% nella panoramica del monitor
- **Dove:** [dashboard.rs](crates/kosmos/src/modules/dashboard.rs#L71-L81) e [monitor.rs](crates/kosmos/examples/vetrina/monitor.rs#L102-L105) — schermata `docs/baseline/mono-1280/37-monitor.png`, blocco KPI superiori.
- **Problema osservato:** In presenza di 5 tile KPI su una regione principale da 9 colonne (~765 px utili), l'algoritmo `dashboard_plan` calcola una capienza di riga `fit = 4`. Poiché 5 non ha divisori interi in `[4, 3, 2]`, il calcolo ricade su `kpi_cols = 4`. Il risultato infrange direttamente la regola dichiarata nel sorgente (*«Nessuna tile sola in fondo»*): la prima riga ospita 4 tile («Richieste», «Latenza p95», «Errori», «Disponibilità»), mentre la seconda riga contiene solo «Rilasci oggi», lasciando a destra uno spazio vuoto e nero pari a 3 colonne intere (75% della larghezza).
- **Correzione concreta:** In [dashboard.rs](crates/kosmos/src/modules/dashboard.rs#L75-L81), quando `n % want != 0`, bilanciare le righe: per `n = 5` con `want = 4`, impostare `kpi_cols = 3`, suddividendo le metriche in un layout simmetrico 3 + 2 (tile larghe ciascuna ~245 px con `gap` di 16 px); in alternativa, delegare la visualizzazione a `MetricRow`, che distribuisce uniformemente le card per riga senza vuoti residui.

---

### [ALTA] 3. Collasso del rail e scomparsa del ProgressRing nella Hero a 760 px
- **Dove:** [athena.rs](crates/kosmos/src/presets/athena.rs#L98) e [dashboard.rs](crates/kosmos/examples/vetrina/dashboard.rs#L58-L68) — schermata `docs/baseline/athena-chiaro-760/08-dashboard.png`.
- **Problema osservato:** A 760 px di larghezza finestra, la barra di navigazione laterale resta espansa a larghezza intera (`236 px`), perché la soglia `compact_below` in Athena è fissata a soli `720 px`. Rimangono così solo ~476 px utili per il contenuto principale. Di conseguenza:
  1. Il modulo ad anelli `RadialBar` va a capo sotto il testo di benvenuto aggiungendo 176 px di ingombro verticale.
  2. La scheda interna `resume()` viene spinta verso il fondo e il blocco a destra contenente il `ProgressRing` (62%) con il badge `+7 in 3 giorni` va a capo sotto i pulsanti e finisce oltre il margine inferiore della finestra (y > 900 px), risultando tagliato fuori e invisibile al primo sguardo.
- **Correzione concreta:**
  1. In [athena.rs](crates/kosmos/src/presets/athena.rs#L98), allineare la soglia di compattamento del rail portando `compact_below` da `px(720.)` a `px(820.)` (pari a `dock_below`). A 760 px il rail passerà a `rail_w_compact: px(64.)`, liberando immediatamente **172 px utili** di larghezza (da 476 px a 648 px).
  2. In [dashboard.rs](crates/kosmos/examples/vetrina/dashboard.rs#L64), su schermi compatti o schede strette ridurre la dimensione del `ProgressRing` da `px(88.)` a `px(60.)` e mantenere `items_center()` senza forzare il wrap del blocco di riepilogo.

---

### [MEDIA] 4. NumberInput: testo allineato a sinistra con vuoto asimmetrico nel controllo
- **Dove:** [number_input.rs](crates/kosmos/src/components/number_input.rs#L202-L215) — schermata `docs/baseline/athena-chiaro-760/40-inserimento.png`.
- **Problema osservato:** Il controllo `NumberInput` impone una larghezza fissa hardcoded di `s.control_h * 5.` (190 px in Athena). Tuttavia l'input testuale interno allinea il numero a sinistra: il valore (es. `3.5`, `12`, `4`) risulta attaccato al pulsante decremento `—`, lasciando a destra una voragine vuota di oltre 90 px prima dell'unità o del pulsante `+`. Nel campo «Anno» (senza unità) il disallineamento è particolarmente stridente.
- **Correzione concreta:** In [number_input.rs](crates/kosmos/src/components/number_input.rs#L213), impostare l'allineamento orizzontale del testo al centro (`text_align(TextAlign::Center)`) oppure ridurre la larghezza predefinita del controllo a `s.control_h * 3.8` (144 px in Athena, 114 px in Mono), lasciando uno spazio simmetrico e compatto attorno al numero.

---

### [MEDIA] 5. Disallineamento della card «Padronanza nel tempo» per larghezza fissa hardcoded
- **Dove:** [campi.rs](crates/kosmos/examples/vetrina/campi.rs#L91) — schermate `docs/baseline/athena-chiaro-760/13-campi.png` e `docs/baseline/athena-scuro-1280/13-campi.png`.
- **Problema osservato:** La card «Padronanza nel tempo» è racchiusa in un contenitore a larghezza fissa `div().w(px(420.))`, mentre tutte le altre card della pagina usano `.fill()`. Sia a 1280 px che a 760 px, la card si interrompe lasciando un vuoto asimmetrico a destra che spezza la linea dei margini. Inoltre, i 5 pill d'azione nell'intestazione sono costretti a spezzarsi su due righe perché 420 px non sono sufficienti a contenerli affiancati al titolo.
- **Correzione concreta:** In [campi.rs](crates/kosmos/examples/vetrina/campi.rs#L91), rimuovere il vincolo `div().w(px(420.))` e applicare `.fill()` anche a questa card. A 1280 px i pill rimarranno in riga con il titolo; a 760 px la card seguirà fedelmente i margini della griglia.

---

### [MEDIA] 6. Orfano tipografico «8.» nel messaggio d'errore del campo di testo
- **Dove:** [campi.rs](crates/kosmos/examples/vetrina/campi.rs#L29) — schermate `docs/baseline/athena-scuro-1280/13-campi.png` e `docs/baseline/athena-chiaro-760/13-campi.png`, campo «Vincolo aggiuntivo».
- **Problema osservato:** La stringa d'errore *«Dopo «e» manca la seconda condizione. Scrivi per esempio x > 3 e x < 8.»* supera di pochi pixel la larghezza utile e va a capo separando la cifra e il punto finale: la seconda riga contiene esclusivamente `8.`. Questo orfano appesantisce il modulo occupando un'intera riga verticale supplementare.
- **Correzione concreta:** Inserire uno spazio indivisibile (`\u{00A0}`) tra `x <` e `8.`, oppure snellire il testo: `"Dopo «e» manca una condizione. Es.: x > 3 e x < 8."` (53 caratteri contro 71), permettendo al messaggio di stare comodamente su una sola riga sia nella mezza colonna a 1280 px sia a 760 px.

---

### [MEDIA] 7. PageHeader Inline: pulsante d'azione sprofondato sulla linea base del sottotitolo
- **Dove:** [page_header.rs](crates/kosmos/src/modules/page_header.rs#L81) — schermata `docs/baseline/athena-scuro-1280/12-moduli.png`, card «Intestazione sola».
- **Problema osservato:** Con lo stile `PageHeaderStyle::Inline` (preset Athena), l'intestazione usa `.items_end().justify_between()`. Quando sono presenti occhiello maiuscolo (`PAGEHEADER`), titolo display (`Intestazione sola`) e sottotitolo (`Per una pagina che non è una Page`), il pulsante primario `[Azione]` si ancora alla base inferiore dell'intero blocco. Visivamente il pulsante sembra «caduto» in basso, separato dal titolo a cui appartiene.
- **Correzione concreta:** In [page_header.rs](crates/kosmos/src/modules/page_header.rs#L81), sostituire `.items_end()` con `.items_center()` (o allineare l'azione al blocco titolo tramite `items_start().pt(sp.s1)`), mantenendo il baricentro dell'azione allineato al titolo principale.

---

### [MEDIA] 8. DataTable: voragine vuota del 45% a destra nella tabella da 100.000 righe
- **Dove:** [dati.rs](crates/kosmos/examples/vetrina/dati.rs#L73) e [mod.rs](crates/kosmos/src/data/mod.rs#L68-L72) — schermata `docs/baseline/athena-scuro-1280/01-dati.png`.
- **Problema osservato:** Il contenitore della tabella virtualizzata si estende per l'intera larghezza della card, ma le 4 colonne hanno larghezze statiche fisse (180 + 120 + 120 + 130 = 550 px). Su oltre 980 px utili, la parte destra della tabella è completamente deserta, in netto contrasto con la tabella sottostante («Righe interattive») che usa giustamente `.grow()`.
- **Correzione concreta:** In [dati.rs](crates/kosmos/examples/vetrina/dati.rs#L73), impostare `.grow()` sulla prima colonna: `Column::text("Campione").grow()`, oppure abilitare il ridimensionamento proporzionale delle colonne numeriche (`Quota` e `Residuo` a 180 px, `Campione` a 320 px).

---

### [BASSA] 9. Scorciatoia keycap `/` fluttuante all'esterno della barra di ricerca
- **Dove:** [campi.rs](crates/kosmos/examples/vetrina/campi.rs#L89) — schermate `docs/baseline/athena-scuro-1280/13-campi.png` e `docs/baseline/mono-1280/13-campi.png`.
- **Problema osservato:** Nella card «Ricerca alta», il tasto `Kbd::new("/").keycap()` è posizionato come fratello esterno al campo di ricerca dentro un container flex su sfondo `raised`. L'effetto visivo è di un tasto flottante staccato dall'input, violando il pattern canonico dei motori di ricerca moderni.
- **Correzione concreta:** Rimuovere il layout esterno e sfruttare la proprietà nativa del componente: `Field::new(&self.search).trailing(Kbd::new("/").keycap())`, posizionando il keycap all'interno dell'estremità destra del campo con padding interno `pr(sp.s3)` (12 px).

---

### [BASSA] 10. ParamInspector: distanza verticale compressa tra slider e label successiva
- **Dove:** [inspector.rs](crates/kosmos/src/instruments/inspector.rs#L292) — schermate `13-campi.png` (Athena e Mono).
- **Problema osservato:** Nell'ispettore parametri, il cursore `Slider` della riga «Massa» ha un thumb circolare che sporge oltre la traccia. Lo spazio tra la base del thumb e l'etichetta «Costante elastica» sottostante è di soli 10 px complessivi (`sp.s1` py + `sp.s0_5` gap + `sp.s1` py = 10 px), dando una sensazione visiva di schiacciamento.
- **Correzione concreta:** In [inspector.rs](crates/kosmos/src/instruments/inspector.rs#L292), aumentare l'interlinea tra le righe portando il gap da `sp.s0_5` (2 px) a `sp.s2` (8 px), garantendo una separazione visiva netta di 16 px tra controllo e nuova etichetta.

---

### [BASSA] 11. Contrasto al limite dell'invisibilità per le opzioni disabilitate in Athena chiaro
- **Dove:** [radio.rs](crates/kosmos/src/components/radio.rs#L94-L96) e [palette.rs](crates/kosmos/src/tokens/palette.rs) — schermata `docs/baseline/athena-chiaro-760/40-inserimento.png`.
- **Problema osservato:** Nel tema chiaro di Athena, il cerchio del radio button disattivato e il testo «Attiva» hanno un contrasto stimato inferiore a 1.8:1 sul fondo bianco (`#FFFFFF`). L'opzione non appare semplicemente disattivata, ma sembra quasi sbiadita/cancellata dallo schermo.
- **Correzione concreta:** Calibrare la funzione `disabled_of` per il tema chiaro in modo che il testo mantenga un contrasto minimo di 2.5:1 (usando `mix(p.fg3, p.surface, 0.45)`) e assegnare al bordo del cerchio disattivato il valore minimo `p.line_strong`.

---

## 2. I 3 interventi con il maggiore impatto visivo e funzionale

1. **Riconfigurazione responsive a 760 px (Soglia compattamento rail a 820 px):**
   È l'intervento singolo che trasforma completamente la fruibilità su schermi piccoli. Passando il rail a 64 px sotto 820 px, il contenuto recupera 172 px orizzontali: la Hero non collassa in verticale, il blocco «Riprendi da ieri» non viene spinto oltre il bordo inferiore e l'intera interfaccia respira.
2. **Bilanciamento griglia KPI in `dashboard_plan` (Eliminazione tile orfane):**
   Risolve la grave asimmetria visiva vista in `37-monitor.png`, assicurando che 5 elementi si distribuiscano sempre in un layout coerente (3 + 2 anziché 4 + 1 con tre colonne vuote), restituendo dignità geometrica ai cruscotti operativi.
3. **Calibrazione altezza righe nella matrice di stati (`stati.rs` a 38 px):**
   Garantisce che tutti i componenti e i rispettivi stati di interazione (soprattutto focus ring e bordi inferiori di «Carta») siano interamente visibili a colpo d'occhio senza alcuna mutilazione visiva alla risoluzione di riferimento (900 px).

---

## 3. Cosa funziona già egregiamente e va preservato

- **Leggibilità del preset Mono (Riftgate):**
  L'adozione della densità «comoda» sul tema monocromatico è un successo straordinario. Il font monospace Geist Mono è pulitissimo; il ciano di accento (`#38D9FF`) sui link («Usa l'esempio»), sulle timeline («Adesso») e sugli stati selezionati fornisce un'ancora visiva impeccabile senza generare rumore cromatico. I contrasti dei grafici e delle serie temporali in `37-monitor.png` sono nitidi e professionali.
- **Allineamento orizzontale e gerarchia dei controlli in riga:**
  I pulsanti della stessa famiglia mantengono altezze rigorosamente uniformi (38 px in Athena, 30 px in Mono). Nella Hero della dashboard (`08-dashboard.png`), l'affiancamento tra il pulsante primario pill `[▷ Riprendi]` e il ghost `Scegli un altro concetto` mostra una coincidenza perfetta della linea base del testo.
- **Integrità responsive a 760 px nei form:**
  Come dimostrato da `13-campi.png` e `40-inserimento.png`, non compare alcuno scorrimento orizzontale parassita. Il collasso delle griglie da 2 a 1 colonna per i campi modulo (`Grid::col`) è solido, naturale e privo di sovrapposizioni tra label e controlli.

---

## 4. Riepilogo sintetico dei soli punti ALTA (Checklist)

- [ ] **`38-stati.png` — Riga «Carta» tagliata:** Ridurre l'altezza cella in [stati.rs:80](examples/vetrina/stati.rs#L80) da `h(px(48.))` a `h(px(38.))` per evitare il troncamento dell'anello di focus e del controllo sul fondo dello schermo.
- [ ] **`37-monitor.png` — Tile KPI orfana con vuoto del 75%:** Riformulare l'algoritmo in [dashboard.rs:75-81](crates/kosmos/src/modules/dashboard.rs#L75-L81) per suddividere 5 tile in 3 + 2 (colonne = 3) anziché 4 + 1.
- [ ] **`08-dashboard.png` (760 px) — Rail ingombrante e ProgressRing nascosto sotto il fold:** Portare `compact_below` in [athena.rs:98](crates/kosmos/src/presets/athena.rs#L98) a `px(820.)` per compattare il rail a 64 px a 760 px di larghezza finestra e recuperare 172 px per il modulo hero.

## Esito dell'orchestratore (2026-11-25)

- ALTA 1 (`38-stati`, riga «Carta» tagliata): **respinta**, la pagina scorre (`examples/vetrina/stati.rs:102` `overflow_y_scroll`); la cattura è del primo schermo.
- ALTA 2 (`37-monitor`, 5 KPI → 4 + 1): **confermata**, `dashboard_plan` viola la sua regola «nessuna tile sola in fondo»; correzione nel ramo wt/dash5.
- ALTA 3 (`08-dashboard` a 760 px, rail espanso): **non corretta qui**, `compact_below: 720` è un valore del preset Athena preso dall'anteprima approvata e il contenuto sotto il bordo scorre; annotata per il proprietario in PROSSIMO.md (portare `compact_below` a 820 cambia anche Athena).
- MEDIA e BASSA: non corrette in P-17 (rifiniture, nessun traguardo le chiede).
