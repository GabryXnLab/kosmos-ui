# Revisione Senior UI/UX — Athena Quaderno-Vault (`V-03`)

Ho esaminato nel dettaglio le **otto tavole HTML** (`quaderno.html`, `grafo-globale.html`, `grafo-locale.html`, `atomici.html`, `formulario-viste.html`, `lavagna.html`, `palette-salva.html`, `stati-salute.html`), i file di piano e brief (`piano-agy.md`, `BRIEF.md`), nonché le **15 catture allegate** (temi scuro e chiaro a 1440 px e viste a 760 px).

L'impianto generale è di **altissimo livello**: il linguaggio visivo *Studio Astronomico Tattile* si integra con naturalezza nei vincoli rigorosi di GPUI Linux (zero sfocature, superfici a salti costanti di luminosità OKLCH, gradienti zenitali, sagome vettoriali `PathBuilder`). Tuttavia, sono presenti incongruenze nel guscio comune, sovrapposizioni critiche nel grafo e alcune asimmetrie di stato che vanno corrette prima della presentazione al proprietario.

---

## 1. Elenco dei problemi ordinati per impatto sull'utente

---

### GRAVITÀ ALTA

#### 1. Incoerenza nella Rail laterale: voce «Studio» attiva anziché «Quaderno» e icona errata
* **Dove**: Tutte le 8 tavole HTML (`quaderno.html:341`, `atomici.html`, `formulario-viste.html`, `grafo-globale.html`, `grafo-locale.html`, `lavagna.html`, `palette-salva.html`, `stati-salute.html` in `.rail`) e relative catture a 1440/760 px.
* **Problema osservato**: In tutte le tavole la voce attiva nella rail è `<a class="nav" aria-current="page" href="studio-v3.html" title="Studio">` con l'icona `#i-graduation-cap` (il tocco di laurea dello Studio di Athena v2). La voce **Quaderno** non compare affatto come elemento attivo: l'utente che si trova nel Quaderno-Vault vede evidenziata la sezione "Studio". Inoltre, sulla voce Ripasso compare un contatore testuale `Ripasso · 23` anziché il puntino `--warn` previsto dal piano per la rail compatta.
* **Correzione concreta**:
  1. Sostituire nella rail il nodo attivo con:
     ```html
     <a class="nav" aria-current="page" href="quaderno.html" title="Quaderno">
       <svg class="i" aria-hidden="true"><use href="#i-notebook"/></svg>Quaderno
     </a>
     ```
     (utilizzando il simbolo `#i-notebook` o `#i-library` già presente nella defs SVG).
  2. Rimuovere `aria-current="page"` dalla voce Studio.
  3. Sulla voce Ripasso, sostituire il badge testuale con un micro-pallino di notifica:
     `<span class="nav-dot" style="width:6px; height:6px; border-radius:50%; background:var(--warn); margin-left:auto;"></span>`.

---

#### 2. Grafo Globale: collisione delle etichette testuali con archi e bordi delle cartelle
* **Dove**: `grafo-globale.html` / `catture/grafo-globale-padronanza-scuro-1440.png` e `grafo-globale-padronanza-chiaro-1440.png` (settori *Fisica 1 / Dinamica*, *Analisi 1 / Studio di funzione*, *Geometria*).
* **Problema osservato**: Nonostante la regola di budget per il LOD semantico ($\le 35$ etichette contemporanee), molte etichette collidono direttamente con la geometria del grafo:
  - L'etichetta `Formulario Dinamica` è sovrapposta al bordo superiore del riquadro `DINAMICA · 31`.
  - La formula `F = m a` tocca l'angolo superiore destro dello stesso riquadro.
  - L'etichetta `Concavità e flessi` si trova esattamente a cavallo del corridoio vuoto tra Fisica 1 e Analisi 1, intersecata da due archi inter-materia.
  - Il super-nodo `Termodinamica 16` è trafitto in pieno da un arco arancione `--r-richiede`.
  - In Analisi 1, l'etichetta `Studio di funzione` ha un arco continuo che attraversa le lettere del testo.
  - In Geometria, `Nucleo e immagine` è circondata da 5 archi che ne tagliano il testo.
  - Nel tema chiaro (`grafo-globale-padronanza-chiaro-1440.png`), i nodi privi di sfondo opaco si confondono con il fondo `#F5F7FA`, riducendo la leggibilità dei contorni.
* **Correzione concreta**:
  1. Inserire sotto ogni etichetta testuale visibile un rettangolo di mascheramento opaco SVG:
     `<rect x="..." y="..." width="..." height="18" rx="4" fill="var(--bg)" stroke="var(--line2)" stroke-width="1"/>`, con padding orizzontale di `6px`.
  2. Spostare `Formulario Dinamica` verso il basso di `14px` all'interno della cartella; spostare `Concavità e flessi` verso il basso di `28px` all'interno dell'involucro di Analisi 1 (`y: 580px` invece di `y: 520px`).
  3. Deviare gli archi inter-materia con curve di Bézier cubiche che lascino liberi i super-nodi `Termodinamica` e `Serie numeriche` di almeno `16px` di margine.

---

#### 3. Grafo Globale: l'HoverCard d'anteprima copre il nodo selezionato
* **Dove**: `grafo-globale.html` / `catture/grafo-globale-hover-scuro-1440.png` (`.hover-card` centrata su `Moto parabolico`).
* **Problema osservato**: Quando l'utente posiziona il cursore su `Moto parabolico`, la scheda d'anteprima (`360×240px`) viene ancorata direttamente con il baricentro sopra le coordinate $(x, y)$ del nodo. Di conseguenza, il nodo stesso, il suo anello di padronanza (`78%`), il feedback luminoso di selezione e l'origine dei 12 archi incidenti vengono completamente nascosti dalla scheda. L'utente perde il feedback visivo dell'elemento su cui ha fatto hover.
* **Correzione concreta**:
  Posizionare l'HoverCard con uno scostamento polare o cartesiano calcolato:
  - Ancoraggio predefinito: `top: calc(y - 250px); left: calc(x + 18px);` (sopra e a destra del nodo) con un indicatore di ancoraggio/freccia orientato verso $(x, y)$.
  - Inversione dinamica (flip): se $y < 280\text{px}$, posizionare sotto (`top: calc(y + 24px)`); se $x > 1050\text{px}$, posizionare a sinistra (`left: calc(x - 378px)`). Il nodo e il suo alone circolare devono rimanere visibili al 100%.

---

#### 4. Disallineamento strutturale dei percorsi briciole (Breadcrumb) e del contatore di salute
* **Dove**: `palette-salva.html:340`, `stati-salute.html:340` a confronto con `quaderno.html:340`, `atomici.html:340`, `grafo-globale.html:340`.
* **Problema osservato**:
  - In `palette-salva.html` e `stati-salute.html`, il percorso inizia con `Studio › Quaderno › ...`.
  - Nelle altre 6 tavole, il percorso inizia direttamente con `Quaderno › ...`.
  - In `palette-salva.html`, la cartella `Cinematica` scompare dal percorso (`Fisica 1 › Moto parabolico`).
  - In `palette-salva.html` e `stati-salute.html`, il contatore di salute in testata è un'icona a cuore con numero `7`, mentre in `quaderno.html` e `atomici.html` è una pillola con icona attività `[~ 4 da sistemare]`, e in `formulario-viste`, `grafo-globale`, `grafo-locale`, `lavagna` è del tutto assente.
* **Correzione concreta**:
  1. Standardizzare la radice del breadcrumb ovunque su `Quaderno › [Materia] › [Cartella] › [Oggetto]`. Rimuovere il prefisso `Studio ›`.
  2. Ripristinare in tutte le 8 tavole il pulsante coerente in `.tb-right`:
     ```html
     <button class="hbd" title="Salute del vault: 4 da sistemare" onclick="location.href='stati-salute.html#salute'">
       <svg class="i sm" aria-hidden="true"><use href="#i-activity"/></svg>
       <span class="t">4 da sistemare</span>
     </button>
     ```
     (oppure `7 da sistemare`, purché il conteggio sia sincronizzato con le proposte diagnostiche della Tavola 8).

---

### GRAVITÀ MEDIA

#### 5. Oggetto Equazione: duplicazione e discrepanza della sezione «Usata in»
* **Dove**: `atomici.html` / `catture/atomici-equazione-scuro-1440.png` (Colonna centrale vs Colonna destra).
* **Problema osservato**:
  Nella parte inferiore della scheda centrale compaiono due sezioni:
  - `▾ INCORPORAMENTI STRUTTURALI (2)`: *Moto parabolico*, *Formulario Cinematica*.
  - `▾ ✨ APPLICAZIONI CALCOLATE DAL CAS (2)`: *Es. 4.2 Tiro del cannone*, *Lancio dal balcone*.
  Contemporaneamente, il pannello laterale destro (largo 340 px) ha aperta la scheda `Usata in 6` che riporta gli stessi elementi, ma con dati diversi:
  - `INCORPORAMENTI STRUTTURALI (3)` (include anche *Lavagna · Moto 2D*, assente al centro).
  - `CITATA (1)` (*Gittata e angolo ottimo*, assente al centro).
  Avere due elenchi identici per il 70% affiancati nella stessa schermata genera ridondanza cognitiva; la differenza nei conteggi (4 al centro vs 6 a destra) crea confusione sulla completezza dei dati.
* **Correzione concreta**:
  A finestra intera (1440 px), quando il pannello laterale è aperto, eliminare l'elenco esteso in calce al documento centrale e sostituirlo con una fascia compatta:
  `<div class="ref-summary">Usata in 6 oggetti del vault · <a href="#p-right">Vedi dettagli nel pannello laterale →</a></div>`.
  Mantenere l'elenco espanso al centro solo quando il pannello destro è chiuso o in modalità compatta a 760 px, sincronizzando tutti e 6 i riferimenti.

---

#### 6. Grafo Locale Radiale: contrasto insufficiente sui nodi di anello 3 e in spotlight
* **Dove**: `grafo-locale.html` / `catture/grafo-locale-hover-scuro-1440.png` e `grafo-locale-profondita-3-scuro-1440.png`.
* **Problema osservato**:
  1. Durante l'hover su un nodo (es. *Equazione della traiettoria*), i nodi non connessi vengono attenuati a un'opacità eccessivamente bassa: testi come `Limite del rapporto incrementale`, `Seno e coseno di θ`, `Resistenza dell'aria` scendono a un contrasto di circa `1.4:1` su fondo `#0E1117`, risultando impercettibili.
  2. Anche a riposo nella vista a profondità 3, le etichette dell'anello esterno usano `10.5px` in `--fg3` (`#7E8698`): la dimensione minuta unita al tratto sottile affatica la lettura.
  3. Le etichette di relazione attorno al nodo focale (*richiede*, *incorpora*, *contraddice*, *applica*, *esempio-di*) sono ammassate entro un raggio di 35 px dal centro, sovrapponendosi quasi tra loro.
* **Correzione concreta**:
  1. Impostare un valore minimo di opacità per i nodi attenuati in spotlight: `opacity: 0.32` anziché `0.12`.
  2. Sull'anello 3, elevare la dimensione del testo a `12px` e applicare `--fg2` (`#A7AEBD`, contrasto `7.9:1`).
  3. Posizionare le pillole delle relazioni al 50% della lunghezza dell'arco radiale (raggio di circa `55..60px` dal centro), distanziandole angolarmente l'una dall'altra.

---

#### 7. Oggetto Simulazione: assenza di manopole o controlli per la modifica dei parametri
* **Dove**: `atomici.html` / `catture/atomici-simulazione-chiaro-1440.png` (`Pendolo semplice`).
* **Problema osservato**: Mentre nell'oggetto Grafico sono presenti due slider interattivi vivi per variare $v_0$ e $\theta$, nella Simulazione i parametri fisici sono stampati come etichette statiche (`L = 1,20 m`, `θ₀ = 15,0°`, `m = 0,50 kg`, `g = 9,81 m/s²`). Lo studente non ha alcun appiglio visivo per modificare la lunghezza del pendolo o l'angolo iniziale e osservare la variazione del periodo $T$ e dell'energia $E$.
* **Correzione concreta**:
  Trasformare i valori in controlli numerici stepper/chip interattivi:
  ```html
  <div class="param-chip"><span class="k">L</span><input type="number" value="1.20" step="0.1" min="0.1" max="5.0"><span class="u">m</span></div>
  <div class="param-chip"><span class="k">θ₀</span><input type="number" value="15.0" step="1" min="1" max="80"><span class="u">°</span></div>
  <button class="btn xs ghost" title="Reimposta valori predefiniti">↺ Reset</button>
  ```
  Altezza chip `28px`, raggio `var(--r-xs)` (`9px`), sfondo `--raised`.

---

#### 8. Vassoio «Da sistemare»: pulsante d'azione assente sulla proposta «Blocchi sbiaditi»
* **Dove**: `stati-salute.html` / `catture/stati-salute-salute-scuro-1440.png` (Card 5).
* **Problema osservato**: Nelle schede di proposta diagnostica, le card 1, 2, 3 e 4 offrono tutte bottoni d'azione chiari e diretti (`[✓ Sostituisci con incorporamento]`, `[+ Crea nota]`, `[Sposta in Oscillazioni]`). La card 5 (*Blocchi sbiaditi: 2 dimostrazioni in «Teorema di Gauss»*, freschezza 32%) mostra solo la barra di progressione ma è priva di qualsiasi pulsante d'azione, lasciando il flusso interrotto.
* **Correzione concreta**:
  Aggiungere in basso a destra nella card il bottone d'azione primaria come richiesto dal piano:
  ```html
  <button class="btn s" style="background:var(--warn-soft); color:var(--warn); border:1px solid color-mix(in srgb, var(--warn) 35%, transparent);">
    <svg class="i sm" aria-hidden="true"><use href="#i-graduation-cap"/></svg> Ripassa ora (3 min)
  </button>
  ```

---

#### 9. Lavagna: contrasto cromatico debole di frecce e pillole nel tema chiaro
* **Dove**: `lavagna.html` / `catture/lavagna-lavagna-chiaro-1440.png`.
* **Problema osservato**: Nel tema chiaro, il canvas della lavagna usa lo sfondo `--desk` (`#DCE1EA`). Su questa base:
  - Il tratto tratteggiato in oro antico della relazione `✨ applica (CAS)` (`#966C10`) raggiunge un contrasto di appena `2.6:1`.
  - La freccia punteggiata grigia per `vedi` si confonde con la griglia dei punti del canvas.
  - La pillola `[vedi]` (fondo bianco con testo grigio `--fg3` `#6B7384`) appare slavata e poco visibile.
  - Il perimetro tratteggiato del gruppo `GRUPPO 1 · PREREQUISITI VETTORIALI` risulta quasi invisibile.
* **Correzione concreta**:
  1. Per la tela della lavagna nel tema chiaro, utilizzare per `--desk` una tonalità leggermente più luminosa e neutra (`#E8EDF5`).
  2. Nei connettori del tema chiaro: scurire `--gold` a `#7D5705` (contrasto $\ge 4.5:1$); aumentare lo spessore delle linee da `1.4px` a `1.8px`.
  3. Assegnare alle pillole delle relazioni un bordo netto `1px solid var(--line2)` e testo in `var(--fg)` (`#111520`).

---

#### 10. Incoerenza nel piè di pagina dell'Albero tra le diverse tavole
* **Dove**: `formulario-viste.html` e `lavagna.html` a confronto con `quaderno.html`, `atomici.html`, `stati-salute.html`.
* **Problema osservato**:
  - In `quaderno.html` e `atomici.html`, il fondo dell'albero mostra le tre righe fisse di navigazione: `Segnalibri (4)`, `Da sistemare [4]`, `Cestino (3)`.
  - In `formulario-viste.html` e `lavagna.html`, queste tre righe spariscono, sostituite da una semplice barra di stato: `300 oggetti · 4 gruppi [icona cestino]`.
  - In `stati-salute.html`, compaiono solo `Da sistemare 7` e `Cestino 3`, mentre mancano i Segnalibri.
* **Correzione concreta**:
  Unificare la testata e il piede del componente `TreeView` su tutte le schermate: conservare sempre le tre righe di servizio standard (`Segnalibri`, `Da sistemare`, `Cestino`) con i relativi badge numerici.

---

### GRAVITÀ BASSA

#### 11. Troncamento prematuro nel titolo della scheda incorporata
* **Dove**: `quaderno.html` / `catture/quaderno-collegamenti-scuro-1440.png` (Embed 2).
* **Problema osservato**: Nella barra dell'incorporamento dell'Equazione compare: `Equazione della traiettoria incorporato da Fisica 1 / Cinema...`. La parola "Cinematica" è tagliata con ellissi nonostante a destra vi siano oltre `180px` di spazio libero prima del badge `✓ Verificata dal CAS`.
* **Correzione concreta**: In `.embed-h .path`, rimuovere la limitazione rigida `max-width: 140px;` e impostare `max-width: 280px; flex-shrink: 1;`.

#### 12. Barra di navigazione mockup interna visibile nelle catture
* **Dove**: `palette-salva.html`, `stati-salute.html` (in cima al canvas).
* **Problema osservato**: Nelle catture compare la barra orizzontale di test `TAVOLA 7: Apri veloce | Ricerca per formula ...` sopra il telaio della finestra `.win`. Sebbene comoda per il collaudo, altera l'altezza complessiva della finestra rispetto alle specifiche di 900 px.
* **Correzione concreta**: Spostare la barra di navigazione demo in posizione fissa in basso o nasconderla automaticamente quando è presente l'ancora `#fermo` per gli screenshot ufficiali.

#### 13. Discrepanza nei conteggi degli oggetti per materia
* **Dove**: Sezioni Materia nell'albero (`Fisica 1: 118`, `Analisi 1: 112`, `Geometria: 74` in `quaderno.html` vs `Fisica 1: 84`, `Geometria: 96` in `formulario-viste.html` vs `Fisica 1: 142` in `stati-salute.html`).
* **Problema osservato**: Sebbene il totale sia sempre di circa 300 oggetti, la ripartizione tra materie oscilla tra le tavole.
* **Correzione concreta**: Allineare ovunque i conteggi delle materie al preset canonico stabilito nel piano: **Fisica 1: 118**, **Analisi 1: 112**, **Geometria: 74** (totale: 304).

#### 14. Dettaglio grammaticale nella scheda backlink
* **Dove**: `quaderno.html` / `catture/quaderno-collegamenti-scuro-1440.png` (Backlink 2).
* **Problema osservato**: Il testo recita: `Caso particolare della [[Moto parabolico]]...`. Trattandosi di un moto, la preposizione articolata femminile stride.
* **Correzione concreta**: Rettificare il testo dimostrativo in: `Caso particolare del [[Moto parabolico]]...`.

---

## 2. Valutazione di fattibilità in GPUI Linux

Tutti i componenti e gli stili adottati nei mockup rispettano i vincoli tecnici di `gpui` e `kosmos`:
1. **Nessun effetto di sfocatura (`blur` / `backdrop-filter`)**: I veli modali sotto la palette `Ctrl+K` e sotto i dialoghi usano tinte piatte traslucide ad alfa fisso (`#090B108C`), perfettamente gestibili senza sovraccaricare il compositor X11/Wayland.
2. **Nessun gradiente radiale o conico**: Gli aloni e i raggruppamenti del grafo sono realizzati tramite rettangoli stondati (`GroupHull`) con trasparenza tenue al 4% e anelli concentrici SVG discreti, entrambi traducibili in primitive `PathBuilder` native.
3. **Grafici, formule e simulazioni**: L'integrazione di tracciati vettoriali 2D (parabola balistica, pendolo con asta graduata e vettori cartesiani) e formule tipografate serif matematiche (`STIX Two Math`) mappa direttamente sulle capacità di `athena-typeset` e `athena_export::scene_svg`.
4. **Budget prestazioni (Regola D32 $\le 4\text{ ms}$)**: La potatura semantica delle etichette del grafo a $\le 35$ elementi visibili e la chiusura delle cartelle dense in super-nodi compatti garantiscono che il grafo da ~300 nodi non saturi il budget di calcolo per fotogramma durante pan e zoom.

---

## 3. I 3 interventi che cambiano di più

1. **Unificazione del Guscio (Rail, Breadcrumb e Pillola di Salute del Vault)**:
   Attivare nella rail l'elemento `Quaderno` con icona notebook dedicata (disattivando lo stato di pagina corrente su "Studio"), eliminare il prefisso non coerente `Studio ›` dai breadcrumb e inserire in modo uniforme il pulsante `[🩺 4 da sistemare]` nella barra superiore di tutte le 8 tavole.
2. **Disincaglio del Grafo Globale (Mascheramento Etichette e Offset dell'HoverCard)**:
   Applicare il rettangolo di mascheramento sullo sfondo delle etichette dei nodi per eliminare l'intersezione visiva con gli archi del grafo, spostare le etichette in collisione con i bordi delle cartelle e posizionare l'HoverCard lateralmente al nodo per non oscurare l'oggetto in esame.
3. **Eliminazione delle Ridondanze e Sincronizzazione Dati negli Oggetti Atomici e nelle Viste**:
   Rimuovere la duplicazione della lista "Usata in" in calce al foglio dell'Equazione quando il pannello laterale è visibile, sincronizzare a 6 i riferimenti mostrati e dotare la simulazione del pendolo di parametri editabili in tempo reale ($L, \theta_0$).

---

## 4. Ciò che funziona già e va preservato

- **Il Sistema dei 15 Tipi (`--k-*`) e delle 9 Relazioni (`--r-*`)**: La tripla codifica (colore, sagoma geometrica del nodo e icona Lucide) offre un'identificazione immediata e accessibile degli oggetti, distinguendosi nettamente dai grafi indifferenziati di Obsidian o Roam.
- **Le Connessioni Calcolate dal CAS (`LinkOrigin::Computed`)**: La resa grafica degli archi tratteggiati in oro antico con badge `[✨ Calcolato dal CAS]` e prova algebrica ispezionabile è una soluzione visiva originale e di grande valore scientifico.
- **La Ricerca per Equivalenza nella Palette `Ctrl+K`**: Il riconoscimento commutativo delle formule ($a^2+b^2 \equiv b^2+a^2$) con il callout contestuale *"Perché combacia"* concretizza la visione di Athena in modo elegante e fruibile.
- **La Griglia a Schede e la Bacheca Kanban nella Vista**: Le miniature vive calcolate dal motore (curve SVG reali, diagrammi fisici e formule centrate) all'interno delle schede di ripasso offrono un colpo d'occhio didattico impeccabile.
- **L'Adattamento Responsivo a 760 px**: La transizione dell'albero e del pannello destro in cassetti laterali retrattili preserva la piena leggibilità del testo e delle formule anche su schermi compatti.

---

## 5. Giudizio finale

> **Le tavole sono pronte per l'approvazione del proprietario?**
> 
> **SÌ, CON RISERVA di applicare le correzioni sopra indicate prima del merge del codice.**
> 
> La qualità grafica, la densità informativa e la coerenza con il linguaggio *Athena v2* sono indiscutibili: non sembrano mockup generici o template web, ma un vero strumento desktop accademico di precisione. Applicando i ritocchi al guscio della rail, ripulendo le sovrapposizioni del grafo globale e sincronizzando le liste delle relazioni, la suite sarà impeccabile e pronta per il passaggio alla fase implementativa in Kosmos/GPUI.
