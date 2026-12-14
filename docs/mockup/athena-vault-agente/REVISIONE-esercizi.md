# Revisione agy di esercizi.html (VA-04)

Modello: `gemini-3.8-flash-high` (default di `agy-ui revisione`), conversazione `13cd9193`. Piano estetico: `piano-agy-esercizi.md`
(`gemini-4-argon-high`). Esito integrale dei giri in fondo.

## Scelte del piano non accolte

| Punto del piano | Motivo |
|---|---|
| `--k-raccolta` = `#9AD66C` | è già `--k-svolti`: la Raccolta usa la tinta di `--k-esercizio` (stessa famiglia) con icona `library-big`; tripla codifica salva (icona e forma diverse) |
| dati «Halliday cap. 4» | nessun marchio reale nuovo: dati del vault già approvati (Mazzoldi, «Foglio 3 · Cinematica 2D») |
| token `--ocr-doubt-bg`, `--cite-match-bg` | resi con `color-mix` sui token esistenti (`--warn`, tinte di serie): stesso segno A/B/C/R in trascrizione e criterio |

## Giro 1 (13 catture)

| # | Gravità | Punto | Esito |
|---|---|---|---|
| 1 | ALTA | titoli delle raccolte troncati a 4 colonne | C: griglia a 2 colonne (1 a 760) |
| 2 | ALTA | a 760 nessun modo di aprire l'anteprima | C: bottone «Anteprima» (cassetto destro) nella barra filtri |
| 3 | ALTA | stato vuoto con «Inizia la raccolta» primaria e filtri | C: filtri e CTA tolti nel vuoto |
| 6 | MEDIA | «In parte corretto» accanto a «Da rifare» | C: «3 criteri su 4 · nella libreria» prima del chip (lo stato in libreria resta «Da rifare») |
| 8 | MEDIA | passo nascosto poco visibile nel chiaro | C: fondo `raised`, bordo `line2` tratteggiato |
| 15 | BASSA | percentuale nel banner d'estrazione | C |
| 4, 5, 7, 9-14, 16, 17 | MEDIA/BASSA | gerarchia CTA, stati premuti, affordance minori | suggerimenti per il porting (VA-48/49/4A) |

## Giro 2 (8 catture, stessa conversazione)

Esito agy: **nessun punto ALTA residuo**.

| # | Gravità | Punto | Esito |
|---|---|---|---|
| 7 | MEDIA | «finestra 3 di 5 (40%)» incoerente | C: «2 finestre di 5 lette (40%), leggo la 3ª» |
| 2 | MEDIA | svolgimento parziale nel quaderno senza avviso | C: riga «Ultimo esito: in parte corretto · il tempo è senza unità (s)» sotto lo svolgimento |
| 1, 3-6 | MEDIA | gerarchia «Inizia la raccolta»/«Risolvi», testata dell'esito affollata, «Anteprima» a 760 dopo lo scroll, intestazione «Origine · fonte», filtri a capo a 760 | per il porting (VA-48/49): non cambiano la lettura dello stato |

ALTA residue: nessuna. Non è stato fatto un terzo giro (non serviva: il secondo non aveva ALTA).

---

## Esito integrale agy, giro 1

# Revisione UI/UX: Tavola Mockup «Esercizi» (Athena, voce VA-04)

Ho esaminato nel dettaglio il codice generatore (`gen/esercizi.py`), il documento di piano (`piano-agy-esercizi.md`), la specifica del linguaggio v2 (`REVISIONE.md`) e tutte le **13 catture** ad alta risoluzione (1440 px scuro/chiaro, 760 px scuro e viste specializzate).

La tavola imposta una struttura solida, fedele all'estetica **Studio v2** e rigorosa nella separazione epistemologica (calcolo simbolico del motore vs trascrizione OCR vs rubrica del valutatore LLM). Tuttavia, emergono alcune **criticità di layout a desktop**, **colli di bottiglia su viewport ridotta (760 px)** e **piccole ambiguità semantiche negli stati interattivi** che vanno corrette prima del porting in GPUI.

---

## 1. Elenco interventi ordinato per impatto sull'utente

### Gravità ALTA

#### 1. Troncamento sistematico dei titoli delle raccolte a 4 colonne (1440 px)
* **Dove:** `esercizi-libreria-scuro-1440.png`, `esercizi-libreria-chiaro-1440.png` (`.sets`, `esercizi.html:331`).
* **Problema osservato:** A 1440 px la colonna centrale `.p-lib` misura circa 800 px (dopo aver sottratto rail da 64 px, albero da 228 px e anteprima da 310 px). La griglia `.sets` impone 4 colonne (`repeat(4, minmax(0, 1fr))`), assegnando a ciascuna scheda una larghezza netta inferiore a 185 px. Il risultato è disastroso: **tutti e quattro i titoli delle raccolte sono mutilati da puntini di sospensione** (`Foglio 3 · Cinema...`, `Mazzoldi cap. 2 · ...`, `Verifica · Moto pa...`, `Ripasso per l'esa...`). A 760 px, dove la griglia passa a 2 colonne, i titoli tornano leggibili: a desktop l'esperienza è paradossalmente peggiore.
* **Correzione concreta:** 
  Impostare `.sets` a 3 colonne oppure con riempimento fluido:  
  `grid-template-columns: repeat(auto-fit, minmax(240px, 1fr)); gap: 12px;`.  
  Se le raccolte sono 4, passeranno su due righe (3 sopra + 1 sotto) oppure 2+2 bilanciate con `grid-template-columns: repeat(2, 1fr)`. In questo modo la card dispone di almeno 380 px: il titolo `Foglio 3 · Cinematica 2D` respira su una riga e i metadati (`foglio`, `3/14 svolti`) non si sovrappongono.

#### 2. Assenza di innesco per aprire l'anteprima/svolgimento a 760 px
* **Dove:** `esercizi-libreria-scuro-760.png` (`.p-prev`, `esercizi.html:269-276, 560-575`).
* **Problema osservato:** A 760 px il pannello destro di anteprima viene posizionato fuori schermo (`transform: translateX(calc(100% + 24px))`). Mentre per l'albero a sinistra è stato inserito il pulsante `[Raccolte]` nella barra filtri, **non esiste alcun pulsante né gesto evidente per aprire il cassetto di destra**. L'utente tocca la riga 7 (`Salto del fosso`), la riga si illumina (`.xr.sel`), ma non compare né la traccia, né l'avviso sulla figura a pagina 2, né il pulsante primario `[Risolvi]`. Il flusso principale di risoluzione a schermo ridotto è bloccato.
* **Correzione concreta:**
  1. Aggiungere nella barra dei filtri `.fil` (accanto a `[Raccolte]`) il trigger per l'anteprima quando una riga è selezionata:  
     `<button class="btn s dr-btn" data-drawer="d-right"><svg class="i"><use href="#i-eye"/></svg>Anteprima</button>`.
  2. Aggiungere nella riga `.xr` a `<= 900px` una chevron o un pulsante icona compatto `[▶]` che al tocco apra direttamente il cassetto laterale (`.win.d-right`).

#### 3. Falso affordance del pulsante primario nello stato vuoto
* **Dove:** `esercizi-vuoto-scuro-1440.png` (`#v-vuoto`, `esercizi.html:584`).
* **Problema osservato:** Nella vista di Geometria con 0 esercizi e 0 raccolte, il pulsante in alto a destra `Inizia la raccolta` resta visibile e acceso come CTA primaria (`.btn.s.pri`, blu acceso con bagliore). Cliccarlo invita a un'azione inesistente su una materia priva di esercizi. Inoltre, i filtri `Tipo: tutti`, `Stato: tutti`, `Origine: tutte` restano visibili sopra l'illustrazione di stato vuoto, generando rumore cognitivo.
* **Correzione concreta:**
  1. Nello stato vuoto, nascondere il pulsante `Inizia la raccolta` o disabilitarlo esplicitamente con `disabled` (`opacity: .4; pointer-events: none`).
  2. Nascondere l'intera barra filtri `.fil` quando il totale della materia è zero (`0 esercizi`), lasciando il centro della scena unicamente alle due azioni di ripristino: `[+ Aggiungi un foglio di esercizi]` (`.btn.pri`) e `[✨ Chiedi al tutor di proporne]` (`.btn`).

---

### Gravità MEDIA

#### 4. Inversione gerarchica tra l'avvio della raccolta e la risoluzione del singolo esercizio
* **Dove:** `esercizi-libreria-scuro-1440.png`, `esercizi-libreria-chiaro-1440.png`.
* **Problema osservato:** Il pulsante `Inizia la raccolta` è posizionato nella barra dei filtri generali ed è stilizzato con il massimo contrasto visivo (`.btn.s.pri`, blu pieno `#86B8FF`/`#2F6BDB` con ombra brillante). Al contrario, nel pannello di destra, dove l'utente sta esaminando l'esercizio selezionato (Es. 7), il pulsante d'azione `[Risolvi]` è degradato a secondario morbido (`.btn.s.acc`, sfondo azzurro tenue al 14%). Quando l'utente scorre la tabella per esercitarsi su un singolo problema, l'azione locale primaria risulta spenta rispetto all'azione globale. Inoltre, per una raccolta già svolta al 66% (6/9), la dicitura "Inizia" è semanticamente errata.
* **Correzione concreta:**
  1. Nel pannello di anteprima, promuovere `[Risolvi]` a **pulsante primario pieno**: `.btn.s.pri` con icona `play` e larghezza comoda (`padding: 0 18px`).
  2. Spostare l'avvio della raccolta dentro la testata della sezione raccolta o all'interno della card stessa (es. `[▶ Riprendi (6/9)]` o `[▶ Continua]` invece del generico `Inizia la raccolta`). Nella barra filtri mantenere solo i filtri o un'azione globale neutra.

#### 5. Incoerenza tra intestazione `ORIGINE · FONTE` e contenuto reale delle righe
* **Dove:** `esercizi-libreria-scuro-1440.png`, `esercizi.html:345, 584`.
* **Problema osservato:** L'intestazione della colonna 4 recita `ORIGINE · FONTE`. Tuttavia, nella tabella della raccolta (Foglio 3), tutte le 9 righe mostrano **esclusivamente la fonte** (`Foglio 3 · p. 1 ↗`), omettendo l'origine. Nella tabella inferiore "Sciolti", la medesima colonna mostra **esclusivamente l'origine** (`Dal tutor`, `Scritto da me`), omettendo la fonte. L'utente percepisce una colonna ibrida che cambia significato a metà pagina.
* **Correzione concreta:**
  1. Nella tabella della raccolta, rinominare l'intestazione in `FONTE` (l'origine è implicita: appartiene al foglio).
  2. Nelle righe sciolte, formattare il dato con chiarezza: se l'esercizio viene dal tutor, mostrare il chip `Dal tutor` (`.xor.xor-tutor`); se proviene da una dispensa esterna, mostrare sia l'icona dell'origine sia il riferimento alla pagina (`[📖 Dispensa · p. 14]`).

#### 6. Conflitto cromatico e semantico tra `In parte corretto` e `Da rifare` nell'esito foto
* **Dove:** `esercizi-foto-esito-chiaro-1440.png` (`.res-h`, `esercizi.html:484-494`).
* **Problema osservato:** Nella card dei risultati, l'intestazione dichiara `In parte corretto` con icona a metà cerchio color ambra (`--warn`), ma immediatamente sulla destra compare il badge di stato definitivo `Da rifare` con pillola rossa (`--err`). Questo disorienta lo studente: l'esercizio è stato parzialmente convalidato o è fallito e deve essere ripetuto da capo?
* **Correzione concreta:**
  Allineare la semantica visiva allo stato effettivo memorizzato nel database (`ExerciseState`).
  Se il mancato rispetto di un'unità di misura non permette di superare la prova, il titolo deve rispecchiare lo stato:  
  `Da rifare · 3 criteri su 4 soddisfatti` (in tinta neutra o `--err`), specificando nel sottotitolo: `Mancano le unità di misura; per superare l'esercizio è richiesta la correttezza formale completa`. Se invece l'esito è parziale e non penalizzante, lo stato deve essere `Aiutato` o `Parziale` (in ambra), non `Da rifare` (in rosso).

#### 7. Assenza di stato attivo/premuto nei pulsanti di risoluzione dubbi OCR
* **Dove:** `esercizi-foto-trascrizione-scuro-1440.png` (`.dubl`, `esercizi.html:479-482`).
* **Problema osservato:** Sotto la trascrizione, nel box dei dubbi (ad esempio `① «4,905»: la terza cifra è 9 o 8?`), sono presenti due pulsanti: `[È 4,905]` e `[È 4,985]`. Entrambi hanno lo stesso identico aspetto neutro (`.btn.xs` su fondo `var(--raised)`). L'utente non ha alcun feedback su quale delle due opzioni sia attualmente applicata al testo soprastante.
* **Correzione concreta:**
  Applicare lo stato selezionato alla variante correntemente inserita nel testo:  
  `button[aria-pressed="true"]` con `background: var(--accent-soft); color: var(--accent); box-shadow: inset 0 0 0 1px var(--accent)` e icona di spunta iniziale `✓`. L'alternativa scartata deve restare secondaria/ghost.

#### 8. Contrasto insufficiente del passo nascosto nel tema chiaro (`Passo passo`)
* **Dove:** `esercizi-passi-chiaro-1440.png` (`.step.hid`, `esercizi.html:435`).
* **Problema osservato:** Nel tema chiaro, il blocco del `Passo 3 di 3 nascosto` usa `background: transparent` e un bordo tratteggiato `1px dashed var(--line)`. Su sfondo `#FFFFFF`, `var(--line)` (`rgba(16, 24, 40, 0.08)`) ha un contrasto inferiore a 1.2:1 ed è quasi invisibile. Il blocco sembra un buco bianco anziché una card interattiva con un pulsante da sbloccare.
* **Correzione concreta:**
  Nel tema chiaro, dare a `.step.hid` un fondo percepibile:  
  `background: var(--raised)` (`#EEF1F6`) oppure `color-mix(in srgb, var(--accent) 4%, transparent)`, con bordo `1.5px dashed var(--line2)` (`rgba(16, 24, 40, 0.16)`). In questo modo lo slot si percepisce chiaramente come elemento interattivo "a comparsa".

#### 9. Collisione tipografica e altezza compressa a 760 px nella riga 7
* **Dove:** `esercizi-libreria-scuro-760.png` (`.xr`, riga 7).
* **Problema osservato:** A 760 px, l'esercizio 7 presenta nel sottotitolo sia il concetto `Moto del proiettile` sia il rimando `figura a p. 2`. A causa dell'altezza fissa/compressa della riga, la seconda riga di testo sbatte contro il bordo divisore inferiore (`border-bottom: 1px solid var(--line)`), con le grazie inferiori del testo tagliate a filo.
* **Correzione concreta:**
  Nei breakpoint stretti (`@media (max-width: 900px)`), modificare la riga della tabella:  
  `.xr { min-height: 48px; height: auto; padding: 8px 10px; }` e permettere al sottotitolo di distribuirsi con `gap: 4px` e un `margin-bottom: 2px` di sicurezza.

---

### Gravità BASSA

#### 10. Selettore di confidenza privo di affordance a controllo segmentato
* **Dove:** `esercizi-passi-chiaro-1440.png`, `esercizi-foto-trascrizione-scuro-1440.png` (`.conf`).
* **Problema osservato:** La scala di certezza `Quanto sei sicuro? per niente 1 2 3 [4] 5 certissimo` è composta da cifre testuali sfuse. Nel tema chiaro, l'opzione attiva `4` è evidenziata solo da un cerchietto flebile: manca la consistenza visiva tipica di un componente di selezione rigido.
* **Correzione concreta:**
  Racchiudere i 5 numeri in un vero e proprio `SegmentedControl`: contenitore con sfondo `var(--raised)`, bordo `1px solid var(--line)`, e tasti da `32×28 px`. Il valore scelto riceve lo stato `.seg button[aria-pressed=true]` (`background: var(--float); box-shadow: var(--sh-card); font-weight: 600`).

#### 11. Incoerenza tra pillola fonte e testo statico nelle schede delle raccolte
* **Dove:** `esercizi-libreria-scuro-1440.png` (`.set .meta`).
* **Problema osservato:** Nella scheda 1 la fonte è una pillola interattiva `.fpill` (`Foglio 3 ↗`), mentre nella scheda 2 è testo statico `.xor` (`Mazzoldi`). Una card suggerisce che la fonte si possa aprire direttamente, l'altra no.
* **Correzione concreta:**
  Uniformare tutte le fonti presenti nelle card raccolta come bottoni `.fpill`:  
  `<button class="fpill"><svg class="i sm"><use href="#i-book-open"/></svg>Mazzoldi<svg class="i sm"><use href="#i-arrow-up-right"/></svg></button>`.

#### 12. Frammentazione visiva tra avviso figura e convalida dati nel motore
* **Dove:** `esercizi-libreria-scuro-1440.png` (`.prev .figbox` e `.box.warn`).
* **Problema osservato:** Nell'anteprima dell'esercizio 7 ci sono due box tratteggiati/colorati consecutivi: prima un `.figbox` grigio (`Il testo rimanda a una figura...`), poi un `.box.warn` ambra (`Chiave della fonte non verificata... Conferma i dati al motore`). Due riquadri separati appesantiscono la lettura prima ancora di aver iniziato l'esercizio.
* **Correzione concreta:**
  Fondere i due riquadri in un unico avviso strutturato:  
  Box di avviso ambra `.box.warn` con icona `triangle-alert`, che contenga la spiegazione, il link alla pagina della figura (`Vedi figura a p. 2 ↗`) e il pulsante per trasmettere i parametri numerici al CAS.

#### 13. Posizionamento del disclaimer sull'assistente tutor
* **Dove:** `esercizi-vero-falso-scuro-1440.png` (`.comp-n`).
* **Problema osservato:** Sotto il campo di input dell'assistente, la riga `L'invio segna l'esercizio come aiutato` è collocata con margini negativi e carattere molto piccolo (`11.5px`), sembrando un'annotazione slegata dal campo.
* **Correzione concreta:**
  Integrare il disclaimer direttamente all'interno del bordo superiore del `Composer` o subito sopra il pulsante di invio, con sfondo `color-mix(in srgb, var(--warn) 8%, transparent)`, padding `4px 10px`, icona `life-buoy` e testo `font: 500 12px var(--font)`.

#### 14. Taglio dei breadcrumb lunghi su viewport intermedie (1100–1280 px)
* **Dove:** `esercizi-vault-raccolta-scuro-1440.png` (`.crumb`).
* **Problema osservato:** Quando il percorso diventa profondo (`Quaderno > Fisica 1 > Dalle fonti > Foglio 3 · Cinematica 2D`), la stringa supera i 350 px e rischia di scontrarsi con la barra di ricerca rapida `Ctrl+K`.
* **Correzione concreta:**
  Applicare `flex-shrink: 1; min-width: 0; text-overflow: ellipsis; white-space: nowrap; overflow: hidden;` all'ultimo elemento del breadcrumb (`<b>`), mantenendo visibili le voci radice.

#### 15. Assenza di percentuale numerica nel banner di avanzamento ingestione
* **Dove:** `esercizi-in-corso-chiaro-1440.png` (`.prog`).
* **Problema osservato:** Il banner recita `finestra 3 di 5 · 8 esercizi ritagliati finora`. La barra visualizza 5 segmenti, ma manca una percentuale chiara o una stima del tempo residuo.
* **Correzione concreta:**
  Aggiungere un indicatore sintetico a destra: `60% · ~10 s` in `font: 600 12px var(--mono); color: var(--fg2)`.

#### 16. Assenza di feedback interattivo sugli esercizi incorporati nel quaderno
* **Dove:** `esercizi-vault-raccolta-scuro-1440.png` (`.emb-x`).
* **Problema osservato:** I blocchi `.emb-x` degli esercizi nel quaderno appaiono come tessere statiche senza un chiaro stato hover. L'utente potrebbe non comprendere che cliccando su qualsiasi punto della riga si apre l'esercizio nella rotta Esercizi.
* **Correzione concreta:**
  Aggiungere `.emb-x:hover { background: var(--hover); border-color: var(--line2); cursor: pointer; }` e un'icona freccia discreta `arrow-up-right` accanto al badge di stato.

#### 17. Raffinatezza visiva dell'icona placeholder nella foto scartata (Opzione C2)
* **Dove:** `esercizi-opzione-c-scuro-1440.png` (`.mini .thumb`).
* **Problema osservato:** Il riquadro tratteggiato con l'icona dell'immagine ha la stessa forza visiva della miniatura reale di C1, dando l'impressione di un'immagine rotta o non caricata anziché di una rimozione intenzionale per tutela della memoria.
* **Correzione concreta:**
  Sostituire l'icona `image` con `shield-check` o `trash-2` a opacità ridotta (`opacity: .4`), aggiungendo la dicitura `Testo archiviato · Immagine non conservata`.

---

## 2. I 3 interventi che cambiano di più l'esperienza

Se dovessi scegliere solo 3 modifiche da implementare subito per fare un salto di qualità netto:

1. **Ristrutturare la griglia delle raccolte da 4 a 2 o 3 colonne con min-width di 240 px (Punto 1)**  
   *Perché:* È la prima cosa che si vede entrando nella tab Esercizi. Vedere tutti i titoli tagliati (`Foglio 3 · Cinema...`) fa sembrare l'interfaccia un mockup non collaudato con dati reali. Dare spazio ai titoli restituisce dignità all'archivio.
2. **Garantire l'apertura dell'anteprima e la CTA `[Risolvi]` a 760 px (Punto 2)**  
   *Perché:* Su schermi piccoli o a mezza finestra, l'utente seleziona un esercizio ma rimane bloccato senza poter leggere la consegna né risolverlo. Il drawer destro deve aprirsi con un tap sulla riga o tramite un pulsante evidente.
3. **Gerarchia delle azioni: `Risolvi` primario in anteprima e disattivazione nello stato vuoto (Punti 3 e 4)**  
   *Perché:* Ripristina il corretto modello mentale: `Inizia la raccolta` appartiene alla card della raccolta, mentre quando l'utente seleziona un esercizio la vera CTA dell'interfaccia è `[Risolvi]`. Inoltre, eliminare il tasto primario attivo quando ci sono 0 esercizi evita una frustrante azione a vuoto.

---

## 3. Ciò che funziona già e va preservato con cura

* **Rigore epistemologico impeccabile:**  
  La distinzione visiva tra **chiave verificata dal motore** (verde solido con `shield-check`), **chiave della fonte non verificata** (ambra tratteggiata con `triangle-alert`) e **valutazione della rubrica** (citazioni con marcatori incrociati `[§1]..[§3]`) è eccezionale. Rende Athena affidabile e scientifica, senza mai spacciare un'allucinazione per certezza matematica.
* **Gestione degli stati incerti («Non disponibile» e «Errore OCR»):**  
  La tripla codifica (`cloud-off`, bordo tratteggiato, testo esplicito `— Non disponibile` e contatore `—/9`) rispetta in pieno le direttive di Athena e Riftgate. L'errore OCR che non cancella l'esercizio né conta come tentativo fallito è una scelta di usabilità da manuale.
* **Connessione bidirezionale Esercizi ↔ Quaderno-Vault:**  
  La resa delle raccolte come contenitori puri di blocchi `Embed` tipizzati (`DocKind::Exercise`, `--k-esercizio`) e la presenza dei pulsanti `[Apri nel quaderno]` e `[Salva svolgimento]` completano l'integrazione con il vault senza duplicare i dati.
* **Avviso preventivo sul tutor:**  
  Il box ambra nel dock dell'assistente (`Chiedere al tutor vale come aiuto`) e il promemoria sotto il campo di invio mettono subito in chiaro le regole del gioco didattico, evitando contestazioni o delusioni sulla padronanza registrata.

---

## 4. Confronto per il proprietario: Scelta motivata su Opzione A e Opzione C

### Domanda A: Inserimento esercizi dalle fonti (`A1 Ingestione diretta` vs `A2 Vassoio delle proposte`)

| Criterio | A1 · Inserimento diretto in «Dalle fonti» *(Raccomandata)* | A2 · Vassoio delle proposte (Inbox) |
|---|---|---|
| **Attrito d'uso** | **Zero clic aggiuntivi:** carichi il PDF e gli esercizi sono subito pronti da svolgere. | **1 clic per ogni fonte:** richiede di aprire il vassoio, rivedere e premere «Accetta tutti». |
| **Modello mentale** | **Naturale:** se ho caricato un foglio di esercizi, il mio intento è risolverli subito. | **Burocratico:** devo "autorizzare" il sistema a darmi gli esercizi che gli ho appena chiesto di leggere. |
| **Gestione errori ritaglio** | I numerati non trovati diventano automaticamente un dubbio della fonte; toast immediato `[Annulla]`. | Stesso controllo tecnico di A1, ma con la falsa sicurezza di una revisione umana preliminare superficiale. |
| **Rischio dispersione** | Nessuno: restano confinati nella cartella dedicata `Dalle fonti / <nome fonte>`. | Alto affollamento nel vassoio se lo studente carica libri interi o dispense con centinaia di problemi. |

> **Raccomandazione netta: Opzione A1.**  
> Lo studente universitario che importa un PDF di esercizi vuole studiare, non fare data-entry o smistamento posta. L'approccio A1 è moderno, fluido e non perde rigore, poiché il ritaglio avviene da codice deterministico (D72) e non per invenzione di un modello. Il toast con `[Annulla]` e la cartella isolata `Dalle fonti` offrono tutte le garanzie necessarie.

---

### Domanda C: Trattamento foto svolgimento (`C1 Conserva in locale` vs `C2 Scarta dopo conferma`)

| Criterio | C1 · Conservata in locale accanto al tentativo *(Raccomandata)* | C2 · Scartata dopo la trascrizione confermata |
|---|---|---|
| **Valore didattico nel tempo** | **Altissimo:** permette di rivedere il foglio manoscritto a distanza di mesi per capire i propri errori di calcolo. | **Basso:** rimane solo il testo grezzo formattato; lo studente non ritrova la memoria visiva del proprio quaderno. |
| **Audit trail e contestazione** | **Completo:** se l'OCR ha commesso un refuso confermato per distrazione, la foto dimostra la buona fede. | **Nullo:** se c'è stato un refuso nella trascrizione, non c'è più modo di dimostrare cosa fosse scritto sul foglio. |
| **Occupazione spazio su disco** | Circa 1,8 MB per foto: 60 svolgimenti per un intero esame pesano appena **~110 MB**. | Zero byte oltre al testo. |
| **Riservatezza e controllo** | **Garantita:** la foto resta confinata al computer locale, mai sincronizzata sul cloud; tasto `[🗑 Elimina la foto]`. | Massima immediata: nessun file immagine risiede sul disco. |

> **Raccomandazione netta: Opzione C1.**  
> Nelle discipline universitarie scientifiche (Fisica, Analisi, Geometria), lo svolgimento manoscritto è la fonte primaria della verità. 110 MB di spazio su un PC moderno sono irrilevanti rispetto al beneficio per lo studente di poter contestare una correzione automatica o mostrare il foglio al proprio docente o a un tutor. Il pulsante `[🗑 Elimina la foto]` accanto a ogni tentativo lascia il controllo completo all'utente senza privarlo della necessaria tracciabilità didattica.

---

## Esito integrale agy, giro 2

# Revisione UI/UX — Giro 2: Tavola Mockup «Esercizi» (Athena, voce VA-04)

---

### Esito preliminare: restano punti di gravità ALTA?

**No. Non rimane alcun punto di gravità ALTA.**  
Tutti e tre i bloccanti del Giro 1 sono stati risolti con successo:
1. **Raccolte a 2 colonne:** i titoli (`Foglio 3 · Cinematica 2D`, `Mazzoldi cap. 2 · esercizi`, `Verifica · Moto parabolico`, `Ripasso per l'esame`) ora respirano su una riga senza alcun troncamento a 1440 px.
2. **Innesco Anteprima a 760 px:** il pulsante `[Anteprima]` nella barra strumenti apre il cassetto laterale destro.
3. **Stato vuoto bonificato:** in Geometria sono scomparsi i filtri superflui e soprattutto la falsa CTA primaria `Inizia la raccolta` su 0 elementi.

Rimangono tuttavia alcune criticità di **gravità MEDIA** (nuove o non ancora risolte dal Giro 1) che impattano la gerarchia delle azioni, la pulizia dei flussi a 760 px e l'affidabilità didattica del Quaderno.

---

## Elenco punti MEDIA (nuovi e non risolti — ordinati per impatto)

### 1. Inversione gerarchica persistente tra `Inizia la raccolta` e `Risolvi`
* **Gravità:** **MEDIA** (non risolto da Giro 1 — punto 4)
* **Dove:** `esercizi-libreria-scuro-1440.png`, `esercizi-libreria-scuro-760.png` (`.fil` e `.p-prev .foot`).
* **Problema osservato:**  
  Nel pannello anteprima dell'esercizio selezionato (Es. 7 `Salto del fosso`), il pulsante per svolgere l'esercizio è ancora stilizzato come azione secondaria debole (`[Risolvi]` in `.btn.s.acc`, azzurro tenue al 14%). Al contrario, in cima alla pagina, il tasto globale `Inizia la raccolta` mantiene il massimo risalto visivo (`.btn.s.pri`, blu pieno con bagliore).  
  A 760 px il problema peggiora: `[Inizia la raccolta]` va a capo da solo su una seconda riga orfana, dominando l'intera schermata mobile anche se l'utente intende risolvere solo il singolo esercizio che ha toccato nella lista.
* **Correzione concreta:**
  1. Nel pannello anteprima promuovere `[Risolvi]` a **primario assoluto**: `.btn.s.pri` con icona `play` (`height: 32px; padding: 0 18px; background: var(--accent); color: var(--onacc)`).
  2. Spostare `Inizia la raccolta` dentro la card della raccolta attiva (es. `Foglio 3`), rinominandolo contestualmente in `[▶ Continua (6/9)]`. Nella barra filtri superiore rimuovere il pulsante oppure trasformarlo in secondario neutro `[▶ Avvia raccolta]` (`.btn.s`).

---

### 2. Rischio didattico nel Quaderno: svolgimento errato mostrato senza avviso nel corpo nota
* **Gravità:** **MEDIA** (nuovo — osservato su `esercizi-vault-esercizio-scuro-1440.png`)
* **Dove:** `esercizi-vault-esercizio-scuro-1440.png` (`.slot` / blocco `SVOLGIMENTO (A, B)`).
* **Problema osservato:**  
  Nel documento del Quaderno dedicato all'esercizio (`Es. 3 · Sasso dal balcone`), il blocco centrale mostra lo svolgimento dell'utente:
  ```text
  y(t) = h - 1/2 g t^2
  0 = 6,0 - 4,905 t^2 -> t = √(6,0 / 4,905) = 1,11
  x = v_0 t = 8,0 · 1,11 = 8,9 m
  ```
  Queste formule contengono un errore (mancano le unità di misura nei passaggi e lo stato è `Da rifare`). Tuttavia, nel corpo principale della nota non c'è **alcun indicatore visivo di errore**: l'avviso che l'esercizio è da rifare si trova solo nel pannello destro (scheda `Tentativi`). Uno studente che ripassa dal Quaderno mesi dopo rischia di memorizzare formule o passaggi incompleti scambiandoli per la soluzione corretta.
* **Correzione concreta:**
  Se l'ultimo tentativo salvato ha esito `Da rifare` o `Aiutato`, il riquadro `SVOLGIMENTO` deve mostrare un badge di avviso nella sua testata:  
  `<span class="xst xst-redo"><svg class="i"><use href="#i-rotate-ccw"/></svg>Tentativo incompleto · Da rifare</span>` e un filetto sinistro rosso `border-left: 3px solid var(--err);`. Deve inoltre includere un link discreto: `[Vedi correzione nei tentativi ↗]`.

---

### 3. Fraseggio e affollamento nella testata dell'esito foto
* **Gravità:** **MEDIA** (nuovo — osservato su `esercizi-foto-esito-chiaro-1440.png`)
* **Dove:** `esercizi-foto-esito-chiaro-1440.png` (`.res-h`).
* **Problema osservato:**  
  La testata della card esito tenta di conciliare la valutazione qualitativa e lo stato del database accostando:
  `senza aiuti · affidabilità della lettura 0,7 (concordi 0,9 − 2 dubbi)  3 criteri su 4 · nella libreria [↺ Da rifare]`.  
  La dicitura `"3 criteri su 4 · nella libreria [↺ Da rifare]"` risulta sintatticamente slegata in italiano e affolla la riga orizzontale con oltre 90 caratteri di testo eterogeneo, scontrandosi con il titolo `In parte corretto`.
* **Correzione concreta:**
  Suddividere la testata destra su due livelli gerarchici puliti:
  * **Riga superiore:** Badge di stato del database affiancato al punteggio:  
    `Stato registrato: ` `<span class="xst xst-redo"><svg class="i"><use href="#i-rotate-ccw"/></svg>Da rifare</span>` `<span class="fg3">(3 su 4 criteri)</span>`.
  * **Riga inferiore:** Metadati di lettura in corpo minore (`font: 12px var(--font); color: var(--fg3);`):  
    `Affidabilità lettura: 0,7 (2 dubbi risolti) · Nessun aiuto utilizzato`.

---

### 4. Raggiungibilità del pulsante `[Anteprima]` a 760 px dopo lo scroll
* **Gravità:** **MEDIA** (nuovo — osservato su `esercizi-libreria-scuro-760.png`)
* **Dove:** `esercizi-libreria-scuro-760.png` (`.fil` e tabella `.xt`).
* **Problema osservato:**  
  A 760 px le 4 schede delle raccolte sono incolonnate verticalmente (occupando circa 380 px di altezza). La tabella sottostante viene spinta verso il basso. Poiché la barra filtri `.fil` risiede dentro il contenitore a scorrimento `.lib` e non è fissa, non appena l'utente scorre per selezionare l'esercizio 7 o 8, **il pulsante `[Anteprima]` scorre via fuori dallo schermo**. L'utente tocca una riga in fondo alla lista e non ha modo di aprire l'anteprima senza dover ri-scorrere tutta la pagina fino in cima.
* **Correzione concreta:**
  1. Rendere la selezione della riga a 760 px auto-esplicativa: **il tocco su una riga della tabella deve aprire direttamente il cassetto destro** (`.win.d-right`).
  2. In alternativa, fissare la testata della tabella o inserire in ogni riga a schermo ridotto una freccia/icona esplicita `[👁 Anteprima]` o `[▶]` allineata a destra.

---

### 5. Incoerenza persistente dell'intestazione colonna `ORIGINE · FONTE`
* **Gravità:** **MEDIA** (non risolto da Giro 1 — punto 5)
* **Dove:** `esercizi-libreria-scuro-1440.png`, `esercizi-in-corso-chiaro-1440.png` (`.xr.h`).
* **Problema osservato:**  
  L'intestazione unificata recita ancora `ORIGINE · FONTE`.  
  Nella tabella superiore della raccolta compare solo la fonte (`Foglio 3 · p. 1 ↗`), senza alcuna origine. Nella tabella inferiore "Sciolti" compare solo l'origine (`Dal tutor`, `Scritto da me`), senza alcuna fonte. L'utente si trova di fronte a una colonna a doppio nome che non mostra mai entrambi i valori contemporaneamente.
* **Correzione concreta:**
  * Nella tabella della raccolta (dove l'origine è ovvia: sono tutti estratti dal foglio), impostare l'intestazione su **`FONTE`**.
  * Nella tabella degli Sciolti, impostare l'intestazione su **`ORIGINE`**.
  * In alternativa, visualizzare sempre entrambi i dati con una convenzione standard: `[📖 Foglio 3 · p. 1]` per le fonti e `[✨ Tutor]` per quelli generati.

---

### 6. Filtri a capo su due righe a 760 px invece di scorrimento orizzontale
* **Gravità:** **MEDIA** (nuovo — osservato su `esercizi-libreria-scuro-760.png`)
* **Dove:** `esercizi-libreria-scuro-760.png` (`.fil`).
* **Problema osservato:**  
  A 760 px la barra `.fil` usa `flex-wrap: wrap;`. La sequenza di 5 pulsanti (`Raccolte`, `Tipo`, `Stato`, `Origine`, `Anteprima`) satura la larghezza di 760 px e spinge `Inizia la raccolta` su una seconda riga solitaria, mangiando 40 px di altezza verticale e creando disordine visivo.
* **Correzione concreta:**
  Sui breakpoint stretti (`@media (max-width: 900px)`), impostare la barra filtri su una **singola riga a scorrimento orizzontale continuo**:  
  `.fil { flex-wrap: nowrap; overflow-x: auto; padding-bottom: 4px; -webkit-overflow-scrolling: touch; }`.  
  I chip restano compatti e allineati su una sola riga alta 32 px.

---

### 7. Incongruenza matematica nel banner di ingestione in corso
* **Gravità:** **MEDIA** (nuovo — osservato su `esercizi-in-corso-chiaro-1440.png`)
* **Dove:** `esercizi-in-corso-chiaro-1440.png` (`.prog`).
* **Problema osservato:**  
  Il testo recita: `finestra 3 di 5 (40%) · 8 esercizi ritagliati finora`.  
  Se il processo si trova alla "finestra 3 di 5", un utente (o docente di materie STEM) rileva subito l'incongruenza aritmetica: $3/5$ corrisponde al $60\%$, mentre $40\%$ corrisponde a $2/5$. L'interfaccia non chiarisce se le finestre completate siano 2 o 3, trasmettendo un senso di approssimazione nei calcoli.
* **Correzione concreta:**
  Allineare la frazione alla percentuale esatta:  
  Se 2 finestre sono concluse e la 3ª è in corso, scrivere:  
  `finestra 3 di 5 · 40% completato (2/5) · 8 esercizi ritagliati finora`.  
  Se la 3ª è conclusa, scrivere: `finestra 3 di 5 (60%)`.

---

## 3. I 3 interventi che cambiano di più

1. **Promuovere `[Risolvi]` a primario in anteprima e riposizionare `Inizia la raccolta` (Punto 1)**  
   Ripristina il focus dell'interfaccia: l'azione cardine dell'utente quando naviga la tabella è risolvere l'esercizio selezionato, non far partire l'intera raccolta dall'inizio.
2. **Evidenziare gli svolgimenti con errori nel Quaderno (Punto 2)**  
   Evita che il Quaderno di Athena diventi una fonte di studio inaffidabile, separando visivamente le formule corrette da quelle che hanno prodotto uno stato "Da rifare".
3. **Apertura diretta del cassetto Anteprima al tocco della riga a 760 px (Punto 4)**  
   Rende l'interfaccia a schermo ridotto fluida e naturale: toccare un esercizio apre direttamente il suo foglio di lavoro senza costringere a cercare il pulsante in cima alla pagina.

---

## 4. Valutazione delle nuove tavole allegate (ciò che funziona e va preservato)

* **Tavola `opzione-a` (Ingestione diretta A1 vs Vassoio A2):**  
  Il confronto visivo è impeccabile. Il riquadro del toast con `[Annulla]` associato all'albero aggiornato in tempo reale dimostra visivamente l'estrema superiorità di **A1**: zero burocrazia per lo studente e sicurezza garantita dalla cartella isolata `Dalle fonti` e dal ripristino immediato. Va preservata esattamente così.
* **Tavola `vault-esercizio` (Oggetto Esercizio nel Quaderno):**  
  L'integrazione è eccellente: il blocco `CONSEGNA` con il testo ritagliato dalla fonte (e il badge di convalida del motore), unito alla scheda laterale `Tentativi` con cronologia e miniature delle foto, sancisce la perfetta convergenza tra archivio documentale e pratica attiva. Applicando l'avviso di sicurezza sul blocco svolgimento (Punto 2), il componente è pronto per la produzione.
