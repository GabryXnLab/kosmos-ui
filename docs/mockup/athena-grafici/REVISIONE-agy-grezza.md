# Revisione grezza di Antigravity (gemini-3.8-flash-high, 2026-11-20)

## Tavola incorporato

# Revisione UI/UX: Componente `GraphView` Incorporato (`incorporato.html`)

**Progetto:** Athena Desktop (GPUI / Kosmos)  
**Tavola:** [`incorporato.html`](docs/mockup/athena-grafici/incorporato.html)  
**Riferimenti normativi:** [`BRIEF.md`](docs/mockup/athena-grafici/BRIEF.md), [`piano-agy.md` (§4.1)](docs/mockup/athena-grafici/piano-agy.md#L128-L177), [`REVISIONE.md`](docs/mockup/athena-v2/REVISIONE.md)  
**Catture analizzate:**
- [`incorporato-chat-scuro-1280.png`](docs/mockup/athena-grafici/catture/incorporato-chat-scuro-1280.png)
- [`incorporato-chat-chiaro-1280.png`](docs/mockup/athena-grafici/catture/incorporato-chat-chiaro-1280.png)
- [`incorporato-chat-hover-scuro-1280.png`](docs/mockup/athena-grafici/catture/incorporato-chat-hover-scuro-1280.png)
- [`incorporato-banco-scuro-1280.png`](docs/mockup/athena-grafici/catture/incorporato-banco-scuro-1280.png)
- [`incorporato-esito-chiaro-1280.png`](docs/mockup/athena-grafici/catture/incorporato-esito-chiaro-1280.png)
- [`incorporato-chat-scuro-760.png`](docs/mockup/athena-grafici/catture/incorporato-chat-scuro-760.png)

---

## Valutazione Generale

Il mockup per il componente unificato `GraphView` presenta un'impostazione grafica solida e coerente con il linguaggio visivo approvato in v2: le superfici a livelli, le curve tracciate con coordinate SVG matematicamente veritiere e la leggibilità generale del canvas cartesiano sono di ottimo livello.

Tuttavia, emergono alcune **criticità rilevanti di usabilità responsive (760 px)**, **interferenze tra controlli flottanti e andamento asintotico delle curve**, **incongruenze matematiche e didattiche tra domanda e grafico**, nonché **notazioni errate che confondono moltiplicazioni con separatori di layout**.

Di seguito l'elenco dei problemi riscontrati, ordinato per gravità e impatto sull'esperienza dello studente.

---

## Elenco dei Rilievi e Correzioni

### 1. Collasso e layout responsive gravemente compromessi a 760 px
* **Gravità:** ALTA  
* **Dove:** [`incorporato-chat-scuro-760.png`](docs/mockup/athena-grafici/catture/incorporato-chat-scuro-760.png) — [`incorporato.html#L334`](docs/mockup/athena-grafici/incorporato.html#L334)  
* **Problema osservato:**  
  1. A 760 px di larghezza, rimangono visibili contemporaneamente la rail a icone (56 px), il mini-dock laterale sinistro delle Fonti (40 px) e il mini-dock destro delle Uscite (40 px). Lo spazio orizzontale riservato alla chat e al grafico crolla a meno di 540 px netti, soffocando il contenuto.  
  2. La barra degli strumenti flottante `.gv-bar` non implementa l'overflow `⋯` tassativamente prescritto dal [`BRIEF.md` (L21-L22)](docs/mockup/athena-grafici/BRIEF.md#L21-L22): mantiene in fila tutti i 7 pulsanti affiancati (~215 px), coprendo oltre il 40% della larghezza del canvas e oscurando del tutto il quadrante superiore destro della funzione.  
  3. Il pulsante `+ Aggiungi al quaderno` nella testata della card viene soppresso bruscamente con `display: none` (`.fig-h .fadd{display:none}`), lasciando l'utente su schermi compatti privo dell'azione di salvataggio.  
  4. I chip della legenda vanno a capo in modo disordinato (3 chip sulla prima riga e 1 chip isolato sulla seconda riga), raddoppiando l'altezza della legenda a ~68 px e spingendo fuori vista i messaggi successivi.
* **Correzione concreta:**  
  - In `@media (max-width: 900px)`:
    - Nascondere completamente entrambi i mini-dock laterali: `.pane.p-src, .pane.p-tools, .mini { display: none !important; }`, assegnando il 100% della larghezza della finestra alla colonna conversazione.  
    - Nella `.gv-bar` a 760 px, esporre solo i 3 pulsanti prioritari (`Adatta vista`, `Zoom +`, `Apri tutto schermo`) e raggruppare i restanti 4 (`Zoom −`, `Legenda`, `Stacca`, `Esporta`) dentro un menu a comparsa azionato da un pulsante overflow `⋯` (`IconButton` da 28×28 px, icona `more-horizontal`), riducendo l'ingombro della barra da 215 px a 116 px.  
    - Nella testata `.fig-h`, non eliminare il pulsante con `display: none`: trasformarlo in un `IconButton` quadrato compatto da 28×28 px contenente solo l'icona `book-plus` (`width: 15px; height: 15px`) con `aria-label="Aggiungi al quaderno"`.  
    - Per i chip della legenda: ridurre il padding a `0 8px 0 6px`, `gap: 4px` e font a `12px/16px`, disponendoli ordinatamente su due righe bilanciate 2+2 oppure su un'unica riga a scorrimento orizzontale discreto.

---

### 2. Collisione visiva tra la barra flottante semitrasparente e le curve del grafico
* **Gravità:** ALTA  
* **Dove:** [`incorporato-chat-scuro-1280.png`](docs/mockup/athena-grafici/catture/incorporato-chat-scuro-1280.png), [`incorporato-banco-scuro-1280.png`](docs/mockup/athena-grafici/catture/incorporato-banco-scuro-1280.png) — `.gv-bar` in [`incorporato.html#L282-L284`](docs/mockup/athena-grafici/incorporato.html#L282-L284)  
* **Problema osservato:**  
  La barra `.gv-bar` è posizionata a `top: 10px; right: 10px;` con `opacity: 0.86; background: var(--float)`. Nelle funzioni cartesiane cubiche e quadratiche (come $f(x) = x^3 - 3x$ e $f'(x) = 3x^2 - 3$), il ramo destro sale rapidamente nel primo quadrante ($y > 2$ per $x > 1.732$) ed entra in collisione geometrica diretta con l'area occupata dalla toolbar. A causa della semitrasparenza a `0.86`, la curva blu e la parabola tratteggiata arancione (nel Banco anche la retta $y = a = 2$) tagliano trasversalmente i pulsanti, creando "scarabocchi" visivi dietro le icone che ostacolano sia l'interazione sia la lettura dei valori estremi della funzione.
* **Correzione concreta:**  
  - Rendere lo sfondo della barra `.gv-bar` completamente opaco: `background: var(--float); opacity: 1;`. Il peso visivo ridotto a riposo va demandato alle sole icone (`color: var(--fg3)`, che passano a `--fg` in hover), mantenendo il guscio della pillola sempre opaco con `box-shadow: var(--sh-card), 0 2px 8px rgba(0,0,0,0.4)` e bordo `1px solid var(--line2)`.  
  - Aggiungere al canvas cartesiano un respiro superiore nel sistema di coordinate: abbassare la linea dell'asse X da $Y = 138$ a $Y = 152$ (con passo verticale $\Delta Y = 26$ px invece di $28.6$ px), in modo che il ramo della funzione per $x \le 2.1$ non interferisca con l'altezza di 32 px della toolbar prima di uscire dal bordo superiore del canvas.

---

### 3. Risposta didattica e matematica incompleta nella Chat dello Studio
* **Gravità:** ALTA  
* **Dove:** [`incorporato-chat-scuro-1280.png`](docs/mockup/athena-grafici/catture/incorporato-chat-scuro-1280.png), [`incorporato-chat-chiaro-1280.png`](docs/mockup/athena-grafici/catture/incorporato-chat-chiaro-1280.png) — testo tutor e SVG canvas  
* **Problema osservato:**  
  1. Lo studente chiede esplicitamente: *"Mi fai vedere dove la funzione f(x) = x³ − 3x ha la tangente orizzontale?"*. Il tutor risponde *"La tangente è orizzontale dove la derivata si annulla... dà x = ±1: i due estremi locali"*. Tuttavia, sul grafico viene disegnata **una sola retta tangente orizzontale** ($t: y = -2$ in $x = 1$, corrispondente al minimo locale), omettendo del tutto la seconda tangente orizzontale $t_2: y = 2$ in $x = -1$ (massimo locale). Lo studente riceve quindi un riscontro visivo a metà rispetto al testo del tutor.  
  2. Sul grafico della Chat sono visibili i due pallini azzurri degli zeri della funzione a $x = -\sqrt{3}$ e $x = \sqrt{3}$, ma **sono privi di qualsiasi etichetta di testo sull'asse X**, comparendo come punti isolati senza nome né valore. Nella vista Banco ([`incorporato-banco-scuro-1280.png`](docs/mockup/athena-grafici/catture/incorporato-banco-scuro-1280.png)) le etichette $-\sqrt{3}$ e $\sqrt{3}$ sono invece correttamente presenti.  
  3. All'origine $(0,0)$ è presente un pallino oro (che rappresenta sia il flesso sia uno zero), ma nella Chat è marcato solo dal valore numerico dell'asse `0` senza l'indicazione `Flesso` presente nel Banco.
* **Correzione concreta:**  
  - Disegnare entrambe le tangenti orizzontali nel grafico della Chat: mantenere $t_1: y = -2$ e aggiungere la linea orizzontale $t_2: y = 2$ a tratto verde tenue o tratteggiato (`--s2`), aggiornando la legenda in `t: y = ±2 (tangenti)`.  
  - Inserire le etichette degli zeri sull'asse X della Chat in coincidenza dei cerchietti azzurri: `<text x="200.9" y="162" text-anchor="middle" font-size="11" font-family="var(--mono)" fill="var(--fg2)">−√3</text>` e `<text x="539.1" y="162" text-anchor="middle" font-size="11" font-family="var(--mono)" fill="var(--fg2)">√3</text>`, con `paint-order: stroke; stroke: var(--bg); stroke-width: 3.5px;`.  
  - Aggiungere l'etichetta `Flesso (0,0)` all'origine anche nella Chat per garantire uniformità tra le due viste dello stesso componente.

---

### 4. Notazione matematica ambigua ed errata nelle card di Esito
* **Gravità:** ALTA  
* **Dove:** [`incorporato-esito-chiaro-1280.png`](docs/mockup/athena-grafici/catture/incorporato-esito-chiaro-1280.png) — card dei punti $P_1$ e $P_2$, [`incorporato.html#L330`](docs/mockup/athena-grafici/incorporato.html#L330)  
* **Problema osservato:**  
  Nelle card di risultato a sinistra viene riportato il dettaglio:  
  `x = −1 · f(−1) = 1` e `x = 2 · f(2) = 4`.  
  In un contesto matematico universitario, il punto mediano `·` è il simbolo universale di moltiplicazione scalare. La formula viene percepita come $x = (-1) \cdot f(-1) = 1$, il che genera un'assurdità di calcolo ($(-1) \cdot 1 = -1 \neq 1$). L'impiego del middot come separatore di testo all'interno di un'espressione algebrica è un errore concettuale inaccettabile per Athena.
* **Correzione concreta:**  
  - Sostituire la notazione con una forma algebrica rigorosa e leggibile:  
    `x = −1 → y = f(−1) = 1` (con freccia destra `→` U+2192) oppure separare le due equazioni con punto e virgola: `x = −1;  f(−1) = 1`.

---

### 5. Disallineamento tra i Parametri di input e il tracciato del Grafico nel Banco
* **Gravità:** MEDIA  
* **Dove:** [`incorporato-banco-scuro-1280.png`](docs/mockup/athena-grafici/catture/incorporato-banco-scuro-1280.png) — pannello `Parametri` e card `Grafico`  
* **Problema osservato:**  
  Nel form dei Parametri a sinistra è presente il campo esplicito `Punto della tangente x₀: 1`. Tuttavia, nel grafico adiacente **la retta tangente in $x_0 = 1$ non è disegnata** né compare come voce nella legenda (che include unicamente $f(x)$, $f'(x)$, $y = a = 2$ e i punti notevoli). L'utente vede un campo numerico interattivo a sinistra che non produce alcun riscontro visivo a destra, inducendo il dubbio che il software non risponda o sia difettoso.
* **Correzione concreta:**  
  - Se il Banco in questa sessione si concentra sull'intersezione con la retta parametrica $y = a$, rimuovere il campo orfano `Punto della tangente x₀` dal pannello Parametri;  
  - Qualora invece si desideri mantenere l'analisi della tangente, tracciare nel canvas la retta tangente corrispondente ($y = -2$) e inserire nella legenda il chip interattivo dedicato `t: y = −2`, sincronizzato con il valore di $x_0$.

---

### 6. Conflitto cromatico nella toolbar e ridondanza di comandi
* **Gravità:** MEDIA  
* **Dove:** [`incorporato-chat-scuro-1280.png`](docs/mockup/athena-grafici/catture/incorporato-chat-scuro-1280.png), [`incorporato-chat-hover-scuro-1280.png`](docs/mockup/athena-grafici/catture/incorporato-chat-hover-scuro-1280.png) — `.gv-bar`, `.gv-menu`  
* **Problema osservato:**  
  1. Nella toolbar `.gv-bar`, il pulsante `Legenda` (`.gvb.on`) e il pulsante `Apri nell'area di lavoro` (`.gvb.acc`) utilizzano entrambi lo stesso riempimento d'accento: `color: var(--accent); background: var(--accent-soft)`. Questa duplicazione cromatica indebolisce la gerarchia: un banale toggle visivo della legenda compete visivamente con la CTA primaria di espansione a tutto schermo (`[⤢]`).  
  2. L'azione `Aggiungi al quaderno` è duplicata a distanza di pochi pixel: compare sia come bottone primario nella testata della card (`.fig-h .fadd`), sia come ultima voce del menu a tendina `Esporta` ([`incorporato.html#L292`](docs/mockup/athena-grafici/incorporato.html#L292)).  
  3. Nel menu `.gv-menu`, le opzioni `Esporta come SVG` ed `Esporta come PNG` impiegano la medesima icona generica `#i-image`.  
  4. Quando il menu a tendina è aperto ([`incorporato-chat-hover-scuro-1280.png`](docs/mockup/athena-grafici/catture/incorporato-chat-hover-scuro-1280.png)), il pulsante `Esporta` nella barra non evidenzia lo stato attivo (`aria-expanded="true"`), apparendo scollato dal menu a comparsa sottostante.
* **Correzione concreta:**  
  - Modificare lo stile attivo del pulsante `Legenda`: non usare `--accent-soft`, bensì un tono neutro elevato `background: var(--hover); color: var(--fg);` con un piccolo indicatore a dot o box-shadow sottile, lasciando l'accento blu (`--accent` su `--accent-soft`) riservato in via esclusiva alla CTA `[⤢]`.  
  - Rimuovere la voce ridondante `Aggiungi al quaderno` dal menu di esportazione della barra (mantenendo solo le opzioni di esportazione del grafico: SVG, PNG, Copia scena).  
  - Differenziare le icone: utilizzare un'icona vettoriale (`#i-pen-tool` o `#i-code-xml`) per SVG e l'icona raster (`#i-image`) per PNG.  
  - A menu aperto, assegnare al pulsante `Esporta` della barra la classe `.on` (`background: var(--hover); color: var(--fg)`).

---

### 7. Contrasto insufficiente dei chip legenda disattivati in tema chiaro
* **Gravità:** MEDIA  
* **Dove:** [`incorporato-chat-chiaro-1280.png`](docs/mockup/athena-grafici/catture/incorporato-chat-chiaro-1280.png) — `.gv-chip.off` in [`incorporato.html#L302-L303`](docs/mockup/athena-grafici/incorporato.html#L302-L303)  
* **Problema osservato:**  
  La classe `.gv-chip.off` applica `opacity: .42; background: transparent; border-style: dashed`. Sul tema chiaro, l'opacità applicata all'intero elemento porta il testo della formula disattivata `f'(x) = 3x² − 3` a un contrasto di circa **2.7:1** rispetto allo sfondo bianco/superficie, violando la soglia WCAG AA (minimo 4.5:1 per testi a 13 px). La voce sembra disabilitata o sbiadita per errore anziché un controllo interattivo riattivabile al clic.
* **Correzione concreta:**  
  - Non attenuare l'opacità dell'intero chip. Mantenere l'opacità del testo al 100% con colore `--fg2` (`#4B5465`, che garantisce un contrasto di 5.2:1 su fondo chiaro).  
  - Stilizzare lo stato `.off` svuotando unicamente la barretta del colore e impostando il bordo tratteggiato:  
    `.gv-chip.off { opacity: 1; background: transparent; border: 1px dashed var(--line2); color: var(--fg2); }`  
    `.gv-chip.off .sw1, .gv-chip.off .sw2 b { background: transparent !important; box-shadow: inset 0 0 0 1.5px var(--c); }`.

---

### 8. Discrepanze tipografiche nei segni meno e nella tabella dei Punti Notevoli
* **Gravità:** MEDIA  
* **Dove:** Canvas SVG di Chat, tabella `Punti notevoli` in [`incorporato-banco-scuro-1280.png`](docs/mockup/athena-grafici/catture/incorporato-banco-scuro-1280.png)  
* **Problema osservato:**  
  1. Nel grafico della Chat, l'etichetta del massimo relativo riporta il trattino ASCII `Max (-1, 2)`, mentre il minimo relativo usa il segno meno matematico Unicode corretto `Min (1, −2)`.  
  2. Nel tooltip di hover (`chat-hover`) e nelle card di Esito è presente uno spazio spurio prima della virgola: `(1 , −2)`, `(−1 , 1)`, `(2 , 4)`.  
  3. Nella tabella Punti Notevoli del Banco, la riga relativa a $Z_2$ ha la colonna `PERCHÉ` completamente vuota, mentre per $Z_1$ è riportato `f(x) = 0`.  
  4. Per i punti a coordinate intere (Flesso, Massimo, Minimo), la colonna `APPROSSIMATO` ripete inutilmente lo stesso valore `(−1 ; 2)` e `(1 ; −2)` senza che vi sia alcuna approssimazione decimale in atto.
* **Correzione concreta:**  
  - Uniformare tutte le occorrenze sul segno meno tipografico `−` (`\u2212`): `Max (−1, 2)`.  
  - Eliminare gli spazi prima della virgola o del punto e virgola: scrivere `(−1, 2)` o `(1; −2)` (convenzione italiana per separare coordinate con decimali).  
  - Riempire la cella di $Z_2$ con `f(x) = 0` nella colonna `PERCHÉ`.  
  - Rinominare la colonna in `VALORE DECIMALE`, oppure inserire `—` per le coordinate intere che non richiedono approssimazione.

---

### 9. Collisione tra etichetta del punto ed elemento grafico continuo in Esito
* **Gravità:** BASSA  
* **Dove:** [`incorporato-esito-chiaro-1280.png`](docs/mockup/athena-grafici/catture/incorporato-esito-chiaro-1280.png) — punto $P_1$  
* **Problema osservato:**  
  L'etichetta `P₁ (−1, 1)` è collocata in basso a sinistra rispetto al nodo di intersezione. Il tracciato della retta arancione $g(x) = x + 2$ attraversa direttamente il testo; la proprietà `paint-order: stroke; stroke: var(--bg); stroke-width: 3.5px;` genera un alone bianco che cancella un tratto di circa 35 px della retta, facendola apparire spezzata e discontinua.
* **Correzione concreta:**  
  - Spostare l'etichetta $P_1$ nel quadrante superiore libero: ancorare il testo a $X = 165, Y = 210$ (`text-anchor="end"`), lasciando il tracciato della retta arancione integro e continuo sotto il punto.

---

### 10. Tooltip di hover disegnato come SVG statico invece di overlay HTML
* **Gravità:** BASSA  
* **Dove:** [`incorporato-chat-hover-scuro-1280.png`](docs/mockup/athena-grafici/catture/incorporato-chat-hover-scuro-1280.png) — [`incorporato.html#L408`](docs/mockup/athena-grafici/incorporato.html#L408)  
* **Problema osservato:**  
  Nella tavola di hover, il tooltip `Minimo locale · (1 , −2)` è renderizzato direttamente dentro l'SVG mediante elementi `<rect>` e `<text>` rigidi. Questo impedisce di applicare l'elevazione standard (`box-shadow: var(--sh-card)` o `--sh-float`), lasciando il tooltip piatto e privo di separazione con il piano della griglia. Inoltre, il tooltip duplica l'informazione già presente nell'etichetta permanente `Min (1, −2)` situata a soli 25 px di distanza.
* **Correzione concreta:**  
  - Strutturare il tooltip come elemento HTML flottante sovrapposto (`div.gv-tip` con `position: absolute; border-radius: var(--r-xs); background: var(--float); border: 1px solid var(--line2); box-shadow: var(--sh-card); font: 500 12px/1.3 var(--mono)`), come previsto dalle specifiche di [`piano-agy.md` (§4.1)](docs/mockup/athena-grafici/piano-agy.md#L174-L177).  
  - In stato di hover su un punto già etichettato, il mirino deve concentrarsi sul dato aggiuntivo (es. valore della derivata prima $f'(1) = 0$ o tipo di punto), evitando la sterile duplicazione delle coordinate.

---

## I 3 Interventi che Cambiano di Più

1. **Ristrutturazione completa del layout a 760 px:**  
   Occultamento dei due mini-dock laterali (Fonti e Strumenti) per restituire respiro alla chat, adozione del menu di overflow `⋯` nella toolbar per evitare la copertura del grafico, e conversione del pulsante di aggiunta al quaderno in icona quadrata compatta.
2. **Sfondo opaco e ricalibrazione verticale della toolbar flottante (`.gv-bar`):**  
   Eliminazione della semitrasparenza su sfondi complessi con curve ascendenti e abbassamento proporzionale dell'asse X nel canvas, separando nettamente i controlli di manipolazione della vista dalle curve cartesiane.
3. **Rigore matematico e completezza didattica nelle spiegazioni:**  
   Tracciamento di entrambe le tangenti orizzontali richieste dallo studente nella Chat ($y = \pm 2$), inserimento delle etichette degli zeri sull'asse X ($-\sqrt{3}, \sqrt{3}$) e sostituzione del punto mediano moltiplicativo con freccia o punto e virgola nelle formule di Esito (`x = −1 → y = 1`).

---

## Ciò che Funziona Già e va Preservato

* **Coerenza stilistica e superfici del design system v2:**  
  La palette dei token (`--bg`, `--surface`, `--raised`, `--float`), i bordi discreti `--line` / `--line2` e i raggi di curvatura concentrici rispettano impeccabilmente i vincoli di Athena e GPUI (zero sfocature, zero gradienti radiali).
* **Accuratezza geometrica dei tracciati vettoriali SVG:**  
  I grafici non sono illustrazioni arbitrarie ma rappresentazioni matematiche calcolate punto per punto con coordinate realistiche, griglie proporzionate e tacche allineate con `paint-order: stroke`.
* **Legenda interattiva con chip a pillola (`.gv-chip`):**  
  La distinzione visiva tra tratti continui, tratti a segmenti per le derivate e indicatori puntiformi d'oro per i punti notevoli è intuitiva, pulita e perfetta per l'interazione touch e desktop.
* **Integrazione contestuale del `GraphView` nei 3 scenari:**  
  Il componente mantiene una silhouette uniforme e riconoscibile passando con naturalezza dal messaggio conversazionale della Chat, alla scheda di calcolo parametrico del Banco, fino alla vista sintetica di Esito.

## Tavola area

# Revisione UI/UX: Area di Lavoro Grafica 2D (`area.html`)

**Destinatario:** Claude (Agente di Sviluppo Athena / Kosmos)  
**Oggetto:** Valutazione estetica, usabilità e fedeltà della tavola `area.html` (G-01) per l'Area di lavoro a tutto schermo 2D in GPUI.  
**Materiale esaminato:** `area.html`, catture ufficiali nei due temi a 1280 px e 760 px (`area-area-scuro-1280.png`, `area-area-chiaro-1280.png`, `area-tastiera-scuro-1280.png`, `area-uscita-scuro-1280.png`, `area-salva-chiaro-1280.png`, `area-strumenti-scuro-1280.png`, `area-area-scuro-760.png`), piano estetico `piano-agy.md` e brief `BRIEF.md`.

---

## Valutazione Generale

Il mockup rappresenta un'evoluzione di altissimo profilo: traduce l'idea del **«Laboratorio Cartesiano Tattile»** in una struttura rigorosa e moderna. La resa delle curve (matematicamente corretta per $f(x) = x^3 - 3x$, $g(x) = \frac{3}{x^2+1}$ e la tangente $t: y = 9x - 16$), il contrasto cromatico delle serie (`--s0`, `--s1`, `--s2`) e la modellazione degli stati della Vista Algebra (in particolare errore di sintassi e oggetto non definito con il motivo geometrico esplicito) sono eccellenti.

Tuttavia, emergono alcune criticità strutturali nell'ergonomia della barra superiore, nella gestione dei crolli di spazio quando si apre la tastiera matematica a schermo, nella chiusura del cassetto a 760 px e in puntuali collisioni cartografiche sul piano cartesiano attorno all'origine.

---

## Elenco dei Rilievi (Ordinati per Impatto sull'Utente)

---

### 1. Riorganizzazione ergonomica della barra superiore (.top): separazione fra navigazione e strumenti
* **Gravità:** **ALTA**
* **Dove:** [area.html#L58-L74](docs/mockup/athena-grafici/area.html#L58-L74), [area.html#L310-L351](docs/mockup/athena-grafici/area.html#L310-L351) (`.top`, `.row1`, `.row2`), visibile in tutte le catture a 1280 px.
* **Problema osservato:**  
  1. L'ingombro verticale totale della testata è di **96 px** (due fasce da 48 px dentro un'unica card `.top`), rubando aria al canvas su altezze desktop standard (768–900 px).
  2. Nella seconda riga (`.row2`), il pulsante icona `[◧]` (toggle del pannello Algebra) è collocato a sinistra degli strumenti di disegno geometrico, prima di *Annulla* e *Ripeti*. Questo crea confusione concettuale: un comando di layout globale della finestra è mescolato con la cronologia e con gli strumenti di editing geometrico.
  3. Nella prima riga (`.row1`), il chip centrale `Dal messaggio del tutor · Analisi 1 › Studio` occupa oltre 280 px con un aspetto grigio identico a un filtro statico; non ha una chiara affordance di link e compete visivamente con la formula nel titolo.
* **Correzione concreta:**
  - Ridurre l'altezza delle due righe: `.row1` a `40px` (barra di contesto e salvataggio) e `.row2` a `42px` (barra operativa degli strumenti), scendendo da 96 px a **82 px totali**.
  - Riorganizzare `.row1` con un vero breadcrumb navigabile conforme al linguaggio Athena v2:  
    `← Studio › Analisi 1 › Area grafica · f(x) = x³ − 3x`  
    Il tasto `← Studio` funge da ritorno diretto (attivando il dialog di uscita se `dirty == true`), eliminando la ridondanza tra il chip centrale e la `✕` a destra.
  - Spostare il toggle `[◧]` della Vista Algebra all'estrema sinistra della testata o della barra strumenti, separato da un divisore verticale nitido (`1px × 20px`, `background: var(--line2)`) prima del gruppo *Annulla / Ripeti*.

---

### 2. Gestione del cassetto Algebra e collisione nella barra di stato a 760 px
* **Gravità:** **ALTA**
* **Dove:** [area.html#L246-L260](docs/mockup/athena-grafici/area.html#L246-L260), [area.html#L356-L360](docs/mockup/athena-grafici/area.html#L356-L360), [area.html#L468-L476](docs/mockup/athena-grafici/area.html#L468-L476); cattura `area-area-scuro-760.png`.
* **Problema osservato:**  
  1. A 760 px, aprendo l'Algebra tramite la pillola flottante `.alg-pill`, il cassetto `.alg` compare sopra il canvas (`position: absolute; left: 0; width: 300px; z-index: 30`). Tuttavia, dentro la testata del cassetto (`.alg-h`) non è presente alcun pulsante di chiusura esplicito `[✕]` o `[←]`; l'utente touch o mouse è costretto a cercare il piccolo toggle `[◧]` nella barra superiore. Manca inoltre uno scrim semitrasparente cliccabile per chiudere il cassetto toccando il canvas retrostante.
  2. Nella barra di stato inferiore (`.stb`), a 760 px il suggerimento operativo dello strumento (`Sposta: t selezionata · trascina A per spostare la tangente...`) viene brutalmente troncato dopo circa 26 caratteri perché a destra convivono il badge d'aggancio dorato, le coordinate numeriche e il toggle tema. L'utente perde il testo essenziale di guida (`Canc per eliminare · Esc per uscire`).
* **Correzione concreta:**
  - Nel cassetto mobile a `width: 300px`: aggiungere nell'header `.alg-h` un pulsante `.ibtn.s28` con icona `chevron-left` o `x` posizionato all'estrema sinistra del titolo «Algebra». Inserire uno strato `.alg-scrim` (`background: #0000004D`) a tutto schermo per consentire la chiusura con tocco all'esterno.
  - Nella media query `@media (max-width: 900px)` per `.stb`: nascondere il testo esteso del badge `Aggancio: Zero (−√3 , 0)` riducendolo a una sola icona `target` con pallino dorato (`width: 22px; height: 22px; padding: 0; border-radius: 50%`), liberando almeno **140 px** di spazio per la guida testuale centrale.

---

### 3. Tastiera Matematica a Schermo: soffocamento della Vista Algebra e densità dei tasti
* **Gravità:** **ALTA**
* **Dove:** [area.html#L210-L230](docs/mockup/athena-grafici/area.html#L210-L230), [area.html#L479-L500](docs/mockup/athena-grafici/area.html#L479-L500) (`.mkb`, `.keys`, `.mk-g`); cattura `area-tastiera-scuro-1280.png`.
* **Problema osservato:**  
  1. Quando la tastiera a schermo è aperta (`.s-tastiera`), il blocco `.mkb` si inserisce staticamente sotto la barra di stato, occupando **215 px** in altezza. Questo comprime verticalmente l'intera Vista Algebra a sinistra: 4 delle 7 righe finiscono in overflow verso l'alto senza alcun gradiente di sfumatura indicatore di scroll.
  2. Nei tasti dei comandi DSL (`punto_su`, `interseca`, `tangente`, `distanza`), il nome del comando (13 px) e i parametri suggeriti (`<small>` 10.5 px) sono pigiati dentro un'altezza fissa di soli **44 px** (`grid-auto-rows: 44px; gap: 6px`). Nei termini più lunghi i margini interni scendono sotto i 2 px, conferendo un aspetto compresso e poco arioso.
* **Correzione concreta:**
  - Trasformare la tastiera a schermo in un pannello flottante dockato (`position: absolute; bottom: 42px; left: calc(320px + 10px); right: 10px; max-width: 880px; z-index: 40; border-radius: var(--r-xl); box-shadow: var(--sh-float)`). In questo modo la colonna Algebra a sinistra mantiene la sua altezza piena al 100%, e la tastiera copre solo la fascia inferiore del canvas cartesiano (che può traslare automaticamente verso l'alto per mantenere visibile l'area di interesse).
  - Aumentare l'altezza delle righe tasti a `grid-auto-rows: 46px` con `padding: 4px 6px`. Per i tasti comando: impostare il titolo del comando a `font: 500 12px/1.2 var(--mono)` e i parametri a `font: 400 10px/1.1 var(--font)`, garantendo almeno 4 px di padding verticale.

---

### 4. Collisioni grafiche e rumore ottico sul canvas SVG attorno all'origine (0, 0)
* **Gravità:** **MEDIA**
* **Dove:** [area.html#L423-L463](docs/mockup/athena-grafici/area.html#L423-L463) (`svg.plot`), coordinate cartesiane in SVG; catture `area-area-scuro-1280.png` e `area-area-chiaro-1280.png`.
* **Problema osservato:**  
  1. All'incrocio degli assi nell'origine $(0, 0)$: convergono contemporaneamente l'asse X, l'asse Y, la tacca numerica `0` (`x=442, y=429`), il marcatore blu del punto notevole $Z_2$ (`x=450, y=410`), l'etichetta testuale `Z₂` (`x=438, y=398`), il passaggio della curva $f(x)$ e la discesa della campana $g(x)$. La tacca numerica dello zero dell'asse cartesiano si sovrappone otticamente al marcatore e genera confusione.
  2. In prossimità del massimo relativo $Max(-1, 2)$ (`x=354, y=218`), la curva arancione $g(x)$ passa a quota $y = 1.5$ (`y=266` in SVG), transitando a meno di 10 px dall'etichetta `Max (−1 , 2)` posizionata a `y=206`. Nel tema chiaro, dove i tratti scuri hanno maggior peso ottico, l'etichetta sembra quasi toccare la curva sottostante.
* **Correzione concreta:**
  - Rimuovere la tacca numerica standard `<text>0</text>` dell'asse Y quando l'origine è occupata da un punto notevole ($Z_2$): la presenza del cerchietto e dell'etichetta $Z_2(0, 0)$ rende la cifra `0` superflua.
  - Spostare l'etichetta di $Max(-1, 2)$ verso l'alto di 12 px (da `y=206` a `y=194`), lasciando uno spazio vuoto di sicurezza di almeno 20 px rispetto alla traiettoria di $g(x)$.
  - Assicurarsi che la classe `.lbm` su tutte le etichette del canvas applichi sempre `paint-order: stroke fill; stroke: var(--bg); stroke-width: 4px; stroke-linejoin: round;` per proteggere il testo da qualsiasi interferenza con la griglia o con le curve.

---

### 5. Dialog di Uscita: chiarezza dell'azione primaria e coerenza del riepilogo
* **Gravità:** **MEDIA**
* **Dove:** [area.html#L504-L512](docs/mockup/athena-grafici/area.html#L504-L512) (`.dlg`, `.dlg ul`, `.dlg .act`); cattura `area-uscita-scuro-1280.png`.
* **Problema osservato:**  
  1. Il bottone primario in basso a destra si intitola semplicemente `[Salva]`. All'interno di un alert modale aperto cliccando «Chiudi» o premendo `Esc`, la label secca `Salva` lascia il dubbio se l'azione comporti solo il salvataggio restando nell'area o se comporti anche l'uscita immediata.
  2. L'elenco puntato `<ul>` mescola due concetti semanticamente diversi: i primi due punti sono modifiche applicate alla scena geometrica (`Aggiunta tangente...`, `Aggiunto parametro a=3...`), mentre il terzo è una nota sull'effetto collaterale nel documento padre (`Con «Salva» il grafico nel messaggio... viene sostituito`).
* **Correzione concreta:**
  - Rinominare il bottone primario in **`[Salva e esci]`** (oppure `[Salva e chiudi]`), eliminando ogni ambiguità d'intento.
  - Estrarre il terzo punto dall'elenco puntato e trasformarlo in un footer informativo dedicato sotto la lista:  
    `<div class="dlg-note"><svg class="i xs"><use href="#i-message-square"/></svg><span>Aggiornerà il grafico nel messaggio di <b>Analisi 1 › Studio</b></span></div>`  
    con stile `display: flex; align-items: center; gap: 8px; font: var(--small); color: var(--fg3); padding-top: 6px; border-top: 1px solid var(--line);`.

---

### 6. Sovraccarico visivo nella Vista Algebra: ripetitività dei comandi [⋯]
* **Gravità:** **MEDIA**
* **Dove:** [area.html#L116-L127](docs/mockup/athena-grafici/area.html#L116-L127) (`.ar`, `.aa`, `.ar .ibtn`), righe della lista Algebra; catture a 1280 px.
* **Problema osservato:**  
  Su ogni singola riga (libera, dipendente o con parametro) compare all'estrema destra un'icona `⋯` (`.ibtn.s26`) sempre visibile. In una lista con 7-10 elementi, una colonna ininterrotta di bottoni grigi appesantisce visivamente la card e ruba circa 32 px di larghezza utile alla formula matematica, forzando le frazioni e gli esponenti a stringersi.
* **Correzione concreta:**
  - Impostare a riposo i bottoni azione su `.ar .aa`: `opacity: 0; pointer-events: none; transition: opacity var(--d-fast)`.
  - Farli comparire a piena opacità (`opacity: 1; pointer-events: auto`) esclusivamente al passaggio del mouse sulla riga (`.ar:hover .aa`), con focus da tastiera (`.ar:focus-within .aa`), o quando la riga è esplicitamente selezionata (`.ar.sel .aa`).
  - Questo intervento ripulisce visivamente l'intera colonna sinistra, restituendo la sensazione di un foglio matematico pulito e non di una griglia di controlli ripetitivi.

---

### 7. Spaziatura micro-tipografica nelle radici quadrate e glifo derivata
* **Gravità:** **BASSA**
* **Dove:** [area.html#L179-L182](docs/mockup/athena-grafici/area.html#L179-L182) (`.msq`), [area.html#L370](docs/mockup/athena-grafici/area.html#L370) (`f′(2) = 9`), [area.html#L378](docs/mockup/athena-grafici/area.html#L378) ($Z_1$).
* **Problema osservato:**  
  1. Nella riga del punto notevole $Z_1 = (-\sqrt{3}, 0)$, il segno meno davanti al radicale è attaccato al tratto verticale sinistro del disegno SVG della radice (distanza reale inferiore a 1 px).
  2. Nella riga della tangente (riga 5), la nota sul valore della derivata riporta `f'(2) = 9` con l'apostrofo tipografico ASCII `'`, mentre nel menu della famiglia Analisi viene usato il glifo matematico primo corretto `f′(x)` (`U+2032`).
* **Correzione concreta:**
  - Aggiungere una spaziatura esplicita dopo il segno meno prima del blocco `.msq`: `margin-right: 2px`.
  - Sostituire sistematicamente l'apostrofo ASCII `'` con il carattere unicode corretto `′` (`&prime;` / `U+2032`) in tutte le diciture delle derivate prime.

---

### 8. Allineamento ottico del badge [1:1] e collocazione del toggle tema
* **Gravità:** **BASSA**
* **Dove:** [area.html#L348](docs/mockup/athena-grafici/area.html#L348) (`.vw button`), [area.html#L475](docs/mockup/athena-grafici/area.html#L475) (`#theme`).
* **Problema osservato:**  
  1. Il pulsante `[1:1]` della vista cartesiana contiene testo tipografico (`Geist Mono 600 11px`) affiancato a tre pulsanti icona vettoriali (`grid-3x3`, `move`, `maximize-2`). A causa della linea di base del font monospace, il testo risulta visivamente disallineato verso l'alto di circa 1.5 px rispetto al centro ottico delle icone vicine.
  2. Il pulsante per alternare il tema chiaro/scuro (`#theme`) è collocato nell'angolo in basso a destra della barra di stato. In Athena v2 il cambio tema risiede sempre nella titlebar in alto a destra, prima dell'avatar dell'utente.
* **Correzione concreta:**
  - Sul pulsante `[1:1]`: applicare `display: flex; align-items: center; justify-content: center; padding-top: 1px; line-height: 1;`.
  - Spostare il toggle tema nella riga superiore `.row1` accanto al pulsante di chiusura `✕`, oppure aggiungere un commento visibile che ne chiarisca la natura di controllo temporaneo riservato al collaudo del mockup.

---

## I 3 Interventi che Cambiano di Più l'Esperienza

1. **Riconfigurazione della barra superiore da 96 px a 82 px con netta separazione fra contesto e strumenti:** alleggerisce la finestra, colloca il comando del pannello Algebra nella sua corretta sede gerarchica e rende la navigazione verso lo Studio immediata e sicura.
2. **Tastiera Matematica come dock flottante:** evita di schiacciare a metà la Vista Algebra, impedendo l'occultamento delle definizioni matematiche primarie ($f(x)$, slider $a$, $g(x)$) mentre si inserisce una nuova equazione.
3. **Pulsante di chiusura esplicito e protezione dei suggerimenti a 760 px:** rende l'Area di lavoro perfettamente fruibile anche su schermi compatti o dispositivi touch, senza intrappolare l'utente nel cassetto aperto e senza troncare le istruzioni operative nella barra di stato.

---

## Ciò che Funziona Già e va Assolutamente Preservato

* **La tassonomia visiva a 5 stati nella Vista Algebra:** la differenziazione fra righe libere, righe dipendenti con filetto colorato continuo, righe di punti notevoli protetti da lucchetto, banner di errore con pulsante di auto-correzione rapida (`[✨ Correggi in sin(x²)]`) e righe non definite con il motivo analitico esplicito (`a = 3 < 4,2`) è una soluzione di riferimento per chiarezza e rigore scientifico.
* **Il contrasto cromatico e la precisione del canvas:** le curve vettoriali reali calcolate con continuità, la resa della tangente con alone soft di selezione, il mirino magnetico dorato sul punto notevole e il perfetto bilanciamento dei token nei due temi (senza mai ricorrere a filtri di sfocatura incompatibili con GPUI) confermano la qualità estetica approvata per Athena.
* **Il modello mentale del Dialog di Uscita:** la scelta di isolare in un riquadro dedicato l'elenco esatto delle modifiche create nella sessione, combinata con la separazione netta tra `[Scarta modifiche]` a sinistra e la coppia `[Annulla]` / `[Salva]` a destra, offre all'utente la massima serenità operativa.

## Tavola varianti

# Revisione Senior UI/UX — Tavola `varianti.html` (Athena: Area 3D e Simulazione Fisica)

Ho esaminato i mockup HTML e le 7 catture ad alta risoluzione allegate (`varianti-spazio-scuro-1280.png`, `varianti-spazio-chiaro-1280.png`, `varianti-spazio-menu-scuro-1280.png`, `varianti-simulazione-scuro-1280.png`, `varianti-simulazione-chiaro-1280.png`, `varianti-spazio-scuro-760.png`, `varianti-simulazione-scuro-760.png`), confrontandoli riga per riga con il codice sorgente [varianti.html](docs/mockup/athena-grafici/varianti.html), con il [piano estetico](docs/mockup/athena-grafici/piano-agy.md), con il [brief comune](docs/mockup/athena-grafici/BRIEF.md) e con le decisioni di [REVISIONE.md](docs/mockup/athena-v2/REVISIONE.md).

---

## Verdetto Globale

La tavola presenta una qualità visiva e una densità informativa eccellenti. La fedeltà ai vincoli tecnici di **GPUI** (assenza di `backdrop-filter: blur()`, assenza di gradienti radiali, superfici stratificate nello spazio OKLCH `--surface` $\to$ `--raised` $\to$ `--float`) è rispettata scrupolosamente. Il calcolo analitico sia della geometria 3D (sella $z=x^2-y^2$, piano tangente $\pi: z=2x-y-0,75$, vettore normale $\vec{n}=(-2,1,1)$, determinante hessiano $\det H=-4$) sia della simulazione di Fisica 1 ($v_0=12\text{ m/s}, \theta=50^\circ \implies R=14,46\text{ m}, h_{\max}=4,31\text{ m}, T=1,87\text{ s}$) è impeccabile.

Tuttavia, emergono alcune criticità ergonomiche e visive significative:
1. A **760 px**, l'HUD della simulazione fisica viene forzato a metà altezza del canvas coprendo la traiettoria e la quota massima.
2. Sempre a 760 px, il pulsante di attivazione del pannello laterale scompare arbitrariamente dalla toolbar principale, degradando la coerenza del guscio.
3. Nella vista algebra 3D, il pulsante della tastiera matematica adotta l'icona $\Sigma$ anziché l'icona `keyboard`, generando un equivoco semantico con le funzioni di sommatoria.
4. Nel tema chiaro, la trasparenza al 60% della superficie 3D genera un reticolo confuso che indebolisce la percezione dei volumi.

---

## Elenco Ordinato delle Criticità e Correzioni

### 1. A 760 px l'HUD strip copre la traiettoria parabolica e la quota massima
* **Gravità**: **ALTA** (Usabilità / Leggibilità dati)
* **Dove**: [varianti.html:395](docs/mockup/athena-grafici/varianti.html#L395), selettore `.hud` in `@media (max-width:900px)` e cattura [varianti-simulazione-scuro-760.png](docs/mockup/athena-grafici/catture/varianti-simulazione-scuro-760.png).
* **Problema osservato**: Per evitare la collisione con la pillola `.pill-alg` (`top: 10px; left: 10px`), il CSS a 760 px applica `.hud { top: 50px }`. A questa quota l'HUD (largo circa 260 px) va a posizionarsi direttamente sopra la parte ascendente della parabola e sopra la quota massima $h_{\max} = 4,31\text{ m}$, tagliando le linee di quota e coprendo il settore angolare $\theta = 50^\circ$.
* **Correzione concreta**: 
  Non spingere l'HUD in basso sopra la traiettoria. A 760 px ancorarlo in alto a destra:
  ```css
  @media (max-width: 900px) {
    .hud {
      top: 10px;
      left: auto;
      right: 10px;
      max-width: calc(100% - 150px);
    }
  }
  ```
  In questo modo la pillola `[◧ Parametri]` a sinistra (`left: 10px`, larghezza ~115 px) e l'HUD strip compresso a destra convivono sulla stessa fascia orizzontale superiore senza rubare spazio verticale al moto del proiettile.

---

### 2. Scomparsa del pulsante del pannello algebra/parametri dalla toolbar a 760 px
* **Gravità**: **ALTA** (Coerenza dell'AppShell / Accessibilità)
* **Dove**: [varianti.html:381](docs/mockup/athena-grafici/varianti.html#L381), regola `.tbtn.tgl { display: none }` e catture [varianti-spazio-scuro-760.png](docs/mockup/athena-grafici/catture/varianti-spazio-scuro-760.png), [varianti-simulazione-scuro-760.png](docs/mockup/athena-grafici/catture/varianti-simulazione-scuro-760.png).
* **Problema osservato**: A 760 px il pulsante `[◧]` viene soppresso dalla toolbar `.ws-toolbar`. Il primo controllo visibile a sinistra diventa `Annulla` (`undo-2`). L'utente perde il punto di ancoraggio convenzionale dell'AppShell desktop per la gestione dei pannelli e deve scoprire la pillola flottante interna al canvas (`.pill-alg`). Inoltre, se l'utente desidera riaprire il pannello tramite tastiera o navigazione lineare, l'ordine di tabulazione della toolbar salta completamente il drawer.
* **Correzione concreta**: 
  Rimuovere `.tbtn.tgl { display: none }`. Il pulsante `[◧]` (`34×34px`) deve rimanere il primo elemento a sinistra nella toolbar anche a 760 px, fungendo da attivatore del cassetto laterale (`aria-expanded="false/true"`). La pillola `.pill-alg` sul canvas può rimanere come scorciatoia contestuale supplementare o essere rimossa per lasciare il canvas pulito.

---

### 3. Icona fuorviante per la tastiera matematica nell'header dell'Algebra 3D
* **Gravità**: **ALTA** (Chiarezza delle azioni / Carico cognitivo)
* **Dove**: [varianti.html:511](docs/mockup/athena-grafici/varianti.html#L511), blocco `.alg-h` e cattura [varianti-spazio-scuro-1280.png](docs/mockup/athena-grafici/catture/varianti-spazio-scuro-1280.png).
* **Problema osservato**: Nell'intestazione della Vista Algebra compare `<button class="tbtn" title="Tastiera"><svg><use href="#i-sigma"/></svg></button>`. L'uso del glifo greco Sigma maiuscolo ($\Sigma$) nel software scientifico indica universalmente "Sommatorie", "Simboli speciali" o "Calcolo dell'Analisi", non l'apertura del dispositivo di input (IME/tastiera virtuale). L'utente universitario che cerca la tastiera matematica non assocerà mai il tasto $\Sigma$ all'apertura del dock inferiore.
* **Correzione concreta**: 
  Sostituire il simbolo `#i-sigma` con l'icona standard Lucide `keyboard` (`#i-keyboard`, matrice 24×24 con profilo tastiera e barra spaziatrice). Riservare $\Sigma$ unicamente alla scheda `∫ Σ` all'interno della tastiera stessa.

---

### 4. Eccessiva trasparenza e perdita di profondità volumetrica della sella nel tema chiaro
* **Gravità**: **MEDIA** (Estetica / Leggibilità 3D)
* **Dove**: [varianti.html:408](docs/mockup/athena-grafici/varianti.html#L408), regola `:root[data-theme=light] .g-surf polygon { fill-opacity: .6 }` e cattura [varianti-spazio-chiaro-1280.png](docs/mockup/athena-grafici/catture/varianti-spazio-chiaro-1280.png).
* **Problema osservato**: Nel tema chiaro, l'opacità al 60% fa trasparire eccessivamente le linee della gabbia retrostante e del piano cartesiano. La superficie iperbolica perde corposità volumetrica e assume un aspetto sbiadito, simile a una retinatura sporca, in contrasto con la nettezza del tema scuro dove l'opacità all'80% conferisce solidità scultorea.
* **Correzione concreta**: 
  1. Portare `fill-opacity` a `0.78` anche nel tema chiaro.
  2. Alleggerire il bordo dei singoli poligoni della mesh portandolo a `stroke: color-mix(in srgb, var(--fg) 12%, transparent); stroke-width: 0.35px`.
  3. Mantenere le tinte di quota della serie `--s0` e `--s5` con la saturazione piena già definita per il preset chiaro (`#2F6BDB` e `#6350DF`), garantendo il distacco plastico dalla griglia di sfondo.

---

### 5. Sovrapposizione visiva tra griglia cartesiana di base e curve di livello 3D
* **Gravità**: **MEDIA** (Discriminazione percettiva dei dati)
* **Dove**: [varianti.html:259-272](docs/mockup/athena-grafici/varianti.html#L259-L272), selettori `.gl`, `.lvb` e catture `varianti-spazio-*-1280.png`.
* **Problema osservato**: Sul piano di base ($z = -2$), le iperboli di livello tratteggiate in oro `--s4` (`.lvb`, `stroke-width: 1.5; stroke-dasharray: 7 5`) intersecano le linee della griglia cartesiana (`.gl`, stroke 1px). L'alternanza dei trattini oro con i segmenti grigi della griglia genera un rumore visivo ad alta frequenza che disturba la lettura asintotica delle curve $y = \pm x$.
* **Correzione concreta**: 
  1. Portare lo spessore delle curve di livello sul piano di base a `1.8px` con tratteggio più distanziato: `stroke-dasharray: 8 6`.
  2. Abbassare l'opacità della griglia secondaria sul piano di fondo da `1.0` a `opacity: 0.45` (`stroke: var(--line)`), lasciando solo la griglia principale `--line2` a contrasto intero.
  3. Aggiungere un filetto di alone di contrasto (`paint-order: stroke; stroke: var(--bg); stroke-width: 2.5px`) sulle curve di livello per staccarle nettamente dalle intersezioni della griglia sottostante.

---

### 6. Trattino corto ASCII `-` nelle formule testuali e nel breadcrumb
* **Gravità**: **MEDIA** (Tipografia matematica editoriale)
* **Dove**: [varianti.html:500](docs/mockup/athena-grafici/varianti.html#L500) (`Area grafica · z = x² - y²`), [varianti.html:512](docs/mockup/athena-grafici/varianti.html#L512) (`curva sezione: z = x² - 1`) e [varianti.html:1003](docs/mockup/athena-grafici/varianti.html#L1003) (`y = 1 · z = x² − 1`).
* **Problema osservato**: Nei testi UI (breadcrumb e descrizioni algebriche) è presente il trattino ASCII standard `-` (`U+002D`), corto e collocato sotto l'asse mediano dei caratteri, in violazione del punto 1 di [piano-agy.md](docs/mockup/athena-grafici/piano-agy.md#L70) (*"usare sempre il glifo matematico − (U+2212), mai il trattino corto ASCII -"*).
* **Correzione concreta**: 
  Sostituire sistematicamente il carattere con il glifo `−` (`U+2212`) con le spaziature standard: `z = x² − y²`, `curva sezione: z = x² − 1`, `L: (t ; −0,8 ; 0,36)`.

---

### 7. Mancanza di feedback e disallineamento dello stato per "Curva 2D" nella riga di sezione
* **Gravità**: **BASSA** (Feedback di stato)
* **Dove**: [varianti.html:512](docs/mockup/athena-grafici/varianti.html#L512), bottone `.btn.mini` (`Mostra curva 2D`) e cattura [varianti-spazio-scuro-1280.png](docs/mockup/athena-grafici/catture/varianti-spazio-scuro-1280.png).
* **Problema osservato**: Nella riga algebra $\sigma: y = 1$, il bottone riporta l'etichetta statica `Mostra curva 2D`. Nella scena, il riquadro galleggiante 2D (`.sec2d`) è aperto e visibile in basso a destra. Il bottone non indica lo stato attivo (`aria-pressed="true"`) né muta l'etichetta in "Nascondi curva 2D", impedendo all'utente di capire che premendolo chiuderà il widget 2D.
* **Correzione concreta**: 
  Impostare sul bottone `.btn.mini` lo stato commutabile:
  * Quando `.sec2d` è visibile: `aria-pressed="true"`, classe di sfondo `var(--accent-soft)`, bordo `color-mix(in srgb, var(--accent) 30%, transparent)`, icona con spunta o occhio barrato e testo `Curva 2D aperta` o `Nascondi curva 2D`.
  * Quando `.sec2d` è chiuso: stato neutro a riposo.

---

### 8. Affollamento dell'asse del tempo nel dock sincronizzato a 760 px
* **Gravità**: **BASSA** (Leggibilità numerica)
* **Dove**: [varianti.html:1040-1041](docs/mockup/athena-grafici/varianti.html#L1040-L1041), etichette asse $t$ e cattura [varianti-simulazione-scuro-760.png](docs/mockup/athena-grafici/catture/varianti-simulazione-scuro-760.png).
* **Problema osservato**: Nel grafico temporale a 760 px, la tacca `2,0` s e l'indicatore di unità `t (s)` (`x="408" y="158"`) si trovano a contatto ravvicinato, creando un blocco di testo compresso all'angolo inferiore destro.
* **Correzione concreta**: 
  Spostare l'indicatore dell'asse $t\text{ (s)}$ direttamente nell'header del pannello (`gh2`), ad esempio: `POSIZIONE (m) vs TEMPO (s)`. Questo consente di liberare l'estremo destro dell'asse $X$ nel grafico SVG per visualizzare con respiro il valore terminale `2,0`.

---

## I 3 Interventi che Cambiano di Più

1. **Riposizionamento dell'HUD a 760 px a destra (`top: 10px; right: 10px; left: auto`)**:
   Risolve l'ostruzione visiva più grave della tavola, restituendo respiro alla parabola, al settore angolare $\theta$ e alla quota massima $h_{\max}$ su viewport stretti.
2. **Conservazione del tasto `[◧]` nella barra superiore a 760 px**:
   Mantiene inalterata l'ergonomia desktop-first di Athena, evitando la dispersione dei controlli del cassetto laterale dentro l'area canvas.
3. **Sostituzione dell'icona $\Sigma$ con `keyboard` (`#i-keyboard`) nella vista algebra**:
   Ristabilisce la corretta semantica UI per l'accesso alla tastiera virtuale, eliminando la confusione con le funzioni matematiche di sommatoria.

---

## Ciò che Funziona Già e va Preservato Tassativamente

* **Precisione e correttezza analitica dei dati matematici e fisici**: La sella iperbolica, il piano tangente, la retta normale e le equazioni della cinematica sono calcolati senza approssimazioni fittizie. Tutti i valori a video ($x, y, v_x, v_y, |v|, E, h_{\max}, R, T$) quadrano al millesimo tra HUD, algebra, canvas e grafici temporali.
* **Proiezione 3D e rendering cartesiano puramente vettoriale in SVG/GPUI**: L'implementazione evita qualsiasi shim Three.js o WebGL vietato dalle linee guida GPUI. È disegnata direttamente con primitive vettoriali compatibili al 100% con `plot::paint` e `PathBuilder` di Kosmos.
* **Architettura coordinata della Simulazione (Canvas + Transport + Dock temporale)**: Il cursore verticale dorato sincronizzato a $t = 1,20\text{ s}$ sia su $x(t)/y(t)$ sia su $|v|(t)/v_y(t)$ è il modello di riferimento didattico ideale per risolvere la confusione concettuale tra traiettoria geometrica $y(x)$ e legge oraria $y(t)$.
* **Palette semantica iso-luminosa (`--s0`..`--s7`)**: L'assegnazione dei colori (Glauco per traiettoria e $z(x,y)$, Corallo per accelerazione, Giada per velocità e piano tangente, Orchidea per la curva sezione e quota $y$, Oro per punti critici e livelli) è armonica, coerente con lo Studio v3 e perfettamente calibrata per il contrasto WCAG AA sia su scuro che su chiaro.

## Tavola tastiera

# Revisione UI/UX: Tastiera Matematica a Schermo e Integrazione Grafici (`tastiera.html`)

Questa revisione analizza le 7 catture della tavola `tastiera.html` per l'applicazione desktop Athena (GPUI), confrontandole con le specifiche di [`piano-agy.md`](docs/mockup/athena-grafici/piano-agy.md), i vincoli di [`BRIEF.md`](docs/mockup/athena-grafici/BRIEF.md) e il linguaggio approvato in [`studio-v3.html`](docs/mockup/athena-v2/studio-v3.html) e [`banco.html`](docs/mockup/athena-v2/banco.html).

L'impostazione generale dimostra un'ottima direzione visiva: la stratificazione dei tasti (`--raised` per variabili/cifre, `--surface` per operatori, `--accent` per l'azione primaria) evita l'effetto "tastiera piatta da tablet generico", e il dock si integra con naturalezza nei diversi scenari. Tuttavia, emergono criticità severe sul piano dell'usabilità responsive (in particolare a 760 px), sull'integrità tipografica di alcune formule e sulla coerenza del guscio dell'applicazione.

---

## Elenco delle anomalie ordinate per impatto sull'utente

### Gravità ALTA

#### 1. Scomparsa totale degli operatori di confronto a 760 px nella scheda base `123`
* **Dove**: `tastiera.html:458`, regola `@container mkb (max-width:720px) { .p123 .pad.b { display:none } }`; visibile in `tastiera-banco-scuro-760.png`.
* **Problema osservato**: A 760 px, la media query nasconde completamente il Pad B centrale per risparmiare spazio. In Pad B si trovano `<`, `>`, `≤`, `≥`, `≠`, `≈`, `i`, `∞`. Nella schermata dello strumento **Disequazioni**, il suggerimento sotto il campo recita: *«Scrivi >, <, >= o <=»*. Lo studente si trova dunque davanti a un campo che richiede un operatore di disuguaglianza, ma la tastiera virtuale appena aperta ha cancellato i tasti `<`, `>`, `≤`, `≥` dalla scheda primaria `123`. L'utente è bloccato e non immagina di dover navigare alla scheda `∈ ⇒` per trovare un semplice segno di maggiore.
* **Correzione concreta**: Non nascondere l'intero blocco relazionale. A container `< 720px`, riorganizzare la griglia su 8 colonne principali + 2 colonne azioni. Integrare `<`, `>`, `≤`, `≥` direttamente nella riga 4 del tastierino numerico o sostituire tasti secondari (`π`, `e` o `z`, `t` che possono passare alla scheda `f(x)` o `αβγ`). L'altezza tasto deve rimanere `44px` con passo touch conforme (`--kh: 44px; --kg: 5px`).

#### 2. Rimozione integrale del guscio Workbench v2 e della CTA «Esegui» nel Banco Strumenti
* **Dove**: Sezioni `s-banco` e `s-errore`; catture `tastiera-banco-chiaro-1280.png`, `tastiera-banco-scuro-760.png`, `tastiera-errore-scuro-1280.png`.
* **Problema osservato**: È stata eliminata la barra superiore del Banco Strumenti (`.bar` alta `56px` presente in [`banco.html`](docs/mockup/athena-v2/banco.html#L380)), sostituita da un generico `.sechead` HTML. Mancano: il pulsante freccia indietro `.ibtn`, l'icona strumento colorata `.tile.md.t0`, il pulsante aiuto `[?]`, il pulsante impostazioni di calcolo `[⚙]` e, soprattutto, il pulsante primario d'azione **`.btn.pri` `[Esegui Ctrl ↵]`**. Inoltre, la card `Soluzione` compare già compilata a riposo senza che l'utente abbia inviato il calcolo. Questa discrepanza viola la Regola 1 del brief (*«copia il guscio e i componenti da ../athena-v2/banco.html»*).
* **Correzione concreta**: Ripristinare il componente `.bar` originale di `banco.html`:
  * Altezza fissa `56px`, `border-radius: var(--r-xl)` (`24px`), sfondo `var(--card-bg)`, bordo `1px solid var(--line)`.
  * Zona sinistra: `IconButton` indietro `34×34px`, `.tile.md.t0` (`40×40px`, icona `function`), blocco titoli (`16px semibold` + `13px fg3`), badge `[Algebra]`.
  * Zona destra: bottoni `[?]`, `[⚙]` e bottone primario `[Esegui Ctrl ↵]` (`height: 38px; padding: 0 16px; border-radius: 999px; background: var(--accent); color: var(--onacc)`).
  * La card `Soluzione` non deve mostrare esiti prima dell'azione dell'utente: a riposo deve presentarsi nello stato vuoto/guida con il valore ignoto `—` in `var(--fg3)`.

#### 3. Troncamento del limite superiore dell'integrale nel Composer di chat
* **Dove**: `tastiera.html:466-467` e `633`, `.cmp .medit-f`; cattura `tastiera-composer-scuro-1280.png`.
* **Problema osservato**: Nella riga del Composer, l'espressione matematica mostra il simbolo di integrale $\int$ con il solo limite inferiore `0`. Il limite superiore `1` è completamente tagliato fuori e invisibile. La causa è la combinazione di `overflow: hidden` e `align-items: center` su `.medit`, unita a un'altezza fissa insufficiente per una formula bidimensionale impilata con frazione ed estremi d'integrazione. L'utente legge una formula incompleta e matematicamente errata.
* **Correzione concreta**: 
  * Su `.cmp`: impostare `min-height: 56px` (anziché `52px`) quando contiene formule bidimensionali.
  * Su `.medit`: impostare `overflow-y: visible; padding: 6px 0; align-items: center`.
  * Su `.m-int .lim`: impostare `min-height: 2.3em; justify-content: space-between; font-size: 0.72em; padding: 2px 0`. Il `<span>` del limite superiore richiede `margin-bottom: 2px` per staccarsi dal cielo del glifo $\int$ senza subire clipping.

#### 4. Tasto duplicato ed errato nella scheda Calcolo `∫ Σ` (riga 4, tasto 3)
* **Dove**: `tastiera.html:637` e `725`, `.mkb-panel[data-p="calc"]`; catture `tastiera-schede-scuro-1280.png` e `tastiera-composer-scuro-1280.png`.
* **Problema osservato**: Nella quarta riga della scheda `∫ Σ`, il tasto 1 è `x_□` (pedice), il tasto 2 è `x^□` (apice), e il tasto 3 riporta l'attributo `title="Apice e pedice"`, ma il suo markup interno è `<i class="m-var">x</i><span class="m-sup"><b class="m-slot s"></b></span>`. Manca del tutto il pedice. Visivamente il tasto 3 è una copia esatta del tasto 2 (`x^□`).
* **Correzione concreta**: Sostituire il markup interno del tasto con:
  ```html
  <span class="kl">
    <i class="m-var">x</i>
    <span class="m-scripts">
      <span class="m-sup"><b class="m-slot s"></b></span>
      <span class="m-sub"><b class="m-slot s"></b></span>
    </span>
  </span>
  ```
  Aggiungere la regola CSS:
  ```css
  .m-scripts { display: inline-flex; flex-direction: column; vertical-align: middle; line-height: 0.9; margin-left: 1px; }
  .m-scripts .m-sup { vertical-align: baseline; font-size: 0.65em; }
  .m-scripts .m-sub { vertical-align: baseline; font-size: 0.65em; }
  ```

#### 5. Occlusione dei contenuti e scomparsa della card Soluzione a 760 px nel Banco
* **Dove**: `s-banco`, `.dockwrap`; cattura `tastiera-banco-scuro-760.png`.
* **Problema osservato**: Con i 4 campi input incolonnati a piena larghezza (`span 12`) e il dock della tastiera ancorato fisso in basso con `position: sticky; bottom: 0; z-index: 25` (altezza dock ~286 px), l'intera viewport verticale a 760 px risulta soffocata. La card `Soluzione` è spinta totalmente fuori schermo, e il quarto campo `Vincolo aggiuntivo` è parzialmente coperto. Lo studente non ha alcuna consapevolezza che sotto la tastiera esista una sezione di risultato.
* **Correzione concreta**: 
  * A larghezze `< 860px`, il dock della tastiera non deve rimanere forzatamente aperto a tutta altezza. Deve prevedere uno stato collassato in barra compatta: `height: 36px; padding: 0 12px; border-radius: var(--r-md); background: var(--float); border: 1px solid var(--line2)` con etichetta `[⌨ Apri tastiera matematica]` e pulsante rapido `[Chiudi ✕]`.
  * Quando aperta su schermi stretti, la tastiera deve sovrapporsi come cassetto inferiore flottante (`bottom: 8px; left: 8px; right: 8px; max-height: 45vh`) con ombra profonda `var(--sh-float)`, senza spingere il flusso della pagina verso il basso all'infinito.
  * Ottimizzare i campi del Banco a 760 px: i campi compatti `Variabile` (`span 4`) e `Intervallo del grafico` (`span 8`) possono rimanere affiancati sulla stessa riga, risparmiando oltre 80 px verticali.

---

### Gravità MEDIA

#### 6. Cancellazione immotivata dei controlli di visualizzazione nella barra dell'Area Grafici 2D a 1280 px
* **Dove**: `s-area`, `.ws-toolbar`; cattura `tastiera-area-scuro-1280.png`.
* **Problema osservato**: A 1280 px la barra superiore dell'Area Grafici presenta più di 400 px di spazio orizzontale completamente vuoto tra lo strumento `Misura ▾` e i pulsanti di cronologia `↶/↷`. Nonostante questo vuoto, tutti e 4 i pulsanti di visualizzazione specificati in [`piano-agy.md` §4.2](docs/mockup/athena-grafici/piano-agy.md#L239-L244) (`[#] Griglia`, `[十] Assi`, `[1:1] Scala uguale`, `[⊡] Adatta vista`) e il menu a tendina `[Esporta ▾]` sono stati omessi e compressi dentro un generico menu overflow `[⋯]`. Questo costringe l'utente a clic continui per azioni frequenti come nascondere la griglia cartesiana.
* **Correzione concreta**: Ripristinare nella barra a 1280 px i 4 `IconButton` da `32×32px` (`border-radius: var(--r-xs)` `9px`) con icone Lucide `grid-3x3`, `move`, `equal` (con badge `1:1` in `11px Geist Mono 600`) e `maximize-2`, seguiti dal bottone `.btn.sm` `[Esporta ▾]`. Riservare il menu `[⋯]` esclusivamente per viewport `< 860px`.

#### 7. Assenza dei comandi per aggiungere espressioni nell'Algebra Pane e falso stato di validità
* **Dove**: `s-area`, `.alg-pane`; cattura `tastiera-area-scuro-1280.png`.
* **Problema osservato**: 
  1. Nel pannello Algebra a sinistra mancano sia il pulsante `[+]` nell'header, sia la riga interattiva `[+ Aggiungi...]` in fondo all'elenco. L'utente non dispone di alcun controllo visivo per aggiungere una nuova riga algebrica.
  2. La riga 5 attiva `interseca(f, ⬚)` ha il secondo argomento vuoto con cursore attivo, eppure a destra mostra un'icona verde di spunta `✓` (`.hint-r`). Comunicare visivamente che un'operazione incompleta è "valida/verificata" genera disorientamento cognitivo.
* **Correzione concreta**:
  * Nell'header `.alg-pane header`: aggiungere a destra lo spacer e il bottone `.ibtn` da `28×28px` con icona `plus` e tooltip *"Aggiungi elemento (Invio)"*.
  * In fondo alla lista `.alg-list`: inserire la riga `.alg-add` (`height: 38px; margin: 4px 8px; border: 1px dashed var(--line2); border-radius: var(--r-md); color: var(--fg2); display: flex; align-items: center; justify-content: center; gap: 6px; font: var(--small)`).
  * Nella riga 5 attiva: rimuovere la spunta verde `.hint-r` fintanto che sono presenti slot vuoti `.m-slot`. Sostituirla con un badge neutro in `var(--fg3)` recante `Passo 2/2` o con il solo cursore glauco lampeggiante nello slot.

#### 8. Disallineamento orizzontale tra colonna chat, Composer e Dock della tastiera
* **Dove**: `s-composer`, `.dw`, `.cmp`, `.mkbw`; cattura `tastiera-composer-scuro-1280.png`.
* **Problema osservato**: Nel pannello chat dello Studio, i fumetti di conversazione (`.ask`, `.ans`, `.co`) sono centrati e racchiusi nella colonna `.dw` con `max-width: 720px`. Tuttavia, il campo Composer `.cmp` si estende a tutta larghezza del pannello (~980 px), e il dock della tastiera `.mkb` adotta una terza misura arbitraria (`max-width: 960px; margin: 0 auto`). Questa sovrapposizione di tre larghezze differenti produce un ritmo visivo slegato e caotico.
* **Correzione concreta**: Impostare sia per il contenitore del composer `.cmp` sia per il dock `.mkb` una larghezza massima coerente vincolata alla colonna chat: `max-width: 760px; margin: 0 auto; width: 100%`. In questo modo i margini sinistro e destro della tastiera e del campo di digitazione si allineano con precisione alla gabbia tipografica del dialogo soprastante.

#### 9. Illeggibilità grafica dei tasti template per Matrici e Vettori nella scheda `∫ Σ`
* **Dove**: `tastiera.html:397-399` e `637`, `.m-mat`; cattura `tastiera-schede-scuro-1280.png`.
* **Problema osservato**: Nei tasti per la matrice $2\times 2$, matrice $3\times 3$ e vettori colonna, vengono renderizzati dentro un singolo tasto da `40px` fino a 9 quadratini tratteggiati `.m-slot.s` (`width: 7px; height: 10px; border: 1.2px solid var(--accent)`). Il risultato a schermo normale è un agglomerato di pixel indistinti che sembra un difetto di rendering anziché l'icona stilizzata di una matrice.
* **Correzione concreta**: All'interno delle etichette dei tasti `.kkey.tpl`, rappresentare le celle della matrice non con slot tratteggiati da form, ma con micro-glifi solidi: quadratini o cerchietti pieni `width: 3.5px; height: 3.5px; border-radius: 1px; background: var(--fg2)` disposti a griglia con gap di `3px`. Solo una volta premuto il tasto, la formula generata nell'editor strutturato mostrerà i veri slot interattivi `.m-slot` ad altezza intera (`14×17px`).

#### 10. Troncamento distruttivo della formula nel banner di errore sintattico
* **Dove**: `s-errore`, `.mkb-prev.bad`; cattura `tastiera-errore-scuro-1280.png`.
* **Problema osservato**: Quando lo studente inserisce un'espressione con sintassi incompleta (`x^ - 4 > 0`), la barra di anteprima della tastiera (`.mkb-prev.bad`) mostra unicamente `x^⬚` e cancella completamente il resto della formula (`− 4 > 0`). L'utente ha l'impressione che la seconda metà della propria espressione sia andata perduta o sia stata scartata dall'applicazione.
* **Correzione concreta**: La barra di anteprima deve conservare e mostrare l'intera espressione digitata:
  ```html
  <span class="math pv">
    <i class="m-var">x</i><span class="m-sup"><b class="m-slot err"></b></span>
    <span style="color:var(--fg3)"> − 4 &gt; 0</span>
  </span>
  ```
  Evidenziare in rosso (`var(--err)`) esclusivamente il nodo sintattico errato o mancante, lasciando il resto del testo visibile in grigio attenuato `var(--fg3)`.

#### 11. Pulsante freccia `[ > ]` isolato ed equivoco nella barra delle schede
* **Dove**: `tastiera.html:425` e `636`, `.mkb-tabs .nxt`; catture `tastiera-composer-scuro-1280.png`, `tastiera-banco-chiaro-1280.png`.
* **Problema osservato**: Nella barra superiore della tastiera, dopo l'elenco delle schede `.seg`, vi è uno spazio vuoto seguito da un'icona freccia destra isolata `[ > ]`, collocata subito prima del pulsante `Chiudi ✕`. A 1280 px tutte le 6 schede sono interamente visibili a colpo d'occhio senza alcuna necessità di scrolling. La freccia `>` solitaria a destra sembra un'azione associata al comando "Chiudi" o suggerisce erroneamente la presenza di schede nascoste.
* **Correzione concreta**: 
  * A 1280 px nascondere il pulsante (`display: none`).
  * Qualora venga mantenuto come scorciatoia per scorrere rapidamente alla scheda successiva, non lasciarlo fluttuare vicino a `Chiudi`: integrarlo visivamente come terminazione destra del componente `.seg` (`border-left: 1px solid var(--line); border-radius: 0 999px 999px 0`) oppure rimuoverlo del tutto, affidando il cambio scheda ai soli click sui tab o a `Ctrl+Tab`.

---

### Gravità BASSA

#### 12. Incoerenza tra la notazione delle coordinate sul grafico e nell'Algebra Pane
* **Dove**: `s-area`, canvas `.gv`; cattura `tastiera-area-scuro-1280.png`.
* **Problema osservato**: Sul piano cartesiano i punti notevoli sono etichettati con punto e virgola: `max (-1; 2)`, `min (1; -2)`, `A = (2; 2)`. Nel pannello Algebra a sinistra la definizione usa la virgola: `A = (a, f(a))`. Nella barra di stato inferiore le coordinate del cursore usano la convenzione decimale italiana con virgola: `x = 1,40  y = -1,64`. Inoltre, i 3 zeri della funzione sull'asse $X$ presentano i cerchietti di marcatore ma sono privi di qualsiasi etichetta testuale.
* **Correzione concreta**: Standardizzare la convenzione tipografica:
  * Quando le coordinate sono numeri interi, adottare la virgola con spaziatura fine come nei testi universitari: `Max(−1, 2)`, `Min(1, −2)`, `A(2, 2)`.
  * Riservare il punto e virgola `(-1,73; 0)` solo quando compaiono cifre decimali con virgola.
  * Aggiungere i valori simbolici esatti accanto ai pallini degli zeri sull'asse $X$: etichette in `11.5px Geist Mono` per `−√3`, `(0, 0)`, `√3`.

#### 13. Contrasto debole dei tasti disabilitati in tema chiaro
* **Dove**: `.kkey.dis`, `.kkey[aria-disabled=true]`; cattura `tastiera-banco-chiaro-1280.png`.
* **Problema osservato**: Nel tema chiaro, i tasti disabilitati dal profilo motore (`i`, `≈`, `ⁿ√□`, `x_□`) hanno bordo tratteggiato `1px dashed var(--line2)` (`#10182824`) su fondo `--bg` (`#F5F7FA`). Il contrasto del tratteggio è quasi impercettibile, facendo sembrare i tasti dei "vuoti" o bug di layout anziché controlli non consentiti.
* **Correzione concreta**: Impostare per lo stato disabilitato in chiaro:
  `background: color-mix(in srgb, var(--raised) 60%, transparent); border: 1px solid var(--line); color: var(--fg3); opacity: 0.38; cursor: not-allowed;`
  Un bordo solido ma attenuato mantiene la griglia geometrica pulita senza dare la sensazione di un buco nella tastiera.

#### 14. Dispersione ergonomica dei tasti parentesi e uguaglianza nella scheda `123`
* **Dove**: `tastiera.html:432-434`, `.p123`; cattura `tastiera-schede-scuro-1280.png`.
* **Problema osservato**: Nella scheda principale `123`, le parentesi `(` e `)` sono posizionate nell'angolo inferiore sinistro (colonne 1-2 della riga 4), mentre le cifre numeriche `0..9` si trovano all'estrema destra (colonne 7-9). Quando lo studente digita un'espressione comune come `3*(x + 1)`, la mano deve saltare continuamente da un estremo all'altro del layout. Inoltre l'uguale `=` è collocato nel pad numerico, mentre il diverso `≠` e i simboli `<`, `>`, `≤`, `≥` sono collocati nel pad centrale.
* **Correzione concreta**: Raggruppare le parentesi `(` e `)` a ridosso del blocco numerico (ad esempio nelle prime colonne del pad C o nella riga superiore delle cifre). Tenere i simboli di confronto e relazione raggruppati in modo contiguo.

#### 15. Lessico tecnico e contratto nel tasto «Campo succ.»
* **Dove**: `tastiera.html:638`, `.kkey.act2.w2`; catture `tastiera-composer-scuro-1280.png`, `tastiera-banco-chiaro-1280.png`.
* **Problema osservato**: La dicitura `"Campo succ."` con abbreviazione tronca evoca la compilazione di una maschera dati (form impiegatizio), non il movimento tra numeratore, denominatore o esponenti in una formula matematica.
* **Correzione concreta**: Sostituire il testo con un più naturale ed elegante **`Avanti ⇥`** oppure **`Prossimo ⇥`**, mantenendo il tooltip esplicito: *"Passa al segnaposto successivo (Tab)"*.

#### 16. Sovrapposizione delle etichette matematiche nel canvas cartesiano 2D
* **Dove**: `s-area`, canvas `.gv`; cattura `tastiera-area-scuro-1280.png`.
* **Problema osservato**: Nel quadrante in alto a destra ($x \approx 2.2, y \approx 4.8$), l'etichetta arancione della retta tangente `t` e l'etichetta blu della curva `f(x) = x³ − 3x` si trovano a meno di `10px` l'una dall'altra, proprio nel punto in cui curva e tangente convergono. I due testi si accavallano e generano confusione di lettura.
* **Correzione concreta**: Spostare l'etichetta `f(x) = x³ − 3x` in corrispondenza del massimo locale a sinistra (`x = -1.6, y = 2.4`) o lungo l'arco centrale vicino al flesso, lasciando al vertice destro la sola etichetta corallo `t : y = 9x − 16`.

#### 17. Feedback `:active` affidato a `transform: scale()` non reso da GPUI
* **Dove**: `tastiera.html:444`, `.kkey:active`, `.kkey.is-act`.
* **Problema osservato**: È stata inserita la proprietà CSS `transform: scale(.96)`. Come evidenziato nelle linee guida GPUI e nel piano estetico, GPUI su Linux non implementa le trasformazioni CSS arbitrarie su elementi `div`. La transizione non verrà resa a runtime nell'applicazione Rust.
* **Correzione concreta**: Rimuovere `transform: scale(.96)` e affidare l'intero riscontro tattile al cambio di superficie e contorno:
  ```css
  .kkey:active, .kkey.is-act {
    background: var(--press);
    border-color: var(--accent);
    color: var(--fg);
    box-shadow: inset 0 2px 4px rgba(0, 0, 0, 0.4);
  }
  ```

---

## I 3 interventi che trasformano l'esperienza

1. **Garantire la presenza degli operatori relazionali (`<`, `>`, `≤`, `≥`) a 760 px e sbloccare la visibilità della Soluzione**:
   Evitare la rimozione cieca di Pad B e convertire il dock inferiore in un elemento collassabile. In questo modo lo studente che risolve disequazioni su schermo compatto ha a portata di mano i simboli fondamentali e non si vede oscurata la card con l'esito del calcolo.
2. **Ripristinare la barra superiore del Banco Strumenti (Workbench v2) con la CTA primaria «Esegui»**:
   Riportare la struttura approvata di `banco.html` (`height: 56px`, pulsante indietro, tile materia, impostazioni e bottone `[Esegui Ctrl ↵]`), restituendo all'interfaccia il suo scopo primario e la piena coerenza con il resto dell'applicazione.
3. **Ripristinare l'integrità tipografica delle formule e dei tasti di calcolo**:
   Risolvere il clipping verticale dell'integrale nel Composer (`min-height: 56px` ed eliminazione di `overflow: hidden` restrittivo), correggere il tasto `x_□^□` con pedice e apice nella scheda `∫ Σ`, e semplificare i template matrice sostituendo le 9 caselle tratteggiate con micro-punti puliti e leggibili.

---

## Ciò che funziona già e va preservato

* **Gerarchia cromatica e materica dei tasti**: la tripartizione tra `--raised` (cifre e variabili), `--surface` (operatori e funzioni) e `--accent` (`Invio`) conferisce alla tastiera un aspetto da strumento accademico di precisione, ordinato e lontano dall'effetto giocattolo di molte tastiere virtuali.
* **Scheda `unità` con glifi e didascalie dei prefissi**: l'inserimento delle micro-etichette (`μ micro`, `m milli`, `k kilo`, `M mega`) risolve alla radice le classiche ambiguità tra grandezze e prefissi metrologici per gli studenti di Fisica 1.
* **Barra di anteprima in Profilo Motore (`.mkb-prev`)**: la visualizzazione tipografata in tempo reale con validazione sintattica (`✓ Sintassi valida` / `Pos. N: atteso...`) rappresenta un ponte eccellente tra la digitazione ASCII standard e il motore di calcolo simbolico.
* **Rispetto rigoroso della convenzione Kosmos per il dato non disponibile**: la presenza del trattino lungo `—` in `var(--fg3)` nella card Soluzione in attesa di calcolo (anziché zeri fittizi o stati di errore preventivi) rispetta fedelmente la regola di design system approvata.
* **Precisione cartesiana del grafico inline**: la curva cubica $f(x) = x^3 - 3x$, il posizionamento del punto di tangenza $A(2, 2)$ e l'inclinazione reale della retta $y = 9x - 16$ sono matematicamente accurati e coerenti tra vista algebra e vista grafica.

# Secondo giro (gemini-3.8-flash-high --rapido, 2026-11-20)

## Tavola incorporato

# Revisione UI/UX — Secondo Giro: Tavola `incorporato.html` (G-01)

Verifica effettuata sulle nuove catture generate da [incorporato.html](docs/mockup/athena-grafici/incorporato.html):
- [incorporato-chat-scuro-1280.png](docs/mockup/athena-grafici/catture/incorporato-chat-scuro-1280.png)
- [incorporato-banco-chiaro-1280.png](docs/mockup/athena-grafici/catture/incorporato-banco-chiaro-1280.png)
- [incorporato-chat-scuro-760.png](docs/mockup/athena-grafici/catture/incorporato-chat-scuro-760.png)
- (Confrontate anche con le varianti [incorporato-chat-hover-scuro-1280.png](docs/mockup/athena-grafici/catture/incorporato-chat-hover-scuro-1280.png), [incorporato-chat-chiaro-760.png](docs/mockup/athena-grafici/catture/incorporato-chat-chiaro-760.png) e [incorporato-banco-scuro-760.png](docs/mockup/athena-grafici/catture/incorporato-banco-scuro-760.png)).

---

### Esito Verifica Punti ALTA del Primo Giro

Tutti i punti ad alta gravità segnalati nel primo giro in [REVISIONE-incorporato.md](docs/mockup/athena-grafici/REVISIONE-incorporato.md#L7-L10) risultano **risolti**:
1. **Layout a 760 px**: il pulsante «Aggiungi al quaderno» ridotto a icona 28×28 px evita l'overflow della testata; la barra comandi è contenuta senza fuoriuscire dal canvas; i chip della legenda vanno a capo su due righe in modo ordinato.
2. **Sfondo barra comandi**: lo sfondo della toolbar è ora opaco (`--float`, `#212836` scuro / `#FFFFFF` chiaro), eliminando ogni trasparenza spuria o lettura confusa con le curve retrostanti.
3. **Rigore matematico in Chat**: tracciate entrambe le tangenti orizzontali $y = 2$ e $y = -2$ (`--s2`), chip aggiornato in $t: y = \pm 2$, e inserite le etichette per gli zeri $-\sqrt{3}$, $\sqrt{3}$ e per il flesso `Flesso (0, 0)`.
4. **Notazione in Esito**: la formula ambigua con punto mediano è stata corretta con freccia funzionale (`x = −1 → f(−1) = 1` e `x = 2 → f(2) = 4`).

Dall'ispezione delle nuove catture **non sono emersi nuovi problemi bloccanti di gravità ALTA**.

**NESSUN ALTA**

---

### Punti MEDIA ancora Aperti o Emersi nel Secondo Giro

| Gravità | Dove | Problema osservato | Correzione concreta |
| :--- | :--- | :--- | :--- |
| **MEDIA** | [incorporato-chat-scuro-760.png](docs/mockup/athena-grafici/catture/incorporato-chat-scuro-760.png) — Barra flottante del grafico (`.gv-bar`, [incorporato.html#L335-L338](docs/mockup/athena-grafici/incorporato.html#L335-L338)) | **Asimmetria della coppia di zoom a 760 px**: il pulsante `Ingrandisci (+)` è rimasto visibile nella barra diretta, mentre `Riduci zoom (−)` è stato nascosto con la classe `.ovf` e spostato dentro il menu a tendina `⋯`. L'utente può ingrandire con un tocco diretto, ma per ridurre lo zoom deve compiere un'azione a due passaggi aprendo il menu, rompendo la parità ergonomica dei controlli. A 760 px la barra occupa solo ~122 px su un canvas largo 448 px (ci sono oltre 300 px liberi). | In [incorporato.html#L413](docs/mockup/athena-grafici/incorporato.html#L413) (e sezioni correlate), togliere la classe `ovf` dal pulsante `Riduci zoom (−)` trasformandolo in `<button class="gvb " aria-label="Riduci zoom (−)" title="Riduci zoom (−)">`. La barra a 760 px accoglierà 5 pulsanti (`Adatta`, `−`, `+`, `⋯`, `⤢`) per una larghezza di ~154 px, perfettamente simmetrica ed ergonomica. |
| **MEDIA** | [incorporato-banco-chiaro-1280.png](docs/mockup/athena-grafici/catture/incorporato-banco-chiaro-1280.png) — Card Grafico, etichetta flesso ([incorporato.html#L415](docs/mockup/athena-grafici/incorporato.html#L415)) | **Etichetta del flesso priva di coordinate**: sul canvas di Banco l'etichetta del punto di flesso all'origine riporta solo `Flesso`, a differenza di `Max (−1, 2)` e `Min (1, −2)` che hanno le coordinate esplicite, e in contrasto con la vista Chat dove è etichettato `Flesso (0, 0)`. Nella tabella "Punti notevoli" subito sotto le coordinate `(0, 0)` sono presenti, rendendo il grafico disomogeneo. | In [incorporato.html#L415](docs/mockup/athena-grafici/incorporato.html#L415), sostituire `<text x="343.0" y="164.0" ...>Flesso</text>` con `<text x="343.0" y="152.0" ...>Flesso (0, 0)</text>`, alzando la coordinata $Y$ di 12 px per evitare interferenze con la tacca `1` a $X=404.2$ e con la parabola. |
| **MEDIA** | [incorporato-banco-chiaro-1280.png](docs/mockup/athena-grafici/catture/incorporato-banco-chiaro-1280.png) — Card Grafico, terzo punto d'intersezione con la retta $y=a$ ([incorporato.html#L415](docs/mockup/athena-grafici/incorporato.html#L415)) | **Punto d'intersezione $(2, 2)$ non etichettato**: lo slider del parametro $a = 2,0$ recita: *«La retta y = a taglia la curva in tre punti, due coincidenti»*. Sul grafico sono marcati il punto di tangenza/massimo $(-1, 2)$ e il terzo punto d'intersezione a $(2, 2)$ (pallino viola `--s5`), ma quest'ultimo non ha alcuna etichetta testuale e non compare nella tabella, lasciando l'affermazione della didascalia priva di riscontro diretto. | In [incorporato.html#L415](docs/mockup/athena-grafici/incorporato.html#L415), subito dopo il cerchietto a `cx="477.5" cy="110.0"`, aggiungere l'etichetta in tinta `--s5`: `<text x="488" y="104" text-anchor="start" font-size="11" font-weight="600" font-family="var(--font)" style="fill:var(--s5);paint-order:stroke;stroke:var(--bg);stroke-width:3px">(2, 2)</text>`. |
| **MEDIA** | [incorporato-banco-chiaro-1280.png](docs/mockup/athena-grafici/catture/incorporato-banco-chiaro-1280.png) — Tabella Punti notevoli e campo Intervallo ([incorporato.html#L415](docs/mockup/athena-grafici/incorporato.html#L415)) | **Spazio spurio prima del punto e virgola**: nella colonna "APPROSSIMATO" della tabella, le coordinate degli zeri sono formattate come `≈ (−1,732 ; 0)` e `≈ (1,732 ; 0)`, con uno spazio errato prima del punto e virgola. Analogamente, il campo input "Intervallo del grafico" riporta `-4 ; 4`. In tipografia italiana il punto e virgola non ammette spazio antecedente. | In [incorporato.html#L415](docs/mockup/athena-grafici/incorporato.html#L415), rimuovere lo spazio prima del punto e virgola: sostituire con `≈ (−1,732; 0)`, `≈ (1,732; 0)` e nel campo input impostare `value="-4; 4"`. |
| **MEDIA** | [incorporato-chat-scuro-1280.png](docs/mockup/athena-grafici/catture/incorporato-chat-scuro-1280.png) / [incorporato-banco-chiaro-1280.png](docs/mockup/athena-grafici/catture/incorporato-banco-chiaro-1280.png) — Chip legenda e didascalie ([incorporato.html#L413-L415](docs/mockup/athena-grafici/incorporato.html#L413-L415)) | **Spazio spurio prima dei due punti nelle formule**: sia nei chip della legenda che nella didascalia `.fig-f` compare la notazione `t : y = ±2` e `t : y = −2 (x₀ = 1)` con spazio prima dei due punti. La corretta notazione matematica e tipografica non prevede spazio prima del colon che nomina la curva ($t\colon y = \pm 2$). | Sostituire in [incorporato.html#L413-L415](docs/mockup/athena-grafici/incorporato.html#L413-L415) le occorrenze di `<i>t</i> : <i>y</i>` con `<i>t</i>: <i>y</i>`. |

---

### I 3 Interventi che Cambiano di Più

1. **Ripristino della simmetria dello zoom a 760 px**: evitare l'attrito cognitivo di un'interfaccia in cui si ingrandisce con un clic diretto ma per rimpicciolire si è costretti ad aprire un menu secondario. Mantenere sia `−` che `+` sulla barra garantisce parità operativa su schermi compatti.
2. **Coerenza e completezza dei punti sul canvas cartesiano**: uniformare l'etichetta del flesso (`Flesso (0, 0)`) tra Chat e Banco e aggiungere la coordinata visiva `(2, 2)` per l'intersezione della retta parametrica $y = a$, allineando la precisione della grafica alle spiegazioni testuali e alla tabella.
3. **Rigore tipografico dei segni d'interpunzione matematici**: eliminare gli spazi spuri prima di due punti (`t: y`) e punto e virgola (`(-1,732; 0)`, `-4; 4`), garantendo l'eleganza editoriale e la fedeltà a un manuale universitario di riferimento richiesta dal piano estetico.

---

### Ciò che Funziona Già e va Preservato

- **Risoluzione solida dei punti critici del primo giro**: l'adattamento responsive della testata (con pulsante quaderno compatto a sola icona 28 px) e della barra strumenti è ora pulito ed esente da overflow visibili.
- **Armonia cromatica e contrasto WCAG**: la tavolozza categorica delle curve (`--s0` blu primario, `--s1` arancio derivata, `--s2` verde tangenti, `--s5` indaco secante, `--gold` punti notevoli) è perfettamente leggibile sia sul fondo scuro (`#0E1117`) sia sul fondo chiaro (`#F5F7FA`), mantenendo contrasti ben al di sopra di 4.5:1.
- **Componente GraphView modulare e riusabile**: la stessa architettura visiva funziona con naturalezza nel flusso conversazionale della chat, nella scheda di lavoro interattiva del banco e nella card dei risultati, con affordance chiare per l'apertura a tutto schermo (`⤢`).

## Tavola area

# Revisione UI/UX: Area di Lavoro 2D (`area.html`) — Secondo Giro

**Destinatario:** Claude (Agente di Sviluppo Athena / Kosmos)  
**Tavola esaminata:** [`area.html`](docs/mockup/athena-grafici/area.html) (G-01)  
**Riferimenti normativi:** [`BRIEF.md`](docs/mockup/athena-grafici/BRIEF.md), [`piano-agy.md` (§4.2, §4.5)](docs/mockup/athena-grafici/piano-agy.md#L180-L285), [`REVISIONE-area.md`](docs/mockup/athena-grafici/REVISIONE-area.md)  
**Catture analizzate:**
- [`area-area-scuro-1280.png`](docs/mockup/athena-grafici/catture/area-area-scuro-1280.png)
- [`area-tastiera-chiaro-1280.png`](docs/mockup/athena-grafici/catture/area-tastiera-chiaro-1280.png)
- [`area-cassetto-scuro-760.png`](docs/mockup/athena-grafici/catture/area-cassetto-scuro-760.png)
- [`area-uscita-scuro-1280.png`](docs/mockup/athena-grafici/catture/area-uscita-scuro-1280.png)

---

## Esito della Verifica sui Punti ALTA

Tutti i tre punti a gravità **ALTA** sollevati nel primo giro sono stati risolti con successo:
1. **Barra superiore compatta (82 px totali)**: la suddivisione a 40 px + 42 px restituisce respiro al canvas; il toggle Algebra è separato dagli strumenti da un divisore verticale nitido e il chip di ritorno è un chiaro pulsante interattivo con hover.
2. **Cassetto a 760 px accessibile e chiudibile**: introdotto il pulsante `[←]` dedicato nella testata `.alg-h` e lo scrim cliccabile a tutto schermo; la pillola flessibile scompare ordinatamente all'apertura del cassetto.
3. **Tastiera matematica in dock flottante**: la tastiera ora galleggia sul canvas cartesiano (`bottom: 52px`, elevazione `--sh-float`), lasciando alla Vista Algebra la sua altezza piena al 100% senza alcuna compressione verticale delle righe.

Non sono emerse nuove criticità bloccanti o a gravità alta sulle nuove catture.

**NESSUN ALTA**

---

## Punti MEDIA Ancora Aperti o Emersi dalle Nuove Modifiche

Riporto di seguito i soli punti a gravità **MEDIA** rilevati sul codice e sulle catture del secondo giro, con riscontro puntuale e correzione concreta con valori esatti:

1. **Etichetta della curva primaria $f(x)$ tagliata fuori dal viewport SVG**
   - **Gravità:** MEDIA
   - **Cattura:** [`area-area-scuro-1280.png`](docs/mockup/athena-grafici/catture/area-area-scuro-1280.png), [`area-tastiera-chiaro-1280.png`](docs/mockup/athena-grafici/catture/area-tastiera-chiaro-1280.png)
   - **Dove:** [`area.html#L466`](docs/mockup/athena-grafici/area.html#L466) — `<text class="lb" x="220.8" y="814.6" style="fill:var(--s0)">f</text>`
   - **Problema osservato:** L'etichetta identificativa della funzione primaria $f$ ha coordinata $Y = 814.6$, mentre il `viewBox` del canvas SVG termina rigidamente a $Y = 780$ (`viewBox="0 0 900 780"`). Di conseguenza, il glifo $f$ risulta completamente tagliato fuori e invisibile sul canvas cartesiano. Tutte le altre curve secondarie e rette ($g$, $t$, $r$) possiedono un'etichetta chiaramente visibile sul tracciato, lasciando la curva principale paradossalmente orfana di identificazione grafica.
   - **Correzione concreta:** Riposizionare l'etichetta $f$ entro le coordinate visibili della curva. Ancorarla sul tratto ascendente sinistro prima dello zero $Z_1$, ad esempio a $X = 260$, $Y = 490$ (corrispondente a $x \approx -1.98$, $y \approx -1.65$, in `text-anchor="end"` con classe `.lb`), oppure sul ramo destro crescente a $X = 670$, $Y = 120$.

2. **Frammentazione ed errato raggruppamento dei tasti operatori/variabili nella scheda `cmd` della tastiera**
   - **Gravità:** MEDIA
   - **Cattura:** [`area-tastiera-chiaro-1280.png`](docs/mockup/athena-grafici/catture/area-tastiera-chiaro-1280.png)
   - **Dove:** [`area.html#L504-L511`](docs/mockup/athena-grafici/area.html#L504-L511) (`.keys`, griglia tasti)
   - **Problema osservato:** L'espansione a due colonne del tasto `interseca_vicino` (`.k.w2`) nella riga 1 ha sfasato il conteggio orizzontale a 8 colonne: il comando `dati` è slittato come primo elemento della riga 2, e l'operatore `=` è slittato a inizio della riga 3. Si crea così una forte incoerenza ergonomica: i simboli di sintassi sono spezzati (`( )` e `,` a fine riga 2, `=` isolato all'estrema sinistra della riga 3) e l'operatore `=` precede subito la sequenza di variabili `f, g, A, a, x, t, r`. Chi inserisce una formula complessa (es. `tangente(f, A)`) è costretto a saltare continuamente con lo sguardo tra la fine della riga 2 e l'inizio della riga 3.
   - **Correzione concreta:** Riorganizzare la sequenza dei bottoni in `.keys` preservando la contiguità semantica:
     - Riga 1 (comandi): `punto_su`, `interseca_vicino` (span 2), `tangente`, `zero`, `estremo`, `derivata`, `area`.
     - Riga 2 (comandi + sintassi): `distanza`, `pendenza`, `traccia`, `nascosto`, `retta`, `dati`, `( )`, `,`.
     - Riga 3 (operatore + variabili compatte): `=`, `x`, `t`, `a`, `r`, `f`, `g`, `A`.  
     In questo modo i tasti di punteggiatura/operatore rimangono allineati verticalmente o raccolti, e le variabili algebriche formano un blocco coerente.

3. **Troncamento della guida operativa a 760 px dovuto alla persistenza delle coordinate cartesiane**
   - **Gravità:** MEDIA
   - **Cattura:** [`area-cassetto-scuro-760.png`](docs/mockup/athena-grafici/catture/area-cassetto-scuro-760.png)
   - **Dove:** [`area.html#L266-L268`](docs/mockup/athena-grafici/area.html#L266-L268) (`@media (max-width:900px)`, `.stb`, `.xy`)
   - **Problema osservato:** A 760 px, benché il badge d'aggancio sia stato compresso a icona da 22 px, il blocco delle coordinate puntatore continue `.xy` (`x = −1,732   y = 0,000`, ingombro ~135 px) rimane attivo a destra. Di conseguenza, lo spazio utile centrale per il suggerimento contestuale dello strumento (`.stb .hint`) si riduce a circa 410 px, provocando il troncamento con ellissi proprio sui comandi di cancellazione ed uscita (`t selezionata · trascina A per spostare la tangente · Canc per...`). L'utente su finestra stretta o split-screen perde la visibilità di `Canc per eliminarla · Esc per tornare a Sposta`.
   - **Correzione concreta:** Nella media query `@media (max-width:900px)` aggiungere `.stb .xy { display: none; }` (o abbreviarle in caso di aggancio attivo). Il guadagno netto di 135 px consente alla stringa di guida operativa di visualizzarsi per intero senza troncamenti su larghezze fino a 760 px.

---

## I 3 Interventi che Cambiano di Più

1. **Ripristino della visibilità del glifo $f$ sul canvas cartesiano**: correggere la coordinata $Y$ da $814.6$ a un valore interno al `viewBox` ($Y \le 780$), restituendo immediata leggibilità alla curva madre dello studio di funzione.
2. **Raggruppamento logico della tastiera matematica (`cmd`)**: allineare operatori di sintassi (`=`, `,`, `( )`) e compattare il gruppo variabili (`x, t, a, r, f, g, A`), eliminando il salto cognitivo causato dallo slittamento di `=`.
3. **Occultamento di `.xy` a 760 px**: liberare la barra di stato inferiore per mostrare per intero la guida interattiva dello strumento attivo e le scorciatoie di annullamento/cancellazione (`Canc`, `Esc`).

---

## Ciò che Funziona Già e va Preservato

- **Ergonomia del dock tastiera flottante**: l'ancoraggio a elevazione `--sh-float` sul canvas salvaguarda l'altezza della Vista Algebra, permettendo la visualizzazione simultanea della formula in editing e di tutte le definizioni dipendenti.
- **Pulizia della Vista Algebra a riposo**: l'occultamento dei pulsanti `⋯` su desktop (visibili solo con hover o selezione attiva) restituisce un aspetto editoriale nitido, valorizzando la tipografia matematica strutturata e gli stati speciali (errore di sintassi con chip di correzione e oggetto non definito).
- **Risoluzione delle collisioni geometriche**: il riposizionamento dell'etichetta del massimo $M_1$ a sinistra del vertice e lo spostamento di $Z_2$ a destra dell'asse Y hanno eliminato ogni sovrapposizione attorno all'origine cartesiana.
- **Finestra di conferma uscita impeccabile**: la separazione della nota informativa sul messaggio del tutor sotto l'elenco puntato rispetta perfettamente le linee guida Kosmos e rende la decisione di salvataggio limpida e priva di ambiguità.

## Tavola varianti

# Revisione UI/UX — Secondo Giro: Tavola `varianti.html`

Ho esaminato nel dettaglio le nuove catture ad alta risoluzione (`varianti-spazio-scuro-1280.png`, `varianti-simulazione-chiaro-1280.png`, `varianti-spazio-scuro-760.png`, insieme a `varianti-spazio-chiaro-1280.png`, `varianti-simulazione-scuro-760.png`, `varianti-cassetto-scuro-760.png`, `varianti-affiancati-scuro-760.png` e `varianti-spazio-menu-scuro-1280.png`) e verificato la corrispondenza con il codice sorgente di [varianti.html](docs/mockup/athena-grafici/varianti.html) e gli esiti del primo giro in [REVISIONE-varianti.md](docs/mockup/athena-grafici/REVISIONE-varianti.md).

---

### Verifica dei punti ALTA del primo giro
- **Punto 1 (HUD a 760 px)**: **Risolto**. La rimozione della pillola ridondante ha permesso di riposizionare l'HUD in alto a sinistra (`top: 10px; left: 10px`), lasciando la parabola del moto, la traiettoria e la quota $h_{\max} = 4,31\text{ m}$ pienamente visibili e sgombre da qualsiasi collisione.
- **Punto 2 (Pulsante `◧` a 760 px)**: **Risolto**. Il pulsante di apertura/chiusura del cassetto è ora stabilmente presente nella barra degli strumenti a tutte le larghezze, con stato `aria-pressed` sincronizzato sia a cassetto aperto sia a cassetto chiuso.
- **Punto 3 (Icona $\Sigma$ per la tastiera)**: **Risolto**. Nell'header di `Algebra 3D` compare ora la corretta icona `keyboard`, perfettamente allineata al linguaggio visivo delle altre tavole (`area.html`, `tastiera.html`).

Non sono emersi nuovi difetti bloccanti o critici.

**NESSUN ALTA**

---

### Punti MEDIA aperti

- **MEDIA** | `varianti-simulazione-chiaro-1280.png` (e scuro) | **Collisione e affollamento delle etichette nel triangolo di scomposizione vettoriale** (canvas moto parabolico a $t = 1,20\text{ s}$, riga 1028): l'etichetta $v_x$ (definita a $y = 139.6$) è collocata dentro il triangolo rettangolo delle componenti a soli $2\text{ px}$ dall'asta diagonale del vettore $\vec{v}$ (che termina a $y = 141.7$), sovrapponendosi quasi al tratto verde; inoltre la componente verticale $v_y$ (citata nella checkbox `v_x, v_y`) non ha etichetta visibile ed è solo un segmento tratteggiato anonimo.  
  *Correzione concreta*: spostare l'etichetta $v_x$ **sopra** il cateto orizzontale a $y = 117.0$ (`text-anchor="middle"`) anziché $139.6$; aggiungere a destra del cateto verticale l'etichetta $v_y$: `<text class="lsm" x="588.0" y="133.0"><tspan class="mvt">v</tspan><tspan class="lsub" dy="3">y</tspan></text>`; riposizionare l'etichetta $\vec{v}$ a $x = 592.0, y = 147.0$ per dare respiro visivo al vertice del vettore.

- **MEDIA** | `varianti-spazio-scuro-1280.png` (e chiaro) | **Mancanza di affordance di scroll in Algebra 3D e disallineamento visivo con il canvas** (pannello `.alg-pane`, lista `.alg-list`, righe 509–512): il badge di testata dichiara `Algebra 3D · 9`, ma a 1280 px sono visibili solo 6 card ($z, P, \pi, \vec{n}, \sigma, c_k$); le restanti 3 entità (retta $L$, punti $Q_1, Q_2$ e la sella $O$, pur disegnati ed etichettati sul canvas 3D) sono nascoste sotto lo scroll. Poiché il pulsante `+ Aggiungi…` è fissato sticky in basso e non vi è alcuna scrollbar visibile né sfumatura di fade in fondo all'elenco, la vista sembra terminare arbitrariamente al sesto elemento.  
  *Correzione concreta*: abilitare una scrollbar sottile permanente o semi-trasparente su `.alg-list` (`scrollbar-width: thin; scrollbar-color: var(--line2) transparent;`), oppure dimensionare l'altezza utile o applicare un gradiente di maschera/ombra inferiore su `.alg-list` (`box-shadow: inset 0 -10px 8px -8px rgba(0,0,0,0.3)`) in modo che la settima riga risulti parzialmente tagliata a metà, comunicando inequivocabilmente che la lista continua verso il basso.

- **MEDIA** | `varianti-spazio-menu-scuro-1280.png` | **Icona $\Sigma$ fuorviante per l'operatore Gradiente $\nabla f$** (menu a tendina `#fam-tan`, riga 505): per la terza voce `Gradiente ∇f` (sottotitolo *Vettore ∇f(x₀, y₀) sul piano xy*) è stata mantenuta l'icona `i-sigma` ($\Sigma$). Nella didattica universitaria di Analisi 2 e Fisica, $\Sigma$ rappresenta esclusivamente la sommatoria discreta, mentre il gradiente è un operatore differenziale vettoriale rappresentato da nabla ($\nabla$). L'icona $\Sigma$ produce uno spaesamento semantico immediato.  
  *Correzione concreta*: sostituire `#i-sigma` con un glifo vettoriale o con un SVG inline $16\times 16$ raffigurante il triangolo $\nabla$ a vertice inferiore coerente con il testo: `<svg class="i" viewBox="0 0 16 16" aria-hidden="true"><polygon points="3,4 13,4 8,13" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/></svg>`, oppure con l'icona Lucide `i-compass` o `i-arrow-up-right`.

---

### I 3 interventi che cambiano di più
1. **Riorganizzazione geometrica delle quote vettoriali nella simulazione**: spostare $v_x$ all'esterno superiore del triangolo e introdurre la quota $v_y$ a lato elimina l'attrito visivo a ridosso del corpo mobile e rende il diagramma di Fisica 1 impeccabile dal punto di vista didattico.
2. **Affordance di scorrimento nel pannello Algebra 3D**: rendere esplicita la continuità della lista (scrollbar discreta o troncamento parziale visibile) riconnette immediatamente il conteggio del badge `9` e gli elementi disegnati sul 3D ($Q_1, Q_2, O$) con la lista algebrica.
3. **Sostituzione dell'icona del Gradiente**: adottare il simbolo $\nabla$ elimina una dissonanza concettuale grave per un software destinato allo studio universitario STEM.

---

### Ciò che funziona già e va preservato
- **Resa e leggibilità della superficie 3D**: l'opacità al $78\%$, il bordo poligonale tenue e la colorazione per quota rendono la sella iperbolica nitida sia nel tema chiaro che nello scuro, senza ricorrere a gradienti radiali o blur non gestibili da GPUI.
- **Robustezza del layout a 760 px**: la barra compatta con toggle `◧`, il cassetto laterale sovrapposto e il selettore segmentato nel dock (`Posizione`, `Velocità`, `Affiancati`) offrono un'usabilità completa e nativa anche a larghezze ridotte senza perdita di funzionalità.
- **Precisione matematica e fisica**: corrispondenza esatta al millimetro tra equazioni, punti notevoli, piano tangente $\pi$, vettore normale $\vec{n}$, tempi e gittate ($14,46\text{ m}$, $4,31\text{ m}$, $1,87\text{ s}$), con grafici sincronizzati al tempo corrente $t = 1,20\text{ s}$ e uso impeccabile del meno tipografico `−` (U+2212).

## Tavola tastiera

# Revisione UI/UX di Secondo Giro: Tavola `tastiera.html` (Athena)

Revisione condotta sulle nuove catture generate dopo l'applicazione delle modifiche documentate in `docs/mockup/athena-grafici/REVISIONE-tastiera.md`.

Allegati esaminati:
- [tastiera-composer-scuro-1280.png](docs/mockup/athena-grafici/catture/tastiera-composer-scuro-1280.png)
- [tastiera-banco-chiaro-1280.png](docs/mockup/athena-grafici/catture/tastiera-banco-chiaro-1280.png)
- [tastiera-area-scuro-1280.png](docs/mockup/athena-grafici/catture/tastiera-area-scuro-1280.png)
- [tastiera-banco-scuro-760.png](docs/mockup/athena-grafici/catture/tastiera-banco-scuro-760.png)

---

## 1. Verifica dell'avvenuta risoluzione dei punti precedenti

### Punti ALTA del primo giro
1. **Punto 1 (Operatori di confronto spariti a 760 px)**: **Risolto**. In [tastiera-banco-scuro-760.png](docs/mockup/athena-grafici/catture/tastiera-banco-scuro-760.png), il Pad B mantiene la griglia a 2 colonne con passo compatto; gli operatori `<`, `>`, `≤`, `≥` sono immediatamente visibili e utilizzabili a riposo nella scheda base `123`.
2. **Punto 2 (Banco senza barra v2 né «Esegui»)**: **Risolto**. In [tastiera-banco-chiaro-1280.png](docs/mockup/athena-grafici/catture/tastiera-banco-chiaro-1280.png) e [tastiera-banco-scuro-760.png](docs/mockup/athena-grafici/catture/tastiera-banco-scuro-760.png), la barra superiore `.wbar` alta `56px` è ripristinata con il pulsante freccia indietro, il tile `[Σ]`, il titolo con badge pillola `Algebra`, la guida `?`, le impostazioni e la CTA primaria `[Esegui Ctrl ↵]`.
3. **Punto 3 (Limite superiore dell'integrale tagliato nel Composer)**: **Risolto**. In [tastiera-composer-scuro-1280.png](docs/mockup/athena-grafici/catture/tastiera-composer-scuro-1280.png), l'integrale $\int_0^1 \frac{x^2}{x^2+1}\,dx$ è composto correttamente senza alcun clipping: l'estremo superiore `1` e quello inferiore `0` hanno aria sufficiente e il vinculum della frazione non tocca il segno di integrale.
4. **Punto 4 (Tasto «apice e pedice» duplicato)**: **Risolto**. In [tastiera-composer-scuro-1280.png](docs/mockup/athena-grafici/catture/tastiera-composer-scuro-1280.png) (scheda `∫ Σ`, riga 4, tasto 3), il markup `.m-scripts` mostra chiaramente la variabile $x$ con entrambi i segnaposto tratteggiati impilati contemporaneamente ($x_\square^\square$).
5. **Punto 5 (Card Soluzione occlusa dal dock a 760 px)**: **Risolto**. In [tastiera-banco-scuro-760.png](docs/mockup/athena-grafici/catture/tastiera-banco-scuro-760.png), grazie all'accorpamento su una riga dei campi `Variabile` e `Intervallo del grafico` e all'occultamento dei testi secondari di suggerimento, la card `Soluzione` ($x < -2 \lor x > 2$) resta interamente visibile al di sopra del dock della tastiera.

### Punti MEDIA del primo giro
- **Punto 6 (Controlli vista nella barra Area a 1280 px)**: **Risolto**. In [tastiera-area-scuro-1280.png](docs/mockup/athena-grafici/catture/tastiera-area-scuro-1280.png), i controlli `Griglia [#]`, `Assi [十]`, `Scala 1:1`, `Adatta [⊡]`, `Annulla/Ripeti` e il pulsante `Esporta` sono esposti direttamente nella barra strumenti senza finire nel menu `⋯`.
- **Punto 7 (Algebra senza «+» e falso stato di validità)**: **Risolto**. In [tastiera-area-scuro-1280.png](docs/mockup/athena-grafici/catture/tastiera-area-scuro-1280.png), l'header dispone del tasto `+`, in fondo alla lista è presente il blocco tratteggiato `+ Aggiungi un oggetto`, e la riga attiva 5 con argomento vuoto mostra il badge di stato neutro `Campo 2/2` invece della spunta verde.
- **Punto 8 (Disallineamento orizzontale chat / composer / dock)**: **Risolto**. In [tastiera-composer-scuro-1280.png](docs/mockup/athena-grafici/catture/tastiera-composer-scuro-1280.png), il blocco della domanda, il campo Composer e il dock della tastiera sono ancorati alla colonna centrale da `max-width: 720px` con bordi allineati al pixel.
- **Punto 9 (Template matrice e vettore illeggibili sui tasti)**: **Risolto**. In [tastiera-composer-scuro-1280.png](docs/mockup/athena-grafici/catture/tastiera-composer-scuro-1280.png), le matrici $2\times 2$, $3\times 3$ e i vettori colonna usano micro-punti pieni da `4×4px` nitidi e privi di artefatti.
- **Punto 10 (Anteprima d'errore tronca)**: **Risolto**. La formula nel banner `.mkb-prev.bad` mantiene l'espressione completa evidenziando in colore d'errore (`--err`) esclusivamente il segnaposto mancante.
- **Punto 11 (Freccia «›» isolata a 1280 px)**: **Risolto**. Nascosta a 1280 px in [tastiera-composer-scuro-1280.png](docs/mockup/athena-grafici/catture/tastiera-composer-scuro-1280.png) e [tastiera-banco-chiaro-1280.png](docs/mockup/athena-grafici/catture/tastiera-banco-chiaro-1280.png); mantenuta solo sotto i 720 px dove le schede necessitano di scorrimento.

---

## 2. Esito della verifica di Secondo Giro

NESSUN ALTA

Non vi sono punti di gravità ALTA né punti di gravità MEDIA ancora aperti. Tutti i blocchi funzionali, i difetti di occlusione viewport e i problemi di rendering matematico riscontrati nel primo giro risultano pienamente corretti sulle nuove tavole.

---

## 3. Rifinitura di dettaglio (Gravità BASSA, non bloccante per l'approvazione)

- **Gravità BASSA** | [tastiera-banco-chiaro-1280.png](docs/mockup/athena-grafici/catture/tastiera-banco-chiaro-1280.png) e [tastiera-banco-scuro-760.png](docs/mockup/athena-grafici/catture/tastiera-banco-scuro-760.png) nella card `Soluzione`:
  * *Problema osservato*: La disgiunzione $x < -2 \lor x > 2$ adotta il glifo unicode `∨` (`U+2228`), ma con la metrica del font sans-serif UI esso risulta visivamente molto simile alla lettera corsiva alfabetica $v$, potendo generare una momentanea ambiguità di lettura per lo studente.
  * *Correzione concreta*: In fase di porting Rust/GPUI, renderizzare l'operatore logico tramite il renderer matematico con spaziatura contestuale `margin: 0 6px` e glifo matematico dedicato a tratto sottile, oppure separare formalmente le due disuguaglianze con spaziatura aumentata o congiunzione testuale accademica (*«oppure»* / *«o»*).

---

## 4. I 3 interventi che cambiano di più

1. **La tenuta ergonomica e responsive a 760 px ([tastiera-banco-scuro-760.png](docs/mockup/athena-grafici/catture/tastiera-banco-scuro-760.png))**: Il mantenimento del Pad B a due colonne garantisce che i tasti relazionali `< > ≤ ≥` non scompaiano mai durante la risoluzione di disequazioni, mentre l'affiancamento compatto dei campi `Variabile` e `Intervallo` lascia la card `Soluzione` completamente in vista sopra il dock, senza costringere lo studente a chiudere la tastiera per verificare il risultato.
2. **Il ripristino del guscio Workbench v2 ([tastiera-banco-chiaro-1280.png](docs/mockup/athena-grafici/catture/tastiera-banco-chiaro-1280.png))**: La reintegrazione della barra superiore `.wbar` con pulsante indietro, tile colorato, guida, impostazioni e CTA primaria `[Esegui Ctrl ↵]` ristabilisce la piena coerenza sistemica con `banco.html` e con le regole architetturali di Athena.
3. **Il rigore tipografico e l'allineamento geometrico ([tastiera-composer-scuro-1280.png](docs/mockup/athena-grafici/catture/tastiera-composer-scuro-1280.png))**: L'eliminazione del clipping sugli integrali definiti, la larghezza unificata a 720 px (chat, composer e tastiera perfettamente in asse) e la corretta differenziazione dei template matematici eliminano qualsiasi senso di imperfezione, offrendo la sensazione di un editor matematico professionale.

---

## 5. Ciò che funziona già e va preservato con cura

- **Stratificazione superficiale pura conforme a GPUI**: La resa visiva dei tasti (`--raised` per variabili e cifre numeriche, `--surface` per gli operatori, `--accent` per l'azione primaria `Invio` con luminescenza `--sh-glow`) restituisce un'eccellente tattilità e gerarchia visiva senza ricorrere a filtri di sfocatura o gradienti radiali incompatibili con GPUI su Linux.
- **Profilazione contestuale per campo e riscontro sintattico**: La gestione dei profili («motore» per i campi calcolati con disabilitazione automatica dei simboli non gestiti dal parser, «DSL cmd» con i comandi reali di `aliases.rs` per l'area grafica) e il banner con anteprima tipografica e spunta verde di convalida guidano lo studente prevenendo errori di sintassi prima ancora dell'invio.
- **Esattezza analitica dei dati matematici**: Tutti i valori e le formule visualizzati tra i vari mockup (integrale definito fra 0 e 1, soluzione della disequazione quadratica, studio della cubica $f(x)=x^3-3x$ con retta tangente $y=9x-16$ nel punto $A(2,2)$, estremi e flesso) quadrano analiticamente senza discrepanze, conferendo piena autorevolezza didattica all'interfaccia.
