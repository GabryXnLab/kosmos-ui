# Revisione agy di albero.html (VA-05) — tre giri, gemini-3.8-flash-high

Esito finale: nessuna ALTA (giro 3). Giro 1: 4 ALTA (760 corsia nascosta, dettaglio irraggiungibile a 760, errore che mostrava valori, «Non ancora» senza tabella) tutte corrette. Giro 2: 2 ALTA nuove a 760 (azioni del cassetto sotto la piega, dock che copriva la domanda) corrette. Scartati con motivo: avviso «chiedere vale come aiuto» meno severo (regola di prodotto, README §5), popover di salvataggio sul testo (ancorato al pulsante, voluto), nomi a 22 caratteri (nome intero in dettaglio e menu). MEDIA residue del giro 3 non applicate: navigazione del vault temporaneo a 760, indicatore di corsia durante lo scorrimento.

---
## Giro 3
# Revisione UI/UX — Giro 3 (Ultimo) — Tavola «Albero delle conoscenze» (VA-05)

## Esito Generale e Verdetto sulle Criticità ALTE

> [!IMPORTANT]
> **Esito: NESSUNA GRAVITÀ ALTA RIMASTA.**
> Tutti i problemi bloccanti di flusso, usabilità e integrità dei dati segnalati nei giri precedenti sono stati risolti con successo. L'interfaccia ha raggiunto la maturità richiesta per l'implementazione in GPUI nativo: è solida, accessibile sia a 1440 px che a 760 px, coerente con il linguaggio v2 e rigorosa nella separazione tra modello formale e interfaccia utente.

Le soluzioni adottate in questo giro funzionano in modo eccellente:
1. **Azioni sticky a 760 px (`albero-dettaglio-scuro-760.png`)**: La CTA primaria `Verifica conoscenza` è ora permanentemente ancorata in fondo al cassetto con stacco d'ombra (`box-shadow: 0 -8px 16px -10px #0006`). L'azione non scivola più sotto la piega;
2. **Dock inferiore al 38% durante la verifica (`albero-verifica-dock-scuro-760.png`)**: La riconfigurazione da cassetto laterale a pannello inferiore a 760 px risolve completamente l'occlusione: la domanda d'esame, i parametri fisici e il campo di risposta principale rimangono visibili e leggibili al 100% sopra la chat del tutor;
3. **Confronto B1 vs B2 affiancato e compatto (`albero-opzioni-b-scuro-760.png`)**: La griglia `1fr 1fr` a 760 px permette di confrontare a colpo d'occhio entrambi gli esiti, entrambi i criteri e le due anteprime grafiche degli anelli senza alcun troncamento;
4. **Aloni vettoriali (`paint-order: stroke`)**: Gli archi non intersecano più i caratteri tipografici; i testi mantengono una leggibilità impeccabile sia sul tema scuro che su quello chiaro;
5. **Riconciliazione matematica in «Non ancora»**: Il rapporto `3,9 / 7 = 0,56` con credito D5 a `0,2` è ora matematicamente trasparente e privo di incongruenze.

Di seguito vengono riportati unicamente i dettagli di rifinitura **Media** e **Bassa** rimasti per la fase di chiusura del mockup.

---

## 1. Problemi di Gravità MEDIA (Ergonomia e navigazione secondaria a 760 px)

### 1. [MEDIA] Assenza di navigazione tra i 7 oggetti del Vault Temporaneo a 760 px
* **Dove**: `catture/albero-temporaneo-scuro-760.png` | `gen/albero-stile.css:345` (`.p-tree { display: none }`).
* **Problema osservato**: A larghezza compatta (760 px), la colonna di sinistra `.p-tree` viene nascosta per dare spazio alla lettura della nota. Tuttavia, non è stato predisposto alcun controllo alternativo (come un selettore a tendina o un pulsante per aprire l'elenco come cassetto temporaneo). Lo studente a 760 px può leggere solo la nota attiva (*Oscillatore armonico da zero*), ma non ha modo di selezionare e consultare gli altri 6 oggetti validati del pacchetto (le equazioni di *Legge oraria*, il grafico di *Posizione nel tempo*, il *Formulario*, gli *Esercizi*, l'indice).
* **Correzione concreta**:
  Nella barra `.tmpbar`, visibile solo a $\le 900\text{ px}$, inserire un pulsante per aprire l'albero del pacchetto come popover o cassetto:
  ```html
  <button class="btn sm dr-btn" id="pkg-tree-btn" aria-label="Elenco oggetti del pacchetto">
    <svg class="i"><use href="#i-folder"/></svg><span>Oggetti (7) ▾</span>
  </button>
  ```
  Al tocco, apre `.p-tree` in sovrimpressione assoluta con `z-index: 20` e pulsante di chiusura rapido.

---

### 2. [MEDIA] Feedback visivo della corsia attiva a 760 px durante lo scorrimento
* **Dove**: `catture/albero-pieno-scuro-760.png` | `gen/albero.js:98` e `gen/albero-stile.css:357`.
* **Problema osservato**: Accettata la scelta architetturale del pan orizzontale a scala piena con parole troncate sul bordo sinistro, manca un chiaro feedback di stato sui controlli: sia la chip `Analisi 1` sia `Fisica 1` mantengono contemporaneamente lo stato `aria-pressed="true"`. Cliccando su una di esse la vista scorre correttamente a coordinate `0` o `0.47`, ma le chip rimangono esteticamente identiche. L'utente non ha una conferma visiva immediata di quale corsia disciplinare sia attualmente al centro dello schermo.
* **Correzione concreta**:
  1. A $\le 900\text{ px}$, quando si clicca `Analisi 1` o `Fisica 1`, assegnare la classe attiva `.sel-lane` (bordo `--accent` e fondo `--accent-soft`) alla materia inquadrata, spegnendo l'altra;
  2. Aggiungere una leggera sfumatura sul bordo sinistro del contenitore `.cv` (`box-shadow: inset 16px 0 16px -12px rgba(0,0,0,0.6)`) per far percepire visivamente che la tela prosegue a sinistra.

---

## 2. Problemi di Gravità BASSA (Micro-interazioni e rifiniture di layout)

### 3. [BASSA] Affordance di scorrimento nella card della verifica a 760 px con dock aperto
* **Dove**: `catture/albero-verifica-dock-scuro-760.png` | `gen/albero-stile.css:374`.
* **Problema osservato**: Nel layout diviso (62% domanda in alto, 38% dock in basso), la card della domanda mostra perfettamente titolo, testo del quesito e il campo `Risultato`. Tuttavia, il campo facoltativo `Svolgimento` e i tasti `Salta` / `Conferma risposta` rimangono appena sotto il bordo inferiore del foglio superiore. Sebbene l'area sia scrollabile, in assenza di un pollice della scrollbar visibile un utente distratto potrebbe chiedersi dove sia finito il tasto di conferma.
* **Correzione concreta**:
  Imporre uno stile visibile per la scrollbar interna di `.sheet > .card` a 760 px:
  ```css
  @media (max-width: 900px) {
    .sheet > .card {
      scrollbar-width: thin;
      scrollbar-color: var(--line2) transparent;
    }
  }
  ```

---

### 4. [BASSA] Lunghezza del testo di fonte nel menu contestuale
* **Dove**: `catture/albero-menu-scuro-1440.png` | `gen/albero-sorgente.html:60`.
* **Problema osservato**: Alla voce `Apri le fonti`, il metadato `Mazzoldi cap. 9` è allineato a destra tramite `.why`. Se il titolo di un capitolo o di una fonte dovesse risultare più lungo (es. *«Mazzoldi, Nigro, Voci §8.3»*), rischierebbe di collidere con l'etichetta del menu.
* **Correzione concreta**: In `gen/albero-stile.css:138`, aggiungere `max-width: 120px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;` alla classe `.cmenu .mi .why`.

---

## I 3 interventi che cambiano di più (Rifiniture finali raccomandate)

1. **Aggiunta del selettore a tendina per gli oggetti del Vault a 760 px (Punto 1)**: Rende il Vault temporaneo pienamente navigabile e consultabile anche da mobile, evitando che lo studente rimanga confinato alla sola prima nota;
2. **Evidenziazione della materia attiva a 760 px (Punto 2)**: Fornisce un feedback immediato su quale corsia (Analisi 1 vs Fisica 1) è attualmente inquadrata nella vista orizzontale;
3. **Scrollbar visibile nella scheda di verifica su schermi compatti (Punto 3)**: Elimina ogni dubbio su dove si trovino il pulsante `Conferma risposta` e lo svolgimento quando la chat dell'assistente è aperta.

---

## Ciò che funziona già e va preservato

- **La nuova ergonomia a 760 px**: La combinazione tra cassetto laterale con azioni sticky per il dettaglio e pannello inferiore al 38% per l'assistente durante la verifica è una soluzione UI da manuale: rispetta i vincoli di spazio senza sacrificare la leggibilità dei contenuti accademici;
- **Il confronto B1 vs B2 compatto**: Mostrare le due politiche del verdetto appaiate con i mini-anelli SVG e i criteri essenziali permette al proprietario di valutare la decisione di prodotto in modo immediato sia a 1440 px che a 760 px;
- **La pulizia tipografica del grafo con aloni vettoriali**: L'alone scuro/chiaro sotto i testi dei nodi ha rimosso qualsiasi sensazione di disordine tra archi e caratteri, garantendo la leggibilità di cifre e date anche nei nodi più densi;
- **La coerenza metrologica del Verdetto**: La precisione dei calcoli (`3,9 / 7 = 0,56` e `6,2 / 7 = 0,89`), la trasparenza tra valutazione CAS e semantica, e l'integrità del modello bayesiano (nessun valore mostrato in caso di errore) rendono Athena uno strumento professionale e credibile per uno studente d'Ingegneria.

---
## Giro 2
# Revisione UI/UX — Giro 2 — Tavola «Albero delle conoscenze» (VA-05)

Ottimo lavoro sul consolidamento: i progressi rispetto al primo giro sono evidenti e sostanziali. In particolare:
- La neutralizzazione dei punteggi nello stato di errore del database (`—`, `stato non letto`) è ora coerente e rigorosa;
- Il verdetto **«Non ancora»** con la tabella completa delle risposte e gli evidenziatori rossi (`bad`) trasforma il fallimento in uno strumento diagnostico chiaro per lo studente;
- La disabilitazione di *Spiegamelo* a motore spento e la pulizia dello stato vuoto di *Geometria* (privo di obiettivi e strati residui) risolvono i disallineamenti logici;
- L'ancoraggio a sinistra del menu contestuale libera completamente il nodo *Oscillatore armonico*.

Rimangono tuttavia alcuni problemi non ancora toccati dal primo giro, a cui si aggiungono due criticità **nuove e bloccanti** emerse con l'introduzione del cassetto e del dock a 760 px.

Di seguito l'elenco dei soli problemi rimasti o nuovi, ordinati per gravità e impatto sull'utente reale.

---

## 1. Problemi di Gravità ALTA (Blocchi di flusso e usabilità a 760 px)

### 1. [NUOVO · ALTA] Cassetto «Dettaglio» a 760 px: Le azioni primarie (Verifica, Spiegamelo, Esercizi) sono finite sotto la piega e invisibili
* **Dove**: `catture/albero-dettaglio-scuro-760.png` | `gen/albero-stile.css:339` e `gen/albero-sorgente.html:87`.
* **Problema osservato**: Aprendo il cassetto `.det` a 760 px (tramite il nuovo tasto `Dettaglio` o cliccando su un nodo), l'altezza complessiva del contenuto (testata con padronanza, prerequisiti, concetti sbloccati, riquadri vault, cronologia verifiche) supera i 620 px. Di conseguenza, il blocco finale `.dact` contenente la **CTA primaria «Verifica conoscenza»**, «Spiegamelo» ed «Esercizi» è completamente spinto fuori dal fondo dello schermo. Lo studente che apre il cassetto vede un muro di dati statici ma non vede il pulsante per avviare la verifica, né ha indizi visivi che il cassetto scorra.
* **Correzione concreta**:
  1. Rendere il blocco azioni `.dact` **appiccicato al fondo del cassetto** (sticky footer) in modo che i pulsanti d'azione siano permanentemente visibili:
     ```css
     @media (max-width: 900px) {
       .det .ds:last-child {
         position: sticky;
         bottom: 0;
         background: var(--card-bg);
         border-top: 1px solid var(--line2);
         box-shadow: 0 -8px 16px -4px #00000040;
         padding: 10px 14px;
         z-index: 3;
       }
     }
     ```
  2. In alternativa, collocare il pulsante principale `Verifica conoscenza` subito sotto la riga della padronanza stimata (`.mrow`), prima della lista dei prerequisiti.

---

### 2. [NUOVO · ALTA] Verifica a 760 px: L'apertura del dock Assistente copre e rende illeggibile la domanda della verifica
* **Dove**: `catture/albero-verifica-dock-scuro-760.png` | `gen/albero-stile.css:342`.
* **Problema osservato**: A 760 px, se lo studente apre l'assistente durante la verifica (Ctrl+J o icona in alto), il dock `.dock` si apre in sovrimpressione assoluta da destra con larghezza `min(344px, 92%)` e `z-index: 30`. Poiché la modale della verifica `.sheet > .card` rimane sotto, il dock copre più del 60% del foglio: il testo del quesito matematico (*«Una cassa di 12 kg è tirata su un pavime…»*), i campi di risposta e i tasti di conferma risultano tranciati. Lo studente non può rileggere il problema per cui sta chiedendo spiegazioni al tutor.
* **Correzione concreta**:
  A larghezza $\le 900\text{ px}$, quando il dock dell'assistente è attivo contemporaneamente a un foglio modale (`.sheet` visibile):
  1. Il dock deve presentarsi come un **pannello inferiore a scorrimento (bottom drawer)** alto `50%` dello schermo (`bottom: 0; top: auto; width: 100%; border-top: 1px solid var(--line); border-left: 0;`), lasciando visibile la metà superiore con il testo della domanda;
  2. Oppure, se si mantiene il dock laterale, la card della verifica `.sheet` deve comprimersi a sinistra (`width: calc(100% - 344px)`), oppure il dock deve offrire una linguetta/tasto rapido «Vedi domanda» che nasconde temporaneamente la chat senza resettarla.

---

## 2. Problemi di Gravità MEDIA (Ergonomia, layout e leggibilità del grafo)

### 3. [RIMASTO · MEDIA] Confronto B1 vs B2 a 760 px: L'Opzione B2 è ancora parzialmente tagliata fuori dal bordo inferiore
* **Dove**: `catture/albero-opzioni-b-scuro-760.png` | `gen/albero-stile.css:359`.
* **Problema osservato**: Con l'aggiunta di `.opt { padding: 10px; gap: 8px }` e `.opt .ob { display: none }` il blocco si è accorciato, ma l'Opzione B2 **rimane comunque tagliata**: in fondo si leggono solo l'intestazione e il primo criterio (`Risposte, credito, motore 0,89`), mentre il secondo criterio (`Stato del modello`) e l'anteprima visiva del nodo verde con sigillo finiscono sotto la piega della modale. Il proprietario non riesce a confrontare i due esiti grafici fianco a fianco.
* **Correzione concreta**:
  A $\le 900\text{ px}$, trasformare il confronto B1/B2 in una **vista a schede (tab)**:
  1. Inserire sopra `.optwrap` un segmented control: `[B1 · Resta quasi (Consigliata)] [B2 · Superato d'ufficio]`;
  2. Mostrare una sola opzione alla volta a piena altezza (`.opt:not(.active) { display: none }`). In questo modo, l'opzione selezionata mostra tutti i dettagli (inclusa la spiegazione `.ob` e il mini-nodo SVG) senza richiedere alcuno scrolling verticale.

---

### 4. [NUOVO/RIMASTO · MEDIA] Scorrimento orizzontale a 760 px: Nomi tranciati sul bordo sinistro e assenza di indicatore di corsia attiva
* **Dove**: `catture/albero-pieno-scuro-760.png` | `gen/albero.js:96-98` e `gen/albero-stile.css:357-358`.
* **Problema osservato**: 
  1. All'avvio a 760 px la tela parte posizionata al 47% (`scrollWidth * 0.47`). Sul margine sinistro dello schermo compaiono parole mozzate a metà (`cessioni`, `ti · verificato il 21 ott`, `grale definito`, `Teorema fondamentale`), dando l'impressione di un difetto di rendering anziché di una vista scorrevole;
  2. Non c'è alcun indicatore di sfumatura/ombra o barra di scorrimento visibile che inviti al pan orizzontale;
  3. Nella barra superiore, sia `Analisi 1` sia `Fisica 1` hanno lo stato `aria-pressed="true"`. Quando l'utente clicca una chip per spostare la vista (`scr.scrollLeft = 0` vs `0.47`), la chip non cambia stato: lo studente non sa quale delle due materie stia guardando al centro dello schermo.
* **Correzione concreta**:
  1. Aggiungere una sfumatura di bordo interna su `.cv` a 760 px per segnalare che la tela continua a sinistra:
     ```css
     @media (max-width: 900px) {
       .cv::before {
         content: "";
         position: absolute;
         left: 0; top: 0; bottom: 0; width: 24px;
         background: linear-gradient(90deg, var(--desk), transparent);
         pointer-events: none;
         z-index: 4;
       }
     }
     ```
  2. Nello script `albero.js`, quando si clicca una chip materia a 760 px, aggiornare la classe `.sel` o l'attributo `aria-current="true"` sulla chip cliccata e spegnere l'altra, così da evidenziare la corsia attualmente a fuoco.

---

### 5. [RIMASTO · MEDIA] Troncamento aggressivo dei nomi dei concetti a 22 caratteri
* **Dove**: `catture/albero-pieno-scuro-1440.png`, `albero-pieno-chiaro-1440.png` | `gen/albero_gen.py:136`.
* **Problema osservato**: `albero_gen.py` non è stato modificato in questo giro, quindi persiste il taglio forzato dei termini:
  - *«Teoremi di Rolle e La…»* (manca Lagrange)
  - *«EDO lineari del 2° or…»* (manca ordine)
  - *«Forze: peso, attrito,…»* (manca molla)
  - *«Conservazione dell'en…»* (manca energia)
  - *«Quantità di moto e ur…»* (manca urti)
* **Correzione concreta**:
  In `gen/albero_gen.py:136`, modificare la condizione portando il limite a **28 caratteri**:
  ```python
  lab = nome if len(nome) <= 28 else nome[:27] + "…"
  ```
  Le corsie hanno spazio orizzontale sufficiente: tutte le etichette sopra citate entreranno per intero.

---

### 6. [RIMASTO · MEDIA] Gli archi del grafo tagliano il testo dei nodi senza alone di stacco
* **Dove**: `catture/albero-pieno-scuro-1440.png`, `albero-pieno-chiaro-1440.png` | `gen/albero-stile.css:63-65`.
* **Problema osservato**: Non è ancora stata inserita la mascheratura del testo: le linee curve degli archi (`path.e`) intersecano direttamente le lettere di *Teorema fondamentale*, *Polinomio di Taylor* e i numeri di *Derivata 0,89*, provocando rumore visivo (particolarmente fastidioso sul tema chiaro).
* **Correzione concreta**:
  In `gen/albero-stile.css`, riga 63, aggiungere l'alone vettoriale SVG con il colore della tela `--desk`:
  ```css
  svg.tree text.lb, svg.tree text.lb2 {
    paint-order: stroke fill;
    stroke: var(--desk);
    stroke-width: 4px;
    stroke-linejoin: round;
  }
  ```

---

## 3. Problemi di Gravità BASSA (Rifiniture matematiche, contatori e tipografia)

### 7. [RIMASTO · BASSA] Discrepanza aritmetica apparente tra il voto alla domanda 5 (`0,2`) e il credito totale (`4,0 / 7`)
* **Dove**: `catture/albero-non-ancora-scuro-1440.png` | `gen/albero.js:45`.
* **Problema osservato**: Nella nuova tabella di «Non ancora», le righe riportano: Domanda 1 = `1,0` (peso 1), D2 = `1,0` (peso 1), D3 = `0,0` (peso 1,5), D4 = `1,0` (peso 1,5), D5 = `0,2` (peso 2).
  Se uno studente somma i crediti pesati ottiene: $1{,}0 + 1{,}0 + 0{,}0 + 1{,}5 + (0{,}2 \times 2) = 3{,}9$. Sotto la tabella, la nota indica invece: `Credito pesato 4,0 / 7 = 0,58`. La discrepanza nasce dal fatto che il credito grezzo di D5 era `0,25` ($0{,}25 \times 2 = 0{,}5 \implies \text{totale } 4{,}0$), ma è stato formattato con una sola cifra decimale troncata a `0,2`.
* **Correzione concreta**:
  In `gen/albero.js:45`, formattare il credito di D5 con due cifre decimali: `<span class="bad">0,25</span>`. In questo modo la somma visibile torna esattamente: $1{,}0 + 1{,}0 + 0{,}0 + 1{,}5 + 0{,}5 = 4{,}0$.

---

### 8. [RIMASTO · BASSA] Contatore errato «Sblocca 5» a fronte di 4 concetti elencati
* **Dove**: `catture/albero-pieno-scuro-1440.png`, `albero-dettaglio-scuro-760.png` | `gen/albero-sorgente.html:84`.
* **Problema osservato**: L'intestazione recita `<h5>Sblocca<span>5</span></h5>`, ma i concetti sottostanti sono 4 (*Piano inclinato*, *Lavoro ed energia cinetica*, *Oscillatore armonico*, *Statica*).
* **Correzione concreta**: Correggere l'HTML in `<h5>Sblocca<span>4</span></h5>`.

---

### 9. [RIMASTO · BASSA] Capsula «OBIETTIVO · 12 GEN» con corpo tipografico microscopico
* **Dove**: `catture/albero-pieno-scuro-1440.png` | `gen/albero-stile.css:61` e `gen/albero_gen.py:125`.
* **Problema osservato**: Il testo usa `font: 700 9.5px/1 var(--mono)`. Risulta troppo compresso e poco leggibile rispetto alla densità circostante.
* **Correzione concreta**: Portare l'altezza della pillola a `18px`, `rx="9"`, e il font a `700 11px/1 var(--mono)`.

---

## I 3 interventi che cambiano di più

1. **Rendere sticky le azioni primarie nel cassetto a 760 px (Punto 1)**: Assicura che chiunque apra il cassetto su schermi compatti veda subito il pulsante blu per avviare la verifica o chiedere spiegazioni, senza che l'azione chiave rimanga nascosta sotto la piega.
2. **Gestione del dock durante la verifica a 760 px (Punto 2)**: Evita che l'apertura della chat copra la domanda del test a cui lo studente sta cercando di rispondere.
3. **Elevare il troncamento delle etichette a 28 caratteri e inserire l'alone di stacco sugli archi (Punti 5 e 6)**: Due interventi di pochissime righe di codice che rimuovono istantaneamente l'effetto «prototipo grezzo» dal grafo SVG sia in tema chiaro che in tema scuro.

---

## Ciò che funziona già e va preservato

- **La tabella delle risposte in «Non ancora»**: La presenza della tabella con i crediti persi evidenziati in rosso (`0,0` e `0,25`) accanto al suggerimento didattico (`.mdl`) rende il feedback metrologicamente inattaccabile e pedagogicamente prezioso.
- **La neutralizzazione dello stato di errore del database**: La sostituzione di tutti i valori dei prerequisiti con `—` e l'etichetta `STATO NON LETTO` applica fedelmente la regola di prodotto «un errore non vale zero né una stima parziale».
- **La pulizia dello stato vuoto di Geometria**: La rimozione del selettore obiettivo e degli strati di padronanza quando non esiste un albero attivo restituisce una schermata pulita e focalizzata sull'azione di importazione delle fonti.
- **La nuova visibilità della fascia d'incertezza in chiaro**: Il contrasto della deviazione standard con il filetto scuro interno nella barra di padronanza è ora nitido e rispetta gli standard WCAG.

---
## Giro 1
# Revisione UI/UX — Tavola «Albero delle conoscenze» (VA-05)

Ho esaminato le 18 catture della tavola (`albero-*.png`), confrontandole con il codice sorgente del generatore (`gen/albero_gen.py`), i fogli di stile (`gen/albero-stile.css`, `albero-base.css`), la logica interattiva (`gen/albero.js`) e il documento di piano estetico.

La tavola possiede una solidità architetturale notevole: la separazione semantica tra **Padronanza** (anello interno), **Frontiera** (doppio anello blu `--accent`) e **Cammino** (medaglie numerate oro `--gold` e dorsale) funziona e rispetta i vincoli di rendering di GPUI (niente blur o gradienti radiali, superfici stratificate, contrasti WCAG elevati).

Tuttavia, emergono difetti critici di usabilità e coerenza — in particolare nella vista compatta a 760 px, nella gestione dello stato di errore, e nell'omissione di dati pedagogici fondamentali nel verdetto di mancato superamento.

Di seguito l'elenco ordinato per gravità e impatto sull'utente.

---

## 1. Problemi di Gravità ALTA (Blocchi, rotture, disallineamenti di stato o perdita di dati)

### 1. [ALTA] Vista 760 px: Corsia «Analisi 1» tagliata fuori dalla vista e irraggiungibile
* **Dove**: `catture/albero-pieno-scuro-760.png` | `gen/albero_gen.py:146` (`vbm`) e `gen/albero.js:94` (`fit()`).
* **Problema osservato**: A larghezza $\le 900\text{ px}$, la funzione `fit()` imposta il `viewBox` dell'SVG su `vbm`, calcolato come `655 {min(py)-60} 615 {max(py)-min(py)+130}`. Questo restringe l'inquadratura esclusivamente a coordinate $x \ge 655\text{ px}$ (la corsia di Fisica 1). La corsia di Analisi 1 ($x: 40\dots 640$) scompare completamente dall'inquadratura senza alcuno scroll orizzontale o indicatore visivo. Nello screenshot a 760 px, il cammino numerato mostra i passi 4, 6 e 8, mentre i passi 1, 2, 3, 5 e 7 (che risiedono in Analisi 1) sono troncati: gli archi oro sbucano nel vuoto dal bordo sinistro. Lo studente non ha modo di vedere i prerequisiti matematici della fisica.
* **Correzione concreta**: 
  1. A 760 px, i pulsanti delle materie nella barra superiore (`.mc.m-analisi` e `.mc.m-fisica`) devono funzionare come selettore a scheda/segmento per la tela: cliccando `Analisi 1`, il `viewBox` scorre a `0 {y_min} 670 {h}`; cliccando `Fisica 1`, a `650 {y_min} 620 {h}`.
  2. In alternativa (approccio consigliato per visualizzare il DAG unificato): impostare `vbm` su tutta la larghezza (`viewBox="0 0 1270 {H}"`) abilitando lo scorrimento o panning orizzontale controllato del contenitore `.cv` (`overflow-x: auto`), lasciando la scala dei nodi intatta.

---

### 2. [ALTA] Vista 760 px: Impossibilità per l'utente di aprire l'Ispettore del concetto (`.det`)
* **Dove**: `catture/albero-pieno-scuro-760.png` | `gen/albero-stile.css:339` e `gen/albero-sorgente.html:27-35`.
* **Problema osservato**: In `albero-stile.css:339`, a larghezza mobile `.det` ha `display: none` ed è progettato per aprirsi solo con la classe `.open` (`position: absolute; right: 0; ... z-index: 9`). Tuttavia, né nella barra comandi (`.abar`) né sulla tela esiste un pulsante o trigger per aprirlo! Cliccare su un nodo SVG non apre il cassetto (manca l'evento click su `.n` in `albero.js`). L'utente su schermi stretti è totalmente bloccato: non può vedere i prerequisiti, né l'incertezza della padronanza, né avviare la **Verifica conoscenza** o **Spiegamelo**.
* **Correzione concreta**:
  1. Inserire nella barra `.abar` (visibile solo sotto i 900 px) un pulsante per il cassetto:
     ```html
     <button class="btn sm dr-btn" id="det-toggle" aria-label="Apri dettaglio">
       <svg class="i"><use href="#i-panel-right"/></svg><span>Dettaglio</span>
     </button>
     ```
  2. In `albero.js`, associare all'evento `click` di ciascun nodo `<g class="n">` l'apertura immediata del cassetto a 760 px: `det.classList.add('open')`.
  3. Aggiungere nella testata del cassetto `.det .dh` un pulsante di chiusura visibile a 760 px: `<button class="ibtn det-close"><svg class="i"><use href="#i-x"/></svg></button>`.

---

### 3. [ALTA] Stato di errore («Modello non letto»): Trapelano voti e stati di padronanza fittizi
* **Dove**: `catture/albero-errore-scuro-1440.png` | `gen/albero.js:116-119` e `gen/albero-sorgente.html:83-84`.
* **Problema osservato**: Il banner superiore dichiara: *«Non ho potuto leggere il modello dello studente. Il database ha risposto con un errore. I prerequisiti si vedono, la padronanza no: nessun nodo è mostrato come "non visto"»*, e per il nodo selezionato viene correttamente indicato `non letto · padronanza non disponibile`. Tuttavia, nello stesso identico pannello, sotto le sezioni **Prerequisiti** e **Sblocca**, compaiono sfacciatamente i valori storici calcolati: `Leggi di Newton 0,84` (in verde), `Piano inclinato 0,58` (in oro), `Lavoro ed energia cinetica 0,45` (in rosso)! Mostrare dati parziali o residui quando il modello ha fallito la lettura distrugge la fiducia dell'utente e viola la regola di prodotto «un errore non vale zero né una stima parziale».
* **Correzione concreta**:
  Nel ramo `if (S === 'errore')` di `albero.js`, neutralizzare tutte le righe dei prerequisiti e dei nodi sbloccati sostituendo il valore numerico con l'em-dash `—` e applicando la classe neutra `.c-nv`:
  ```javascript
  det.querySelectorAll('.prl div').forEach(row => {
    row.className = 'c-nv';
    row.querySelector('b').textContent = '—';
  });
  ```

---

### 4. [ALTA] Verdetto «Non ancora»: Omissione critica della tabella dettagliata delle risposte
* **Dove**: `catture/albero-non-ancora-scuro-1440.png` | `gen/albero.js:41-46` (`NOTYET`) a confronto con `albero-verdetto-chiaro-1440.png` | `gen/albero.js:35-40` (`VERD`).
* **Problema osservato**: Nella schermata di verdetto positivo (`VERD`), lo studente vede la tabella completa `.atbl` con le 5 domande, la risposta data, chi l'ha valutata (motore CAS vs valutatore semantico) e il credito pesato. Nel verdetto negativo (`NOTYET`, «Non ancora»), la tabella è stata **inspiegabilmente eliminata** e sostituita solo dal riquadro di suggerimento. È un errore pedagogico grave: uno studente che **non** ha superato la verifica ha un bisogno primario e urgente di vedere esattamente dove ha sbagliato, quali domande hanno perso punti (es. domanda 3 credito 0, domanda 5 con penalità per aiuto in chat) e quali risposte sono state scartate.
* **Correzione concreta**:
  Reintegrare la tabella `${rows(...)}` all'interno della costante `NOTYET` in `albero.js`, evidenziando in rosso (`color: var(--err)`) le righe con credito zero o insufficiente, mantenendo subito sotto il box di suggerimento operativo `.mdl`.

---

## 2. Problemi di Gravità MEDIA (Ergonomia, contrasti, chiarezza dei flussi e coerenza visiva)

### 5. [MEDIA] Troncamento aggressivo dei nomi dei concetti a 22 caratteri
* **Dove**: `catture/albero-pieno-scuro-1440.png`, `albero-pieno-chiaro-1440.png` | `gen/albero_gen.py:136`.
* **Problema osservato**: La regola `lab = nome if len(nome) <= 22 else nome[:21] + "…"` produce monconi sgradevoli e poco professionali per concetti cardine di ingegneria:
  - *«Teoremi di Rolle e La…»* (taglia Lagrange!)
  - *«EDO lineari del 2° or…»* (taglia ordine!)
  - *«Forze: peso, attrito,…»* (taglia molla!)
  - *«Conservazione dell'en…»* (taglia energia!)
  Lo spazio orizzontale della corsia consente tranquillamente stringhe più lunghe prima di toccare il nodo adiacente.
* **Correzione concreta**: 
  In `gen/albero_gen.py:136`, elevare la soglia a **28 caratteri**:
  `lab = nome if len(nome) <= 28 else nome[:27] + "…"`.
  Questo permette di mostrare per intero stringhe da 25-27 caratteri come «Teoremi di Rolle e Lagrange» e «Conservazione dell'energia».

---

### 6. [MEDIA] Collisione visiva: Gli archi del grafo tagliano il testo delle etichette senza mascheratura
* **Dove**: `catture/albero-pieno-scuro-1440.png`, `albero-pieno-chiaro-1440.png` | `gen/albero-stile.css:63-65`.
* **Problema osservato**: Nei percorsi ad alta densità (es. tra *Derivata*, *Teorema fondamentale*, *Polinomio di Taylor*), le curve Bezier `<path class="e">` passano esattamente dietro le lettere del testo `.lb`. Non essendoci né un riquadro di fondo né un contorno di stacco, le linee intersecano i caratteri tipografici, degradando la leggibilità specialmente nel tema chiaro.
* **Correzione concreta**:
  In `gen/albero-stile.css`, sfruttare la proprietà SVG nativa `paint-order` per generare un alone di contrasto automatico con lo sfondo `--desk` senza aggiungere elementi DOM:
  ```css
  svg.tree text.lb, svg.tree text.lb2 {
    paint-order: stroke fill;
    stroke: var(--desk);
    stroke-width: 4px;
    stroke-linejoin: round;
  }
  ```

---

### 7. [MEDIA] Menu contestuale posizionato sopra il nodo cliccato, oscurandolo
* **Dove**: `catture/albero-menu-scuro-1440.png` | `gen/albero.js:96-98` (`menuAt()`).
* **Problema osservato**: All'apertura del menu contestuale su *Oscillatore armonico*, la coordinata di posizionamento orizzontale fa atterrare il menu esattamente al centro del nodo. Il menu copre il nucleo, la pillola con il nome e la bandierina dorata `OBIETTIVO · 12 GEN`. L'utente perde il riferimento visivo del punto su cui ha cliccato.
* **Correzione concreta**:
  In `gen/albero.js:97`, calcolare la coordinata `x` in modo che il menu sia distanziato dal raggio esterno del nodo di almeno `12px` verso destra, oppure, se tocca il bordo destro, spostarlo a sinistra dell'intero ingombro del nodo (`b.x - b.r - m.offsetWidth - 12`). In alternativa, ancorarlo subito al di sotto dell'etichetta del nodo (`y = b.y + 24px`).

---

### 8. [MEDIA] Incoerenza di stato «Motore non disponibile»: Il pulsante «Spiegamelo» resta attivo nell'ispettore
* **Dove**: `catture/albero-non-disponibile-chiaro-1440.png` | `gen/albero.js:122` e `gen/albero-sorgente.html:87`.
* **Problema osservato**: Il banner in testa avvisa che *«La verifica e "Spiegamelo" hanno bisogno del motore per le chiavi e i conti»*. Nel menu contestuale, entrambe le voci sono disabilitate con la motivazione `motore spento`. Tuttavia, nel pannello laterale `.det .dact`, solo `Verifica conoscenza` è disabilitato (`#dv`), mentre il pulsante `Spiegamelo` rimane attivo, blu e cliccabile.
* **Correzione concreta**:
  Assegnare un id univoco al pulsante nell'HTML (`id="dspi"`) e in `albero.js:122` disabilitarlo coerentemente:
  `$('#dv').disabled = true; $('#dspi').disabled = true; $('#dspi').classList.add('dis'); $('#dspi').title = 'Motore non disponibile';`.

---

### 9. [MEDIA] Conteggio incongruente degli oggetti nel Vault Temporaneo (8 vs 7 vs 9)
* **Dove**: `catture/albero-temporaneo-scuro-1440.png`, `albero-salva-chiaro-1440.png` | `gen/albero-sorgente.html:97-110, 114, 138`.
* **Problema osservato**: 
  - La fascia superiore `.tmpbar` dice: *«8 oggetti in sola lettura · 1 rifiutato dalla porta · simulazione mancante»*.
  - Il popover di adozione permanente dice: *«Entrano 7 oggetti in Fisica 1 / Dinamica / Oscillazioni...»*.
  - L'albero del pacchetto a sinistra elenca **9 righe** (1 nota, 3 equazioni, 1 grafico, 1 simulazione mancante, 1 formulario, 1 esercizio, 1 indice).
  Questa discrepanza crea incertezza: lo studente d'ingegneria che controlla i dettagli pensa a un bug di sincronizzazione.
* **Correzione concreta**:
  Armonizzare la nomenclatura: l'albero mostra 8 nodi di contenuto più 1 indice (totale 9 voci). Il testo nella barra e nel popover deve recitare con precisione:
  *Barra*: `8 oggetti generati (1 rifiutato dal CAS, 1 simulazione mancante)`.
  *Popover*: `Entrano 6 oggetti validati (più l'indice del pacchetto: 7 elementi totali). «Energia totale» resta esclusa`.

---

### 10. [MEDIA] Stato vuoto «Geometria»: Persistono i controlli e l'obiettivo di Fisica 1 nella barra
* **Dove**: `catture/albero-vuoto-scuro-1440.png` | `gen/albero.js:115` e `gen/albero-sorgente.html:34`.
* **Problema osservato**: Quando la materia selezionata è *Geometria 0* (schermata vuota con invito a caricare le fonti), la barra superiore continua a mostrare a destra il selettore dorato: `🎯 Oscillatore armonico · esame 12 gen` e i pulsanti degli strati `Padronanza`, `Frontiera`, `Cammino`. L'oscillatore armonico è un argomento di Fisica 1, non di Geometria; gli strati non hanno significato su una tela vuota.
* **Correzione concreta**:
  Nello stato `S === 'vuoto'`, nascondere o disabilitare il selettore obiettivo e i tasti di strato:
  `$('.goalsel').style.display = 'none'; $('.layers').style.display = 'none';`.

---

### 11. [MEDIA] Confronto B1 vs B2 a 760 px: Troncamento verticale dell'Opzione B2
* **Dove**: `catture/albero-opzioni-b-scuro-760.png` | `gen/albero-stile.css:343`.
* **Problema osservato**: A 760 px, il layout a due colonne `.optwrap` passa a colonna singola (`grid-template-columns: 1fr`). La card dell'Opzione B1 è molto lunga (header, mini-verdetto, due criteri, mini SVG dell'anello, spiegazione). Di conseguenza, l'Opzione B2 scivola in basso e viene tagliata a metà dal bordo inferiore della finestra. Il decisore (il proprietario) non può confrontare le due alternative a colpo d'occhio senza scrollare a lungo.
* **Correzione concreta**:
  Aggiungere un selettore rapido a tab in cima alla modale a 760 px (`[Opzione B1 (Consigliata)] [Opzione B2 (Alternativa)]`) per alternare la vista dei due pannelli a piena altezza, oppure ridurre i padding verticali di `.opt` a `8px 10px` e il font a `11.5px/1.35` per far entrare entrambi i blocchi nei 700 px utili.

---

### 12. [MEDIA] Contrasto insufficiente della fascia d'incertezza nella barra di padronanza in tema chiaro
* **Dove**: `catture/albero-pieno-chiaro-1440.png` | `gen/albero-stile.css:105`.
* **Problema osservato**: In tema chiaro, `.mbar .unc` usa `background: color-mix(in srgb, var(--c) 22%, transparent)` dove `--c` è `--gold` (`#A87A16`). Su sfondo `--raised` (`#EEF1F6`), questo genera una sfumatura con contrasto di appena `1.18:1`. La fascia di deviazione standard $[\mu - \sigma, \mu + \sigma]$ scompare quasi del tutto alla vista, sembrando un difetto del display.
* **Correzione concreta**:
  In `gen/albero-stile.css`, rafforzare il contrasto per il tema chiaro:
  ```css
  [data-theme=light] .mbar .unc {
    background: color-mix(in srgb, var(--c) 35%, transparent);
    border: 1px solid color-mix(in srgb, var(--c) 65%, transparent);
  }
  ```

---

### 13. [MEDIA] Formulazione eccessivamente punitiva nell'avviso aiuto dell'assistente
* **Dove**: `catture/albero-verifica-scuro-1440.png` | `gen/albero.js:74` e `gen/albero-stile.css:183`.
* **Problema osservato**: L'avviso nella chat recita: *«Chiedere qui vale come aiuto. La domanda 3 conterà come aiutata e la verifica non potrà risultare «superata»»*. Questa frase induce l'utente a pensare che l'intera sessione di verifica sia fallita e gettata via al primo dubbio, disincentivando l'uso del tutor didattico. In realtà, la verifica calcola comunque il credito parziale per aggiornare il modello dello studente; semplicemente non assegna il sigillo di «Verificato».
* **Correzione concreta**:
  Riformulare con precisione metrologica:
  *«Chiedere qui segna la Domanda 3 come aiutata (credito 0). Potrai completare la verifica per aggiornare la tua stima di padronanza, ma questo concetto non riceverà il sigillo verde di verifica formale.»*

---

### 14. [MEDIA] Il popover di salvataggio copre il titolo e la lettura del documento nel Vault Temporaneo
* **Dove**: `catture/albero-salva-chiaro-1440.png` | `gen/albero-sorgente.html:135` e `gen/albero-stile.css:305`.
* **Problema osservato**: Il popover `#pop` («Rendi permanente in…») si apre con coordinate fisse `right: 12px; top: 58px`. Con questa posizione, copre completamente il titolo del documento `h1` e il paragrafo iniziale della spiegazione, costringendo l'utente a chiuderlo se vuole rileggere cosa sta salvando e dove.
* **Correzione concreta**:
  Ancorare il popover come tendina contestuale direttamente al di sotto del pulsante `Rendi permanente in…` (`top: 48px; right: 0;`), oppure presentarlo come un drawer laterale o dialog modale con backdrop leggero, preservando la leggibilità della colonna centrale.

---

## 3. Problemi di Gravità BASSA (Rifiniture tipografiche, micro-interazioni e allineamenti)

### 15. [BASSA] Discrepanza contatore nell'ispettore: «Sblocca 5» ma sono elencati 4 concetti
* **Dove**: `catture/albero-pieno-scuro-1440.png` | `gen/albero-sorgente.html:84`.
* **Problema osservato**: L'intestazione recita `<h5>Sblocca<span>5</span></h5>`, ma la lista sottostante contiene esattamente 4 elementi: *Piano inclinato*, *Lavoro ed energia cinetica*, *Oscillatore armonico*, *Statica*.
* **Correzione concreta**: Correggere l'HTML in `<h5>Sblocca<span>4</span></h5>` oppure inserire il quinto concetto mancante (es. *Dinamica circolare*).

---

### 16. [BASSA] Tipografia e proporzioni minuscole della capsula «OBIETTIVO · 12 GEN»
* **Dove**: `catture/albero-pieno-scuro-1440.png` | `gen/albero-stile.css:61` e `gen/albero_gen.py:125`.
* **Problema osservato**: La targhetta del traguardo usa `font: 700 9.5px/1 var(--mono)` con un rettangolo alto `16px`. Risulta troppo compressa e poco leggibile rispetto alle altre etichette della pagina.
* **Correzione concreta**: Portare l'altezza a `18px`, `rx="9"`, e il font a `700 11px/1 var(--mono)` con `letter-spacing: 0.05em`.

---

### 17. [BASSA] Assenza di affordance e spiegazione sul pulsante «Non sono d'accordo»
* **Dove**: `catture/albero-verdetto-chiaro-1440.png`, `albero-non-ancora-scuro-1440.png` | `gen/albero.js:33`.
* **Problema osservato**: Il pulsante `Non sono d'accordo` è formattato come un pulsante ghost standard. Uno studente non sa cosa accadrà premendolo (se apre una contestazione, se ricalcola il voto o se chiama un docente).
* **Correzione concreta**: Aggiungere un micro-chevron (`▾`) o etichetta di azione: `Non sono d'accordo ▾` e inserire un `title="Segnala un'ambiguità o chiedi la revisione del passaggio simbolico al motore"`.

---

### 18. [BASSA] Assenza di stato di generazione attiva del Vault sul nodo del DAG
* **Dove**: `catture/albero-spiegamelo-scuro-1440.png`.
* **Problema osservato**: Mentre l'assistente genera il Vault temporaneo (mostrando i 6 passi nel dock), il nodo *Oscillatore armonico* sul grafo presenta solo un cerchio bianco di selezione statica. Non c'è alcun feedback visivo sulla tela che indichi che per quel concetto è in corso una sintesi di contenuti.
* **Correzione concreta**: Aggiungere una classe temporanea sul nodo in elaborazione (es. `.n.working .core { stroke: var(--gold); stroke-dasharray: 3 2; }`) con una mini-pillola SVG `⟳ Generazione vault…`.

---

### 19. [BASSA] Rischio occlusione dei nodi del livello 12 da parte della barra Legenda
* **Dove**: `catture/albero-pieno-scuro-1440.png` | `gen/albero-stile.css:35` e `gen/albero_gen.py:144`.
* **Problema osservato**: La legenda `.leg` è posizionata a `bottom: 12px; left: 12px` sopra la tela SVG. Con lo zoom al 100% o finestre ad altezza ridotta, la card copre parzialmente le etichette degli ultimi nodi (*Momento angolare*, *Corpo rigido*).
* **Correzione concreta**: In `gen/albero_gen.py:144`, aumentare il margine inferiore della viewBox (`H = TOP + NL * ROW + 64px`) in modo che nessun nodo possa mai trovarsi negli ultimi `50px` della tela.

---

## I 3 interventi che cambiano di più (Massimo impatto per l'utente)

1. **Risoluzione della vista compatta a 760 px (Punti 1 e 2)**: Rendere navigabile la corsia di Analisi 1 e aggiungere il pulsante per aprire il cassetto dell'Ispettore. Senza questo, l'intera applicazione è inutilizzabile su schermi piccoli o a mezza finestra.
2. **Reintegro della tabella dettagliata delle risposte nel verdetto «Non ancora» (Punto 4)**: È l'intervento a più alto valore pedagogico. Chi sbaglia una verifica deve poter esaminare riga per riga l'esito del motore simbolico e capire dove colmare le lacune.
3. **Rigore e bonifica dei dati nello stato di errore del database (Punto 3)**: Eliminare i punteggi fittizi che trapelano nei prerequisiti quando il modello non è stato letto. Protegge la credibilità tecnica del sistema.

---

## Ciò che funziona già e va assolutamente preservato

- **Separazione ortogonale dei tre canali visivi**: L'anello parziale interno per la **Padronanza** (verde/oro/rosso/tratteggio), il doppio binario esterno azzurro per la **Frontiera**, e le medaglie numerate oro per il **Cammino** verso l'esame funzionano splendidamente. Non c'è confusione cognitiva, neanche in presenza di nodi con stati combinati (es. *Forze: peso, attrito, molla* che è contemporaneamente passo del cammino e sulla frontiera).
- **Trasparenza deterministica del Verdetto («Deciso dal codice»)**: Il badge tecnico, la ponderazione esplicita dei crediti (`6,2 / 7 = 0,89`) e la distinzione visiva tra risposte valutate dal *valutatore semantico* e formule verificate dal *motore simbolico CAS* danno allo studente la certezza di un sistema oggettivo e non arbitrario.
- **Flusso e identità visiva del Vault Temporaneo («Spiegamelo»)**: La cornice dorata tratteggiata, il badge pervasivo «NON SALVATO», la chiara evidenziazione delle equazioni rifiutate dalla porta per incoerenza dimensionale (`E = ½ k A² ω` barrata in rosso) e delle simulazioni mancanti sono un capolavoro di chiarezza UX per la gestione di contenuti sintetizzati dall'IA.
- **Dock unificato dell'Assistente**: L'avviso chiaro nella chat contestualizzato al tipo di rotta, con la segnalazione che intervenire durante la verifica invalida il sigillo formale, rispetta alla lettera i vincoli di prodotto senza risultare invadente.
