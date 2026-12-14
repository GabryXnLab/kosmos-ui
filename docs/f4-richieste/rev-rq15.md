Revisione UI/UX di **MasterDetail ad albero** e **Field::revealable** sui tre temi (*athena scuro*, *athena chiaro*, *mono*) e in layout stretto (`760 px`), basata sugli screenshot allegati e sul codice sorgente.

---

## Elenco dei problemi (ordinato per impatto sull'utente)

### 1. Bersaglio di rilascio `After` incoerente su una cartella aperta
- **Gravità**: Alta
- **Dove**: [master_detail_tree.rs](crates/kosmos/src/modules/master_detail_tree.rs#L136-L143), [master_detail_tree.rs](crates/kosmos/src/modules/master_detail_tree.rs#L178-L185) (`MasterDetail ad albero`)
- **Problema osservato**: Quando una cartella è aperta (es. `Casa` in [12-moduli.png](docs/baseline/athena-scuro-1280/12-moduli.png), con `eps` e `zeta` subito sotto), trascinando sul quarto inferiore (`frac >= 0.75`) si attiva `DropAt::After`. La linea blu compare sul bordo inferiore di `Casa`, cioè **tra `Casa` e il primo figlio `eps`**, ma `move_for` sposta la voce al genitore di `Casa` prima del fratello successivo (`eta`) — cioè visivamente **dopo `zeta`**, due righe più in basso rispetto a dove l'utente ha visto l'indicatore.
- **Correzione concreta**: In `drop_target`, distinguere cartelle aperte e chiuse (`row.open == Some(true)` vs `Some(false)`): su una cartella **aperta** riservare `frac < 0.25` a `DropAt::Before` e tutto `frac >= 0.25` a `DropAt::Into` (oppure `DropAt::Before(primo_figlio)` nel quarto basso), lasciando `DropAt::After` sul quarto inferiore solo alle cartelle **chiuse**.

### 2. Indicatori di rilascio `Into` e `drop_line` ambigui e tagliati sugli angoli arrotondati
- **Gravità**: Alta
- **Dove**: [moduli-drop-chiaro.png](file://~/.claude/jobs/631e2264/tmp/rq15/moduli-drop-chiaro.png), [moduli-drop-scuro.png](file://~/.claude/jobs/631e2264/tmp/rq15/moduli-drop-scuro.png), [moduli-drop-mono.png](file://~/.claude/jobs/631e2264/tmp/rq15/moduli-drop-mono.png); [master_detail_list.rs](crates/kosmos/src/modules/master_detail_list.rs#L102-L105), [master_detail_list.rs](crates/kosmos/src/modules/master_detail_list.rs#L156-L157), [master_detail_list.rs](crates/kosmos/src/modules/master_detail_list.rs#L184) (`MasterDetail ad albero`)
- **Problema osservato**:
  1. In `moduli-drop-chiaro.png`, la cartella `Laboratorio` in stato `Into` usa solo `p.soft(p.accent)` (blu all'11% su `#FFFFFF`, ~`#E8EFFB`) senza bordo (`border_color` rimane trasparente, a differenza di `TreeView` in [render.rs](crates/kosmos/src/components/tree/render.rs#L237)): risulta visivamente quasi indistinguibile dalla riga selezionata `alfa` sottostante (`p.raised = #EEF1F6`).
  2. La `drop_line` sotto `alfa` (`h = focus_ring_w = 2 px`) è posizionata a `bottom_0()` dentro una riga con raggio `r_md` (`16 px` in Athena, `10 px` in Mono). Negli angoli inferiori di `alfa` (ben visibile in `moduli-drop-chiaro.png` e `moduli-drop-mono.png`), la linea orizzontale taglia e sborda rispetto alla curvatura della pillola, ed è priva di marcatore sinistro che chiarisca il livello di rientro.
- **Correzione concreta**:
  1. Sulle righe con `into == true`, applicare `.border_1().border_color(p.accent)` (spessore `s.hairline` = `1 px`) in aggiunta a `bg(p.soft(p.accent))`.
  2. Spostare `drop_line` fuori dal bordo della riga (`top(-s.hairline)` / `bottom(-s.hairline)`, cioè `-1 px`, centrata nel gap `sp.s0_5 = 2 px`) e aggiungere all'estremità sinistra un pallino pieno `bg(p.accent)` di diametro `sp.s1_5` (`6 px`, `rounded_full()`), così la profondità di inserimento (`0 px` vs `sp.s5`) si legge a colpo d'occhio senza tagliare i raggi `r_md`.

### 3. Focus ring dell'occhio in collisione con il bordo del campo in `mono` e bersaglio sotto i 24 px
- **Gravità**: Alta
- **Dove**: [campi-focus-mono.png](file://~/.claude/jobs/631e2264/tmp/rq15/campi-focus-mono.png), [campi-focus-scuro.png](file://~/.claude/jobs/631e2264/tmp/rq15/campi-focus-scuro.png); [field.rs](crates/kosmos/src/components/field.rs#L205), [mono.rs](crates/kosmos/src/presets/mono.rs#L90-L92), [interact/mod.rs](crates/kosmos/src/components/interact/mod.rs#L184-L193) (`Field::revealable`)
- **Problema osservato**:
  1. In `campi-focus-mono.png`, l'`IconButton` dell'occhio su «Chiave di accesso» ha lato `s.control_h_xs = 22 px` dentro un `Field` alto `30 px` (`28 px` interni). Poiché `IconButton` usa `Ring::Outside` (`ring_out = shape.stroke (2 px) + focus_ring_w (2 px) = 4 px` per lato), l'anello ciano è alto `22 + 8 = 30 px` e **tocca e si sovrappone ai bordi superiore e inferiore del campo**. Anche in `campi-focus-scuro.png` (`24 px` in `38 px`), restano solo `2 px` verticali contro `7 px` a destra.
  2. Il lato `22 px` in `mono` è inferiore a `controls.min_target` (`24 px`, WCAG 2.5.8), come già annotato in [shape.rs](crates/kosmos/src/tokens/shape.rs#L22-L24).
- **Correzione concreta**: Portare il lato dei mini-pulsanti dentro `Field` (`revealable` e `clearable`) a `s.control_h_xs.max(c.min_target)` (`24 px` in tutti i temi) e usare `Ring::Inside` (o anello interno al bordo del pulsante senza sporgenza `ring_out`) per i bottoni incassati dentro un `Field`.

### 4. Valore segreto esposto in chiaro al `Probe` dell'ispettore / accessibilità
- **Gravità**: Alta
- **Dove**: [field.rs](crates/kosmos/src/components/field.rs#L166) (`Field::revealable`)
- **Problema osservato**: La sonda `Probe::new(Role::TextInput).text(self.state.read(cx).value())` trasmette il testo reale (`"chiave-di-prova"` in [campi.rs](crates/kosmos/examples/vetrina/campi.rs#L54)) anche quando `state.read(cx).presentation().is_masked()` è `true`, esponendo il segreto in chiaro nei dump dell'ispettore/tecnologie assistive.
- **Correzione concreta**: Quando `self.state.read(cx).presentation().is_masked()` è `true`, passare a `Probe::text` una stringa di pallini di lunghezza equivalente (o un valore oscurato fisso) anziché il testo in chiaro.

### 5. Clic/Tab sull'occhio spegne il focus visivo del campo e ruba il cursore di testo
- **Gravità**: Alta
- **Dove**: [campi-focus-scuro.png](file://~/.claude/jobs/631e2264/tmp/rq15/campi-focus-scuro.png), [campi-focus-mono.png](file://~/.claude/jobs/631e2264/tmp/rq15/campi-focus-mono.png); [field.rs](crates/kosmos/src/components/field.rs#L140-L165), [field.rs](crates/kosmos/src/components/field.rs#L205), [field_revealable.rs](crates/kosmos/tests/field_revealable.rs#L88-L95) (`Field::revealable`)
- **Problema osservato**: `field.rs:140` calcola `focused` solo su `self.state.read(cx).focus_handle(cx).contains_focused(window, cx)`, ignorando `inside`. Quando l'utente clicca o preme `Tab` sull'occhio, il focus lascia `InputState` e passa all'`IconButton`: il campo perde bordo `p.accent`, anello esterno e cursore di scrittura, apparendo visivamente disattivato mentre l'utente sta ancora controllando ciò che ha digitato.
- **Correzione concreta**: Calcolare `focused` usando `inside` quando `revealable` è attivo (così il bordo `p.accent` del `Field` resta acceso anche col fuoco sull'occhio) e, se l'attivazione dell'occhio avviene da mouse (non da tastiera), riportare il focus sull'`InputState` (`s.focus(w, cx)`) mantenendo invece la fermata `Tab` raggiungibile da tastiera.

### 6. Selezione quasi impercettibile nel tema `mono`
- **Gravità**: Alta
- **Dove**: [12-moduli.png](docs/baseline/mono-1280/12-moduli.png); [master_detail_list.rs](crates/kosmos/src/modules/master_detail_list.rs#L156), [mono.rs](crates/kosmos/src/presets/mono.rs#L20-L21) (`MasterDetail ad albero`)
- **Problema osservato**: In `mono-1280/12-moduli.png`, la riga selezionata `alfa` usa solo `bg(p.raised)` (`#181818`) su `p.surface` (`#111111`) — un contrasto minimo (~1.10:1). Poiché le righe della demo non hanno `it.icon` (l'unico elemento che diventava `p.accent` a riga `172`), nessun pixel ciano `#38D9FF` né alcuna barra laterale segnala la selezione. Anche in `athena-chiaro` (`#EEF1F6` su `#FFFFFF`) la selezione è molto debole.
- **Correzione concreta**: Usare per le righe selezionate/attive la convenzione di `TreeView` ([render.rs](crates/kosmos/src/components/tree/render.rs#L235-L242)): fondo `p.soft(p.accent)` (o `p.raised` + barra laterale sinistra `w(s.bar)` = `3 px` in `p.accent` per la voce `state.active` e titolo `p.fg`), rendendo immediata la riga attiva in tutti e tre i temi.

### 7. Zona di rilascio in radice irraggiungibile quando l'albero scorre
- **Gravità**: Alta
- **Dove**: [12-moduli.png](docs/baseline/athena-scuro-1280/12-moduli.png), [12-moduli.png](docs/baseline/athena-chiaro-1280/12-moduli.png); [master_detail_list.rs](crates/kosmos/src/modules/master_detail_list.rs#L227-L240) (`MasterDetail ad albero`)
- **Problema osservato**: In `12-moduli.png` (altezza `380 px`), l'albero supera il riquadro (`zeta` è già tagliata dal velo inferiore e `eta`, `theta`, `iota` sono sotto lo scorrimento). Poiché `root_zone` è appesa in coda dentro `ScrollArea`, è completamente fuori schermo finché non si scorre fino all'ultima riga: l'utente non ha un bersaglio immediato per riportare in radice una voce trascinata da una cartella.
- **Correzione concreta**: Consentire il rilascio in radice anche trascinando oltre la soglia sinistra (entro `indent` `0`) rispetto a una riga annidata, oppure ancorare una striscia di rilascio `DropAt::Root` al fondo dell'area visibile di `ScrollArea` durante un drag attivo.

### 8. Tre stati di focus scollegati, `Tab` su ogni riga, `Esc` legato al focus e sparizione su `Alt+→`
- **Gravità**: Alta
- **Dove**: [master_detail_list.rs](crates/kosmos/src/modules/master_detail_list.rs#L122), [master_detail_list.rs](crates/kosmos/src/modules/master_detail_list.rs#L151-L157), [master_detail_dnd.rs](crates/kosmos/src/modules/master_detail_dnd.rs#L136-L180), [master_detail.rs](crates/kosmos/src/modules/master_detail.rs#L330-L340) (`MasterDetail ad albero`)
- **Problema osservato**:
  1. Le righe usano `Control::new(...)` **senza `.roving()`**: ogni voce dell'albero è un Tab stop separato, e il focus `Tab` (anello esterno) è scollegato da `self.sel` e da `self.cursor` (frecce Su/Giù); inoltre `activate` sposta il focus sul contenitore `t.focus`, facendo sparire l'anello appena attivata la riga.
  2. Il cursore da tastiera sulle cartelle è solo un bordo da `1 px` (`border_1().border_color(p.accent)` invece di `focus_ring_w = 2 px`) e il `Control` delle cartelle (`Role::ListItem`) non dichiara nell'etichetta accessibile lo stato aperto/chiuso né il conteggio (`"4"`).
  3. `Esc` durante il drag ascolta solo `on_key_down` su `self.focus`, che però viene focalizzato solo in `on_click` (rilascio), non all'inizio di `on_drag`: se il focus era nel campo di ricerca o altrove, `Esc` non annulla il trascinamento.
  4. Premendo `Alt+→` (`Shift::In`) per spostare una voce dentro una cartella **chiusa** (`Rack 2`), la voce scompare dietro la cartella chiusa restando selezionata; il successivo passo `↓` non la trova in `stops` e fa saltare il cursore in cima all'albero.
- **Correzione concreta**:
  1. Adottare `FocusGroup` + `.roving()` su `Control` (un solo Tab stop per l'albero, frecce sincronizzate con il focus reale e anello da `2 px` coerente su righe e cartelle), includendo stato aperto/chiuso e conteggio nel nome accessibile delle cartelle.
  2. Spostare la focalizzazione di `self.focus` su `on_mouse_down` / avvio `on_drag` (o usare `capture_key_down`) così `Esc` annulla sempre il drag.
  3. Quando `Shift::In` (`Alt+→`) sposta dentro una cartella chiusa, aprirla automaticamente (`toggle(s, Some(true), cx)`).

### 9. Gerarchia visiva invertita tra cartella padre e figli senza icona
- **Gravità**: Media
- **Dove**: [12-moduli.png](docs/baseline/athena-scuro-1280/12-moduli.png), [12-moduli.png](docs/baseline/mono-1280/12-moduli.png); [master_detail_list.rs](crates/kosmos/src/modules/master_detail_list.rs#L150-L182) (`MasterDetail ad albero`)
- **Problema osservato**: Il titolo della cartella `Laboratorio` inizia dopo padding (`s3`), chevron (`12 px`), `gap(s3)`, icona cartella (`18 px`/`16 px`) e `gap(s3)`, cioè a `66 px` (`60 px` in Mono). I figli `alfa` e `beta` (profondità 1, senza icona né chevron) hanno solo `pl(s5) + px(s3)` = `32 px` (`26 px` in Mono): il testo `alfa` inizia **~34 px più a sinistra** del titolo della propria cartella `Laboratorio`, e la freccia `>` di `Rack 2` si allinea sotto la `a` di `alfa`, indebolendo la lettura della struttura ad albero.
- **Correzione concreta**: Riservare nelle righe non-cartella uno spazio di allineamento pari alla colonna del chevron (`s.icon_xs` = `12 px` + `gap`) oppure disegnare le guide verticali dell'albero (`w(s.hairline)` = `1 px` in `p.line`, come in [render.rs](crates/kosmos/src/components/tree/render.rs#L238-L241)), allineando i figli visivamente sotto/dentro il contenuto della cartella.

### 10. Pallini di mascheramento bassi sulla baseline e icona occhio troppo grande in `Field::revealable`
- **Gravità**: Media
- **Dove**: [13-campi.png](docs/baseline/athena-scuro-1280/13-campi.png), [13-campi.png](docs/baseline/mono-1280/13-campi.png); [field.rs](crates/kosmos/src/components/field.rs#L175), [icon_button.rs](crates/kosmos/src/components/icon_button.rs#L92) (`Field::revealable`)
- **Problema osservato**: In tutte le catture (soprattutto in `mono` a `30 px` di altezza), i caratteri mascherati di «Chiave di accesso» appaiono come puntini minuti posati sulla linea di base (`...............`), molto più in basso rispetto al centro verticale dell'occhio a destra e difficili da distinguere a colpo d'occhio. All'opposto, l'icona occhio usa `s.icon` (`18 px` in Athena, `16 px` in Mono) dentro un pulsante da `24`/`22 px`, lasciando solo `3 px` di margine interno e risultando troppo pesante rispetto a `ⓘ` (`14 px`) e ai glifi del campo.
- **Correzione concreta**: Usare un carattere bullet centrato (`•` U+2022) con tracking leggermente più arioso per il testo mascherato e ridurre l'icona dentro `IconButton` compatti (`side <= 26 px`) a `s.icon_sm` (`14 px`), ottenendo `5 px` di aria interna su un pulsante da `24 px`.

### 11. Layout stretto a `760 px`: schermata bloccata sul dettaglio e bottone `< Elenco` disallineato
- **Gravità**: Media
- **Dove**: [12-moduli.png](docs/baseline/athena-scuro-760/12-moduli.png); [master_detail.rs](crates/kosmos/src/modules/master_detail.rs#L294-L300), [master_detail.rs](crates/kosmos/src/modules/master_detail.rs#L348-L363), [elenco_cartelle.rs](crates/kosmos/examples/vetrina/elenco_cartelle.rs#L32) (`MasterDetail ad albero`)
- **Problema osservato**: A `760 px` (contenitore < `compact_below` = `720 px`), poiché `MasterDetail::select` imposta `detail_open = true`, l'inizializzazione con `select("alfa")` nasconde completamente l'albero lasciando quasi vuota l'intera card da `380 px` con la sola scritta `Dettaglio di alfa`. Inoltre `< Elenco` (`Button::ghost`) mantiene il proprio padding orizzontale (`button_pad_x * control_h` = `19 px` a sinistra), risultando vistosamente rientrato rispetto a `Dettaglio di alfa` allineato a `16 px` (`sp.s4`).
- **Correzione concreta**: Non forzare `detail_open = true` nella selezione programmatica iniziale (`select`), aprendo il dettaglio in modalità compatta solo su `pick` interattivo (o tramite opzione esplicita); allineare `< Elenco` al margine sinistro del contenuto (compensando il padding del pulsante ghost o inserendo un'intestazione dedicata con titolo della voce e filetto separatore `s.hairline`).

### 12. Stato attivo e `disabled` mancanti sull'occhio di `Field::revealable`
- **Gravità**: Media
- **Dove**: [field.rs](crates/kosmos/src/components/field.rs#L187-L206), [icon_button.rs](crates/kosmos/src/components/icon_button.rs#L36) (`Field::revealable`)
- **Problema osservato**: Quando il testo è rivelato (`shown == true`), `Field` non imposta `.active(shown)` sull'`IconButton`: lo stato di attivazione resta `selected: false` per l'ispettore/screen reader e manca l'evidenziazione visiva `p.press` + `p.fg`. Inoltre né l'occhio (`revealable`) né la `×` (`clearable`) ricevono `.disabled(self.disabled)`: in un campo disabilitato l'occhio resta cliccabile e svela il segreto per un fotogramma prima che `window.defer` lo rimascheri.
- **Correzione concreta**: Passare `.active(shown).disabled(self.disabled)` all'`IconButton` di riga `205` e condizionare `clearable` a `!self.disabled`.

### 13. Ricerca nell'albero non svuotabile, testi non troncati e numeri non tabulari
- **Gravità**: Bassa
- **Dove**: [master_detail_list.rs](crates/kosmos/src/modules/master_detail_list.rs#L166-L182), [master_detail_list.rs](crates/kosmos/src/modules/master_detail_list.rs#L275) (`MasterDetail ad albero`)
- **Problema osservato**: Il campo di ricerca (`Cerca un host`) non attiva `.clearable(true)`; i titoli e i sottotitoli delle righe non hanno `.truncate()`, rischiando di andare a capo su etichette lunghe; i conteggi delle cartelle (`4`, `2`) e le `Pill` percentuali (`82%`, `12%`, `95%`) non usano cifre monospazio/tabulari.
- **Correzione concreta**: Aggiungere `.clearable(true)` sul `Field` di ricerca, `.truncate()` su titolo/sottotitolo delle righe, `.font_family(k.theme.fonts.mono)` sui conteggi e `.mono(true)` sulle `Pill` numeriche.

### 14. Wrapper flessibile interno di `Field` senza `.min_w_0()`
- **Gravità**: Bassa
- **Dove**: [field.rs](crates/kosmos/src/components/field.rs#L175) (`Field::revealable`)
- **Problema osservato**: `div().flex_1().child(Input::new(&self.state)...)` non imposta `.min_w_0()`, quindi una chiave molto lunga una volta mostrata in chiaro può comprimere o spingere fuori dal campo l'`IconButton` su colonne strette (`760 px`).
- **Correzione concreta**: Aggiungere `.min_w_0()` al `div().flex_1()` che racchiude `Input`.

---

## I 3 interventi che cambiano di più

1. **Rendere univoci drop e selezione in `MasterDetail ad albero`**: correggere `DropAt::After` sulle cartelle aperte (evitando che la linea tra cartella e primo figlio sposti invece sotto l'intero sottoalbero), aggiungere il bordo `p.accent` a `Into`, centrare `drop_line` nel gap con pallino terminale sinistro e dare alla riga selezionata in `mono` una barra laterale `p.accent` (`3 px`) + fondo `p.soft(p.accent)`.
2. **Sistemare focus, hit-target e privacy di `Field::revealable`**: portare l'`IconButton` almeno a `24 px` (`min_target`) con anello interno che non collida col bordo del campo `30 px` in `mono`, oscurare `Probe::text` quando il valore è mascherato, e mantenere acceso il focus visivo del campo (restituendo il focus all'input su clic da mouse sull'occhio).
3. **Unificare tastiera e accessibilità dell'albero**: convertire le righe di `MasterDetail` al `FocusGroup` con `.roving()` (un solo Tab stop, sincronia tra `sel`/`cursor` e focus reale), attivare il focus su `mouse_down`/`drag` per garantire `Esc`, e aprire la cartella destinataria quando `Alt+→` sposta una voce dentro una cartella chiusa.

---

## Ciò che funziona già e va preservato

- **Architettura della logica ad albero ([master_detail_tree.rs](crates/kosmos/src/modules/master_detail_tree.rs))**: la separazione pura di appiattimento, ricerca con conservazione degli antenati e guardie anti-ciclo (`on_dragged_branch`) è solida e ben testata.
- **Comportamenti curati nel drag & drop**: apertura ritardata delle cartelle chiuse dopo `motion.hover_open` (`700 ms`), `DragGhost` con conteggio `+N` per selezione multipla e gestione coerente dello stato `Tone::Unknown` (`—` in `fg3`).
- **Adattività via `container_query`**: il passaggio immediato da `Split` a colonna singola sotto `compact_below` (`720 px`) senza ritardo di fotogramma è già ben impostato.
- **Sicurezza e lessico di `Field::revealable`**: il ri-mascheramento automatico allo svuotamento e all'uscita del focus da campo+pulsante, i testi localizzati dinamici (`Mostra il testo` / `Nascondi il testo`) e l'allineamento di `Field` con `LabeledField` nei tre temi.
