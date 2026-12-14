# Risposte grezze di agy (secondo giro, Flash)

## g1
### `oggi-scuro-1440`

- [ALTA] Sovraffollamento di CTA primarie nella colonna destra (Sidebar: Dubbi OCR e Piano) → Eliminare il blu solido `#2563eb` dai bottoni secondari; riservare la CTA primaria solo a `Inizia ora`. Per i tasti `Conferma «1»` nei dubbi OCR usare stile secondario: `background: #1e2433; border: 1px solid #3b82f6; color: #60a5fa; height: 28px; padding: 0 10px; font-size: 12px; border-radius: 6px;`.
- [ALTA] Contrasto insufficiente sui micro-testi e label assi (Card KPI e Grafici) → Testi come `ultimi 14 giorni` e le date degli assi (`17 set`, `1 ott`) scendono sotto il rapporto 3:1 sul fondo scuro. Portare il testo secondario da `#475569` a `color: #94a3b8; font-size: 12px;` e i label SVG a `fill: #64748b; font-size: 11px; font-variant-numeric: tabular-nums;`.
- [MEDIA] Effetto arcobaleno frammentato nel widget "Briefing 7 giorni" (Griglia inferiore) → Le card interne usano sfondi e bordi saturi differenti per ogni categoria (viola, blu, giallo, rosso), creando disordine visivo. Uniformare lo sfondo a `background: #131722; border: 1px solid #1f2737; border-radius: 6px;` e indicare il tipo di impegno tramite un singolo bordo sinistro colorato: `border-left: 2px solid var(--category-color); padding-left: 8px;`.
- [MEDIA] Disallineamento e incoerenza stilistica dei badge numerici (Rail vs Sidebar) → Il badge `23` nel rail è un'ellisse marrone scuro, mentre nella sidebar i contatori usano verde, ambra e ciano. Creare una regola badge unificata per GPUI: `height: 18px; min-width: 18px; padding: 0 6px; border-radius: 9999px; font-size: 11px; font-weight: 600; line-height: 18px; background: #1e293b; color: #cbd5e1;`.
- [BASSA] Glow d'angolo e ombre diffuse nell'Hero Card (Compatibilità GPUI) → Evitare gradienti radiali decorativi e ombre con alto raggio di sfocatura vietati in GPUI. Convertire in gradiente lineare discreto: `background: linear-gradient(180deg, #151a26 0%, #10141d 100%); border: 1px solid #232c3d; box-shadow: 0 1px 2px rgba(0,0,0,0.4); border-radius: 12px;`.

---

### `oggi-chiaro-1440`

- [ALTA] Perdita di contrasto nell'AppShell e Search Input (Titlebar e Rail) → L'input di ricerca è quasi invisibile su sfondo bianco e il divisore del rail manca di definizione. Applicare al campo di ricerca: `background: #ffffff; border: 1px solid #cbd5e1; box-shadow: 0 1px 2px rgba(0,0,0,0.05); color: #0f172a; border-radius: 8px; height: 32px;` e segnare la separazione rail con `border-right: 1px solid #e2e8f0;`.
- [ALTA] Asimmetria di sfondo tra le card della colonna destra (Sidebar) → "Piano di oggi" è racchiuso in un contenitore grigio topo (`#eef2f6`), mentre "Dubbi", "Lavori" ed "Esami" poggiano su card bianche isolate `#ffffff`. Uniformare tutte le sezioni a card bianche coerenti: `background: #ffffff; border: 1px solid #e2e8f0; border-radius: 12px; box-shadow: 0 1px 3px rgba(0,0,0,0.04); padding: 16px; margin-bottom: 12px;`.
- [MEDIA] Tonalità pastello "candy" nel Briefing 7 giorni (Griglia inferiore) → Gli sfondi colorati saturi (rosa, verde menta, azzurro) fanno apparire l'interfaccia giocosa e poco professionale. Portare i blocchi evento a fondo neutro: `background: #ffffff; border: 1px solid #e2e8f0; border-radius: 6px;` con badge categoria compatto a contrasto: `font-size: 10px; font-weight: 600; text-transform: uppercase; color: #64748b;`.
- [MEDIA] Basso contrasto nei badge di stato e delta (KPI e Dubbi OCR) → Il testo arancione su fondo crema nei badge `62%`/`71%` e il verde dei delta risultano sbiaditi alla luce. Correggere per accessibilità WCAG AA: per avviso usare `background: #fef3c7; color: #92400e; border: 1px solid #fde68a;`, per incremento positivo `background: #dcfce7; color: #166534; border: 1px solid #bbf7d0;`.
- [BASSA] Stato attivo slavato nel Rail di navigazione (Navigazione sinistra) → La voce "Oggi" selezionata usa un azzurro chiaro piatto che manca di gerarchia desktop. Sostituire con: `background: #f1f5f9; color: #0f172a; font-weight: 600; border-radius: 6px;` e barra di accento laterale `position: absolute; left: 4px; width: 3px; height: 16px; background: #2563eb; border-radius: 2px;`.

---

### `materie-schede-scuro-1440`

- [ALTA] Bug di sovrapposizione testo nel footer della card Fisica 1 (Card Grid) → I pill `6 fonti`, `3 ripassissa` e il testo `+ F... 9 CFU` collidono sovrapponendosi graficamente. Rimuovere posizionamenti assoluti sui singoli elementi e applicare al footer della card: `display: flex; align-items: center; justify-content: space-between; gap: 8px; width: 100%; border-top: 1px solid #1e2638; padding-top: 10px; margin-top: auto;` con gruppo sinistro `display: flex; gap: 6px; flex-wrap: wrap;`.
- [ALTA] Dissonanza cognitiva nei giorni all'esame (Card Materia vs Sidebar Esami) → La card di Analisi 1 mostra in grande `15 giorni`, mentre l'header e la sidebar indicano entrambi `27 giorni` (stessa incongruenza per Fisica: 19 vs 36). Se il conteggio della card riguarda una prova parziale, esplicitarlo senza ambiguità nel label: `font-size: 11px; text-transform: uppercase; color: #94a3b8; content: "PROVA PARZIALE";` oppure sincronizzare il dato a `27 giorni`.
- [MEDIA] Gradienti radiali decorativi d'angolo nelle card (Compatibilità GPUI) → Gli aloni colorati dietro le icone violano i vincoli GPUI e rischiano banding visivo. Sostituire con card pulite stile Linear: `background: #11151f; border: 1px solid #1e2638; border-radius: 12px;` limitando il colore d'identità a icona SVG, ring di progresso e tracciato dell'andamento (`stroke: #3b82f6; stroke-width: 2px; fill: none;`).
- [MEDIA] Duplicazione superflua dell'azione "Nuova materia" (Header e Card Grid) → Il bottone primario `+ Nuova materia` in alto a destra rende ridondante e ingombrante la card vuota slot 5. Sostituire la card vuota con un placeholder minimale a fine lista: `border: 1px dashed #242e42; border-radius: 12px; height: 72px; display: flex; align-items: center; justify-content: center; gap: 8px; color: #64748b; font-size: 13px; cursor: pointer;`.
- [BASSA] Segmented control dei filtri non standard (Header ordinamento) → I tasti `Prossimo esame | Padronanza | Nome` usano un pill nero isolato affiancato da testo grigio grezzo. Adottare la segmentazione standard: `display: inline-flex; background: #131722; border: 1px solid #232d3f; border-radius: 8px; padding: 2px; gap: 2px;` con tab attivo: `background: #232d3f; color: #f8fafc; border-radius: 6px; padding: 4px 10px; font-size: 12px; font-weight: 500;`.

---

### `materie-schede-chiaro-1440`

- [ALTA] Bug di collisione testo footer persistente (Card Fisica 1) → Identico accavallamento visivo di tag e crediti presente anche nel tema chiaro. Applicare al contenitore: `display: flex; align-items: center; justify-content: space-between; gap: 8px;` e forzare sui pill interni: `white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 110px;`.
- [ALTA] Sfondi sfumati color pastello su tutta la card (Card Grid) → I gradienti integrali pesca, menta e glicine abbassano il contrasto del testo e fanno apparire il software un giocattolo. Portare le card a standard Vercel light: `background: #ffffff; border: 1px solid #e2e8f0; border-radius: 12px; box-shadow: 0 1px 2px rgba(0,0,0,0.04);`. Il colore della materia va limitato al box icona: `background: #eff6ff; color: #2563eb; width: 36px; height: 36px; border-radius: 8px; display: grid; place-items: center;`.
- [MEDIA] Segmented control con bottone attivo scuro decontestualizzato (Header filtri) → La linguetta attiva `#475569` è troppo pesante rispetto allo sfondo chiaro circostante. Riformattare la control bar: contenitore `background: #e2e8f0; border-radius: 8px; padding: 2px; display: inline-flex; gap: 2px;`, voce attiva `background: #ffffff; color: #0f172a; font-weight: 600; box-shadow: 0 1px 2px rgba(0,0,0,0.08); border-radius: 6px; padding: 4px 12px; font-size: 12px;`, inattive `color: #64748b; padding: 4px 12px; font-size: 12px;`.
- [MEDIA] Mancata coerenza cromatica nei badge data laterali (Sidebar Prossimi esami) → I blocchi data (`DIC 9`, `DIC 18`, `GEN 14`, `FEB 2`) sono tutti blu chiaro fisso, mentre le barre di progresso vicine usano il colore della materia. Rendere i calendarietti neutri e rigorosi: `background: #f1f5f9; border: 1px solid #e2e8f0; color: #334155; font-variant-numeric: tabular-nums; border-radius: 6px; padding: 4px 8px;` lasciando l'identità cromatica solo alla barra `height: 4px; border-radius: 2px;`.
- [BASSA] Barba di pill informativi slegati sotto il titolo (Header Materie) → I 4 pill colorati ("4 materie attive", "24 fonti", ecc.) caricano inutilmente l'inizio pagina. Convertire in riga metrica tipografica Raycast: `display: flex; gap: 16px; font-size: 12px; color: #64748b; margin-top: 6px;` separati da punto mediano (`·`), riservando il colore ambra solo al counter di allerta: `span.alert { color: #d97706; font-weight: 600; }`.

---

### `materie-dettaglio-scuro-1440`

- [ALTA] Sovraccarico cognitivo nei 5 box KPI orizzontali (Sotto-hero) → Cinque card dense affiancate con micro-testi a 3 righe (`16 6 solidi`, `7 3 oggi`, `9 2 manoscritte`) affaticano la scansione. Ridurre a 4 card con chiara gerarchia: contenitore `padding: 12px 14px; background: #131722; border: 1px solid #1f2737; border-radius: 8px;`, label superiore `font-size: 11px; text-transform: uppercase; color: #64748b; letter-spacing: 0.05em;`, numero primario `font-size: 20px; font-weight: 600; color: #f8fafc; font-variant-numeric: tabular-nums;`, dettaglio inferiore `font-size: 11px; color: #94a3b8;`.
- [ALTA] Taglio visivo e schiacciamento del pulsante "Aggiungi PDF" (Colonna Fonti) → L'ultima voce della lista fonti è troncata a metà e il bottone CTA inferiore si incolla al bordo inferiore del pannello. Rendere il pannello flex a scroll controllato: contenitore `display: flex; flex-direction: column; height: 100%;`, lista con overflow `flex: 1; overflow-y: auto; padding-right: 4px;`, e fissare la CTA a fondo lista: `margin-top: 12px; width: 100%; height: 36px; border: 1px dashed #334155; border-radius: 8px; color: #94a3b8; font-size: 12px; justify-content: center;`.
- [MEDIA] Conflitto e duplicazione di azioni primarie nell'Hero (Header corso) → Tre bottoni orizzontali adiacenti creano confusione e `+ Aggiungi fonte` duplica la CTA del pannello Fonti sottostante. Rimuovere `+ Aggiungi fonte` dall'hero e mantenere due sole azioni proporzionate: primaria `background: #3b82f6; color: #ffffff; height: 32px; border-radius: 6px; font-size: 13px; font-weight: 500; padding: 0 14px;` e secondaria `background: transparent; border: 1px solid #334155; color: #e2e8f0; height: 32px; border-radius: 6px; font-size: 13px; padding: 0 14px;`.
- [MEDIA] Nodi dell'albero poco scansionabili (Mappa dei concetti) → I nodi combinano etichette compatte con una barretta inferiore sottile poco leggibile (`Continuità 80%`). Strutturare i nodi come card minimal ad alto contrasto: `background: #11151f; border: 1px solid #242e42; border-radius: 8px; padding: 8px 12px; min-width: 120px; display: flex; justify-content: space-between; align-items: center; gap: 8px;`. Per il nodo attivo "DA STUDIARE", sostituire il tratteggio con un perimetro pieno ambra: `border: 1px solid #f59e0b; box-shadow: 0 0 0 1px #f59e0b;`.
- [BASSA] Posizionamento fluttuante del pill data esame (Hero destro) → Il pill `Esame mer 9 dicembre · fra 27 giorni` è sospeso in modo disgiunto sotto il donut chart. Spostarlo nel blocco metadati a sinistra, sotto al titolo: `display: inline-flex; align-items: center; gap: 6px; margin-top: 8px; color: #f59e0b; font-size: 12px; font-weight: 500;`, liberando il quadrante di destra per le sole percentuali.

---

### I 3 interventi che cambiano di più (maggior impatto)

1. **Risoluzione delle fragilità di layout e prevenzione collisioni (Box Model)**  
   Correggere immediatamente il layout flex/grid del footer delle card in "Materie" e la gestione dello scroll nel pannello "Fonti" in dettaglio. Niente distrugge la percezione di "app nativa pro" quanto testi collisi e pulsanti tagliati dal bordo del contenitore.

2. **Adozione di un Design Token System rigoroso stile Linear/Vercel (No gradienti candy, No glow spuri)**  
   Eliminare i fondi colorati pastello nel tema chiaro e i glow radiali sfumati nel tema scuro (incompatibili con GPUI). Adottare card a fondo neutro (`#ffffff` in chiaro, `#11151f` in scuro), con bordi netti da `1px solid var(--border)` e accenti cromatici circoscritti unicamente a icone, gauge e linee di andamento.

3. **Razionalizzazione gerarchica delle CTA e sincronizzazione dei dati chiave**  
   Limitare a una sola CTA primaria con sfondo pieno per blocco visivo (evitando la dispersione di blu saturo nella sidebar di "Oggi") e garantire coerenza rigorosa sui dati temporali (risolvendo il disallineamento tra i 15 giorni indicati nella scheda e i 27 giorni della sidebar per Analisi 1).

---

### Ciò che funziona già e va preservato

- **Architettura dell'AppShell desktop:** Il layout a 3 aree (rail compatto da 204px con navigazione essenziale, barra superiore con ricerca rapida `Ctrl K` + breadcrumb e area di lavoro fluida) è solido, pulito e perfettamente traducibile in GPUI senza attriti.
- **Visualizzazione ad albero della Mappa dei Concetti:** L'idea di mostrare la materia come un grafo orientato con stato di padronanza e prerequisiti è il vero punto di forza differenziante del prodotto rispetto a un comune gestore di appunti: ha un valore didattico enorme e un'ottima resa desktop.
- **Workflow inline dei Dubbi OCR (Sidebar di Oggi):** Il micro-confronto tra formula letta e attesa con visualizzazione diff dei caratteri e tasti rapidi di risoluzione (`Conferma / Correggi / Ignora`) risolve un problema utente reale in modo compatto, evitando modali o cambi di contesto pesanti.

## g2
### materie-dettaglio-chiaro-1440

- [ALTA] Basso contrasto dei connettori e nodi a pillola deformati (Mappa dei concetti) → Portare le linee SVG da `#e2e8f0` a `stroke: #94a3b8; stroke-width: 1.5px;`. Sostituire i nodi pillola con card compatte `border-radius: 8px; padding: 8px 12px; border: 1px solid #cbd5e1; background: #ffffff; box-shadow: 0 1px 2px rgba(0,0,0,0.04);` e spostare la progress bar a filo base del nodo (`height: 3px; border-radius: 0 0 7px 7px;`).
- [ALTA] Affollamento e fusione tipografica delle 5 stat card (Header KPI) → Separare numero e label secondaria con layout verticale: `display: flex; flex-direction: column; gap: 4px; padding: 12px 14px; min-width: 0;`. Valore primario a `font-size: 20px; font-weight: 700; line-height: 1; color: #0f172a;`, metadati secondari (es. "8 settimane", "34 su 40") a riga dedicata con `font-size: 11px; color: #64748b; font-weight: 500;`.
- [MEDIA] Overflow e progress bar disancorata (Colonna destra Fonti) → La barra di progresso `62%` e il bottone `+ Aggiungi PDF...` fluttuano tagliati a fondo colonna. Fissare un footer card a fine pannello con `border-top: 1px solid #f1f5f9; padding: 12px 16px; background: #fafafa; border-radius: 0 0 12px 12px; display: flex; flex-direction: column; gap: 8px;`, integrando la percentuale di completamento fonti in una riga compatta con label esplicita.
- [MEDIA] Mancanza di affordance sul tasto d'azione primario/secondario (Header Materia) → Il comando `+ Aggiungi fonte` galleggia come semplice stringa di testo senza hitbox. Trasformarlo in bottone secondario strutturato: `height: 32px; padding: 0 12px; border: 1px solid #e2e8f0; border-radius: 6px; font-size: 13px; font-weight: 500; color: #334155; background: #ffffff;`. Allineare il badge promemoria "Esame mer 9 dicembre" accanto ai tag CFU in alto invece che isolato a destra.
- [BASSA] Toggle visualizzazione piatto e a basso contrasto (Header Mappa "Mappa / Elenco") → Riconvertire il segmented control allo standard Raycast: contenitore `background: #f1f5f9; padding: 2px; border-radius: 6px; border: 1px solid #e2e8f0;`, segmento attivo `background: #ffffff; color: #0f172a; font-weight: 600; border-radius: 4px; box-shadow: 0 1px 2px rgba(0,0,0,0.06);`.

---

### calendario-settimana-scuro-1440

- [ALTA] Contrasto insufficiente dei metadati nei blocchi orari (Griglia calendario) → Testi secondari come aula e orario (es. "Aula Magna", "Aula 5C") scendono sotto il rapporto 3:1 contro i fondi scuri (`#1c1917`, `#141e24`). Impostare per il testo secondario `color: #cbd5e1; font-size: 11px; font-weight: 400;` e schiarire i background dei blocchi portando l'opacità del layer colore a `rgba(..., 0.16)` con bordo `1px solid rgba(..., 0.35)`.
- [ALTA] Troncamento aggressivo dei titoli nei blocchi studio (Eventi da 60/90 min) → Titoli come "Integrazio...", "Diagonaliz..." e "Stechiome..." sono illeggibili. Rimuovere l'icona scintilla interna da 16px o ridurla a `width: 12px; height: 12px; margin-right: 4px; display: inline-block;`, impostare `padding: 4px 6px; font-size: 11px; line-height: 1.25;` consentendo il wrapping su due righe (`-webkit-line-clamp: 2; display: -webkit-box; -webkit-box-orient: vertical; overflow: hidden;`).
- [MEDIA] Linea oraria corrente invasiva (Marker ore 14:20) → La linea rossa `#ef4444` taglia trasversalmente i blocchi in corso coprendo la tipografia degli esami. Impostare `height: 1.5px; background: #ef4444; z-index: 20; pointer-events: none;` e isolare l'orario in una pillola sul righello sinistro con `position: absolute; left: 0; background: #ef4444; color: #ffffff; font-size: 10px; font-weight: 700; padding: 1px 4px; border-radius: 3px;`.
- [MEDIA] Sovraffollamento della toolbar filtri e legenda (Header griglia) → Chip materie e legenda tipi evento (lezione, studio, ripasso) condividono la stessa riga creando collisioni visive. Raggruppare i filtri cliccabili a sinistra con `display: flex; gap: 6px;`, spostare la legenda tipi evento a destra prima del view switcher (Mese/Settimana/Agenda) riducendola a indicatori compatti da `font-size: 11px; color: #94a3b8;`.
- [BASSA] Sproporzione dimensionale del countdown esami (Sidebar destra) → I numeri "27", "36", "63", "82" hanno un corpo troppo pesante che sottrae attenzione alla materia. Ridurre a `font-size: 18px; font-weight: 700; line-height: 1;` con etichetta "giorni" a `font-size: 10px; text-transform: uppercase; letter-spacing: 0.05em; color: #94a3b8;` racchiusi in un box fisso `min-width: 44px; text-align: right;`.

---

### calendario-settimana-chiaro-1440

- [ALTA] Bassa leggibilità nei blocchi studio tratteggiati (Griglia oraria) → I blocchi con sfondo trasparente/bianco e bordo tratteggiato chiaro 1px si confondono con le righe vuote del calendario. Impostare `background: #f8fafc; border: 1px dashed #cbd5e1; border-left: 3px solid var(--materia-color); border-radius: 6px; padding: 4px 8px;` con testo primario a `color: #0f172a; font-weight: 600; font-size: 12px;`.
- [ALTA] Contrasto debole dei dettagli aula e orario nei blocchi lezione pastello (Griglia oraria) → I testi secondari nei blocchi colorati risultano slavati (es. "Aula 3B" su indaco pastello). Forzare `color: #334155; font-size: 11px; font-weight: 500;` garantendo un contrasto minimo di 4.5:1 rispetto al fondo `#e0e7ff` e `#fee2e2`.
- [MEDIA] Troncamento dei blocchi orizzontali di ripasso (Slot 18:00 - 19:30) → I chip "Ripasso An...", "Ripasso Ge..." risultano schiacciati ed ellissati. Impostare `min-height: 24px; padding: 2px 6px; font-size: 11px;` eliminando la dicitura fissa "Ripasso" per visualizzare solo `[Icona] Analisi 1 · 30m` con `border-radius: 4px; border: 1px solid #e2e8f0;`.
- [MEDIA] Tasto secondario "Ripianifica" debole (Top bar a destra) → Manca di consistenza accanto a `+ Nuovo blocco`. Dare stile button Linear: `height: 32px; padding: 0 12px; border: 1px solid #cbd5e1; border-radius: 6px; background: #ffffff; color: #1e293b; font-size: 13px; font-weight: 500; box-shadow: 0 1px 2px rgba(0,0,0,0.04);`.
- [BASSA] Gerarchia oraria indifferenziata sulla griglia (Righe orizzontali) → Le mezze ore non si distinguono visivamente dall'ora piena. Utilizzare `border-bottom: 1px solid #e2e8f0;` per il cambio d'ora e `border-bottom: 1px dashed #f1f5f9;` per la mezz'ora.

---

### strumenti-scuro-1440

- [ALTA] Affordance "Preferiti" mancante sulle card (Griglia strumenti) → Il testo recita "tocca la stella su una card per aggiungere", ma non compare alcuna icona stella. Inserire su ogni card in alto a destra: `position: absolute; top: 12px; right: 12px; width: 24px; height: 24px; color: #64748b; background: transparent; border: none; cursor: pointer;` con stella piena oro `#eab308` se attiva e contorno ghost su `:hover`.
- [ALTA] Disallineamento strutturale tra sezioni (Recenti 4 col vs Preferiti 3 col vs Calcolo 4 col) → Le card hanno larghezze diverse tra una sezione e l'altra, rompendo le verticali. Unificare il layout di pagina con griglia coerente: `display: grid; grid-template-columns: repeat(4, 1fr); gap: 12px;`. Se i Preferiti sono 3, occupano 3 colonne lasciando il 4° slot come card vuota di invito `+ Aggiungi strumento` con `border: 1px dashed rgba(255,255,255,0.12); border-radius: 10px;`.
- [MEDIA] Area inferiore tagliata con fondo nero vuoto (Main container) → Il container interrompe bruscamente le card di "Serie numeriche" ed "Equazioni differenziali" lasciando un vuoto scuro sotto. Applicare al contenitore principale `display: flex; flex-direction: column; min-height: 100vh; padding-bottom: 48px; background: #0b0f17;` rimuovendo altezze fisse (`height: 100%`) che bloccano lo scorrimento GPUI.
- [MEDIA] Riga di formula d'esempio statica e ambigua (Card strumento) → Il blocco `↳ d/dx (x^2 · sin x)` assomiglia a un input disabilitato. Convertirlo in click-to-run prompt: `font-family: ui-monospace, monospace; font-size: 11.5px; background: rgba(255, 255, 255, 0.03); border: 1px solid rgba(255, 255, 255, 0.08); border-radius: 6px; padding: 6px 10px; color: #94a3b8; display: flex; justify-content: space-between; align-items: center; cursor: pointer;` con icona invio `↵` a destra.
- [BASSA] Eccessiva saturazione dei dot colorati nei filtri (Tag bar superiore) → 9 dot multicolore affiancati generano disordine visivo senza funzione semantica. Rimuovere i cerchietti cromatici e utilizzare pill monocromatiche stile Vercel: `background: rgba(255, 255, 255, 0.05); border: 1px solid rgba(255, 255, 255, 0.08); color: #94a3b8; font-size: 12px; padding: 4px 10px; border-radius: 6px;`, attivando `background: #ffffff; color: #0f172a;` solo sul tag selezionato.

---

### strumenti-chiaro-1440

- [ALTA] Assenza del trigger Preferiti (Card strumenti) → Identico alla dark mode: nessuna affordance visibile per compiere l'azione descritta dal sottotitolo. Inserire `button.favorite-action` con `position: absolute; top: 12px; right: 12px; width: 20px; height: 20px; color: #94a3b8; opacity: 0;` e renderlo visibile con `.tool-card:hover .favorite-action { opacity: 1; }`.
- [ALTA] Mancanza di contrasto e profondità delle card su fondo chiaro (Griglia strumenti) → Le card bianche su fondo grigio chiarissimo sfumano senza stacco netto. Applicare styling Linear per GPUI: `background: #ffffff; border: 1px solid rgba(0, 0, 0, 0.08); border-radius: 10px; box-shadow: 0 1px 3px rgba(0, 0, 0, 0.04), 0 1px 2px rgba(0, 0, 0, 0.02); padding: 14px;`.
- [MEDIA] Disallineamento a 3 vs 4 colonne (Recenti vs Preferiti) → La discrepanza di larghezza fa sembrare i Preferiti dei banner promozionali invece che scorciatoie. Forzare `grid-template-columns: repeat(4, 1fr); gap: 12px;` su tutte le sezioni.
- [MEDIA] Tipografia generica della sintassi matematica (Box esempio `↳ ...`) → Il testo della formula usa font sans-serif proporzionale. Passare a font a spaziatura fissa: `font-family: ui-monospace, 'SF Mono', monospace; font-size: 11.5px; color: #475569; background: #f8fafc; border: 1px solid #e2e8f0; border-radius: 6px; padding: 5px 8px;`.
- [BASSA] Ridondanza del tag di categoria interno (Corpo card "Calcolo") → Nelle card della riga Calcolo, la dicitura "Calcolo" è ripetuta sotto ogni titolo ("Derivate \n Calcolo"). Sostituirla con il tipo di output dello strumento: `font-size: 11px; font-weight: 500; color: #64748b;` con valori contestuali (es. "Simbolico", "Grafico", "Passo-passo").

---

### I 3 interventi ad alto impatto (Linear / Raycast feel)

1. **Unificazione della griglia ritmica a 4 colonne fisse**: Eliminare i blocchi a 3 colonne stirate nei Preferiti di *Strumenti* e allineare i bordi verticali di tutte le sezioni a un ritmo costante (`gap: 12px; grid-template-columns: repeat(4, 1fr)`). Dà immediatamente solidità da software desktop ingegnerizzato.
2. **Razionalizzazione dei raggi e abbandono delle super-pillole**: Sostituire le pillole ovali giganti (`border-radius: 9999px`) nei nodi della mappa concettuale e nei chip filtro con raggi squadrati compatti (`border-radius: 6px` per bottoni e chip, `8px` per nodi e sottocomponenti, `10px` per le card). Toglie l'effetto "template web studentesco" e porta l'estetica verso Arc e Raycast.
3. **Gerarchizzazione a 2 livelli dentro i blocchi orari del calendario**: Riconfigurare i blocchi lezione e studio eliminando icone ingombranti e applicando `font-weight: 600` scuro per il titolo e `font-weight: 500; font-size: 11px; opacity: 0.85` per orari e aule, con contrasto calcolato a >= 4.5:1. Risolve il problema critico di usabilità e affollamento visivo.

---

### Cosa funziona già e va preservato

- **Architettura del guscio applicativo (Window Shell)**: La titlebar integrata con rail laterale fisso (icone, badge numerico compatto "23", sezione profilo/impostazioni in basso) è pulita, rispetta i canoni desktop macOS/GPUI ed è perfettamente traducibile.
- **Palette colori semantica per materia**: L'associazione coerente del codice colore (Analisi = blu, Fisica = marrone/ambra, Geometria = verde/teal, Chimica = viola/magenta) è mantenuta fedelmente sia nel tema chiaro che nel tema scuro tra calendario, breadcrumb e filtri.
- **Card Prossimi Esami con countdown**: Il widget laterale del calendario sintetizza data, blocchi rimanenti e giorni all'esame in modo rapido e focalizzato sulle priorità dello studente universitario.

## g3
### banco-scuro-1440
- [ALTA] Notazione matematica e connettivo logico in Risultato (`.result-formula`) → Sostituire il carattere latino "V" con l'operatore logico formale `∨` (`\u2228`) o `∪`; applicare font matematico dedicato: `font-family: "KaTeX_Math", "STIX Two Math", "Cambria Math", serif; font-size: 26px; letter-spacing: 0.04em; color: #f8fafc;`.
- [ALTA] Contrasto insufficiente dei micro-testi e label secondarie in Input e Risultato (`.helper-text`, `.param-hint`, note a piè card) → Valori attuali (`#4b5563`/`#6b7280`) non raggiungono il ratio WCAG AA 4.5:1 sul fondo `#0b0f17`/`#111827`; portare a `color: #94a3b8; font-size: 12px; line-height: 1.4;`.
- [MEDIA] Form parametri privo di superficie di contenimento unificata rispetto alle card sottostanti (`.input-section`) → Raggruppare i 4 campi in una card coerente: `background: #111827; border: 1px solid #1f2937; border-radius: 12px; padding: 16px; display: grid; gap: 14px;`, eliminando l'effetto di campi isolati che fluttuano nel vuoto.
- [MEDIA] Disconnessione spaziale e gerarchica del CTA "Esegui Ctrl ↵" nell'intestazione (`.tool-header-actions`) → Spostare il pulsante Esegui in coda al form di input (naturale completamento del flusso di inserimento) oppure ridurne l'impatto visivo se mantenuto nell'header: `height: 32px; padding: 0 14px; font-size: 13px; font-weight: 500; background: #2563eb; border-radius: 6px;`.
- [BASSA] Rappresentazione asse numerico dell'intervallo sotto Risultato (`.interval-slider-track`) → Rimuovere l'aspetto da slider di form interattivo: impostare asse statico `height: 2px; background: #334155;`, punti estremi `width: 8px; height: 8px; border-radius: 50%; background: #38bdf8;` e label coordinate `font-family: ui-monospace, monospace; font-size: 11px; color: #94a3b8;`.

---

### banco-chiaro-1440
- [ALTA] Contrasto critico dei testi di supporto e delle label informative (`.hint-text`, note su grafico e formule) → Testi come "Solo per il disegno...", "i due lati e le soluzioni..." e "L'incognita rispetto..." sono in grigio slavato (~`#94a3b8`, contrasto < 3:1); correggere con `color: #475569;` (minimo `color: #64748b;` per testo secondario ≥12px).
- [ALTA] Tipografia e glifi matematici nella formula del Risultato (`.result-math-display`) → Separare i blocchi disuguaglianza con spaziatura metrica e glifo corretto: `x < -2 \lor x > 2`; impostare `font-family: "KaTeX_Math", "Cambria Math", serif; font-size: 28px; color: #0f172a; margin: 8px 0;`.
- [MEDIA] Dispersione visiva dell'area parametri senza delimitazione card (`.inputs-wrapper`) → Incapsulare in una card gemella a quelle di Risultato e Grafico: `background: #ffffff; border: 1px solid #e2e8f0; border-radius: 12px; padding: 18px; box-shadow: 0 1px 3px rgba(0,0,0,0.04);`.
- [MEDIA] Ingombro e peso visivo del pannello laterale destro "Come si usa" (`.sidebar-help`) → Il pannello compete con l'area operativa principale; alleggerire lo sfondo a `background: #f8fafc; border-left: 1px solid #e2e8f0;`, ridurre l'header a `font-size: 14px; font-weight: 600; color: #1e293b;` e il box esempio a `background: #f1f5f9; border: 1px solid #e2e8f0;`.
- [BASSA] Indicatori di stato e validazione nei campi input (`.input-field.error`) → Il bordo rosso dell'input con errore necessita di padding interno bilanciato: `border: 1px solid #ef4444; background: #fef2f2; padding: 8px 12px; border-radius: 6px;` con testo errore `color: #b91c1c; font-size: 12px; margin-top: 4px;`.

---

### studio-scuro-1440
- [ALTA] Semantica e cromia fuorviante del box domanda socratica (`.socratic-prompt-callout`) → Il bordo e fondo bruno/rossiccio scuro (`#451a03`/`#78350f`) trasmettono uno stato di errore o pericolo; riconvertire a tono AI/assistente: `background: rgba(59, 130, 246, 0.08); border: 1px solid rgba(59, 130, 246, 0.25); border-left: 3px solid #3b82f6; border-radius: 8px; color: #f1f5f9;`.
- [ALTA] Annidamento visivo ridondante (effetto "matrioska") nell'area centrale (`.workspace-main > .card-outer > .card-inner`) → Rimuovere il bordo e lo sfondo del contenitore generale esterno: `background: transparent; border: none; padding: 0;`, lasciando bordate solo le tessere di lavoro (grafico, prompt, composer) con `border: 1px solid #1f2937; background: #0f172a; border-radius: 10px;`.
- [MEDIA] Disallineamento e proporzioni nel widget "Padronanza" (`.mastery-card .donut-container`) → La percentuale `62 ± 9` è compressa e decentrata rispetto all'anello; impostare layout flessibile orizzontale: `display: flex; align-items: center; gap: 16px;`, ridurre lo spessore dell'anello a `stroke-width: 6;` (era >10) e impostare il testo secondario a `font-size: 12px; color: #94a3b8;`.
- [MEDIA] Disposizione disorganica della toolbar nel composer (`.composer-actions`) → La scritta "Ctrl Invio per inviare" posizionata in mezzo alle icone crea disordine; spostare la scorciatoia come label secondaria discreta a destra: `font-size: 11px; color: #64748b; margin-left: auto; margin-right: 8px;`, uniformando le icone a `color: #64748b; hover: color: #cbd5e1;`.
- [BASSA] Accento cromatico eterogeneo dei badge allegati (`.attachment-tag`) → Sostituire il fondo aranciato/bruno con toni neutri da interfaccia tecnica: `background: #1e293b; border: 1px solid #334155; color: #cbd5e1; font-size: 12px; border-radius: 6px; padding: 3px 8px;`.

---

### studio-chiaro-1440
- [ALTA] Box domanda socratica percepito come warning di sistema (`.socratic-prompt-box`) → Il fondo crema/arancio (`#fff7ed`) con bordo `#fed7aa` crea immediato attrito cognitivo da avviso di errore; riconvertire a stile assistente: `background: #f8fafc; border: 1px solid #e2e8f0; border-left: 3px solid #2563eb; border-radius: 8px; color: #0f172a; font-weight: 500;`.
- [ALTA] Contrasto insufficiente dei breadcrumb nell'intestazione (`.breadcrumb-nav`) → I segmenti precedenti ("Materie > Fisica 1") sono renderizzati in `#94a3b8` (rapporto 2.5:1 su bianco); correggere con `color: #475569;`, separatore `color: #cbd5e1;` e voce attiva `color: #0f172a; font-weight: 600;`.
- [MEDIA] Bassa separazione visiva del composer di testo sul fondo bianco (`.composer-card`) → Il box bianco su contenitore bianco si affida solo a un filo di bordo debole; applicare: `background: #ffffff; border: 1px solid #cbd5e1; border-radius: 12px; box-shadow: 0 2px 6px rgba(0, 0, 0, 0.04); padding: 12px;`.
- [MEDIA] Cromia dell'anello e leggibilità del widget Padronanza (`.gauge-donut`) → L'anello arancione acceso (`#f97316`) comunica allarme o insufficienza; usare tonalità progresso/brand: `stroke: #2563eb; background traccia stroke: #e2e8f0; stroke-width: 6;` e font numerico `font-variant-numeric: tabular-nums; font-size: 24px; font-weight: 700; color: #0f172a;`.
- [BASSA] Marcatezza e stile della griglia del grafico scientifico (`.chart-grid-lines`) → Le linee tratteggiate interne sono troppo scure; ammorbidire con `stroke: #e2e8f0; stroke-width: 1; stroke-dasharray: 4 4;`, mantenendo solidi solo gli assi di riferimento a `stroke: #94a3b8; stroke-width: 1;`.

---

### ripasso-scuro-1440
- [ALTA] Gradiente decorativo superiore sulla card della domanda (`.flashcard-main`) → L'alone superiore aranciato/sfumato viola i vincoli GPUI (rischio artefatti senza filtri/blend) e sporca il contrasto; sostituire con superficie uniforme e accento lineare netto: `background: #111827; border: 1px solid #1f2937; border-top: 2px solid #f59e0b; border-radius: 12px;` eliminando gradienti conici/radiali decorativi.
- [ALTA] Trattamento tipografico delle variabili fisiche nella domanda (`.card-question-text`) → I simboli di massa "m" e costante elastica "k" sono normali lettere sans-serif inclinate; formattare con glifo matematico dedicato: `font-family: "KaTeX_Math", "STIX Two Math", serif; font-style: italic; font-size: 24px; color: #f8fafc;`.
- [MEDIA] Dimensionamento e presenza del CTA principale "Mostra la risposta" (`.btn-primary-action`) → Il pulsante flotta isolato con proporzioni orizzontali compresse; allineare agli standard Raycast/Linear: `min-width: 260px; height: 44px; font-size: 14px; font-weight: 600; background: #2563eb; border-radius: 8px; box-shadow: 0 2px 8px rgba(37, 99, 235, 0.25);`, con pill scorciatoia `background: rgba(255, 255, 255, 0.2); border-radius: 4px; padding: 2px 6px; margin-left: 8px;`.
- [MEDIA] Palette cromatica e assenza di scala nell'istogramma ritenzione (`.retention-chart`) → Le colonne marroni terrose (`#7c4a3a`) sono incoerenti con il resto della UI scura; normalizzare a: colonne pregresse `background: #1e293b;`, colonna corrente `background: #f59e0b;`, `border-radius: 4px 4px 0 0;`, aggiungendo una linea base di riferimento: `border-bottom: 1px solid #334155;`.
- [BASSA] Spessore e risalto della barra di avanzamento sessione (`.session-progress-track`) → La linea da 2px è troppo esile e subisce la competizione dei badge testuali; correggere con `height: 4px; background: #1f2937; border-radius: 2px;`, indicatore di riempimento `background: #3b82f6; border-radius: 2px;`.

---

### ripasso-chiaro-1440
- [ALTA] Bug critico di contrasto nullo nel menu rail per voce attiva "Ripasso" (`.rail-item.active`) → **Difetto grave**: testo e icona "Ripasso" risultano bianchi (`#ffffff`) su pill azzurro chiarissimo (`#eff6ff`), risultando completamente illeggibili (ratio 1.05:1); correggere con `color: #1d4ed8; font-weight: 600;` e icona `stroke: #1d4ed8; background: #eff6ff; border: 1px solid #bfdbfe; border-radius: 8px;`.
- [ALTA] CTA primario "Mostra la risposta" slavato e poco autorevole (`.btn-reveal-answer`) → Il blu polveroso a basso contrasto con testo bianco affatica la vista; convertire in CTA stile Linear/Vercel: `background: #0f172a; color: #ffffff; hover: background: #1e293b; height: 44px; padding: 0 24px; border-radius: 8px; font-weight: 600;`, con badge tasto `background: #334155; color: #f8fafc; font-size: 11px;`.
- [MEDIA] Sfumatura slavata sulla card quesito (`.flashcard-body`) → Il gradiente arancio pallido in dissolvenza fa apparire la card scolorita o simile a un post-it; uniformare a componente desktop solido: `background: #ffffff; border: 1px solid #e2e8f0; border-top: 3px solid #f59e0b; border-radius: 12px; box-shadow: 0 1px 3px rgba(0,0,0,0.05);`.
- [MEDIA] Istogramma ritenzione con barre color salmone e asse ambiguo (`.retention-bar-item`) → Le barre in tono arancio tenue (`#fdba74`) mancano di base visiva; applicare: barre pregresse `background: #e2e8f0; hover: background: #cbd5e1;`, barra corrente `background: #2563eb;`, inserendo l'asse di zero `border-bottom: 1px solid #e2e8f0;`.
- [BASSA] Calibrazione metrica della barra di progresso in testa (`.session-progress-bar`) → Barra impercettibile a 2px; incrementare presenza a `height: 5px; background: #e2e8f0; border-radius: 9999px;`, indicatore `background: #2563eb; border-radius: 9999px;`.

---

### I 3 interventi ad alto impatto sistemico
1. **Risoluzione immediata dei deficit di contrasto e del bug sul rail chiaro**: Correggere l'invisibilità del testo attivo nel rail (`color: #1d4ed8`) e portare tutti i testi di supporto da grigi slavati (`#94a3b8`) a livelli conformi WCAG AA (`#475569` nel chiaro, `#94a3b8` nello scuro), standardizzando i pulsanti primari su valori netti (`#0f172a` o `#2563eb`).
2. **Bonifica semantica dei callout AI e conformità GPUI**: Eliminare la colorazione arancio/bruna dai box socratici (che sembrano allarmi di sistema) trasformandoli in callout neutri con bordo sinistro d'accento (`border-left: 3px solid #3b82f6`), rimuovendo al contempo ogni alone o gradiente decorativo non traducibile nativamente in GPUI.
3. **Tipografia scientifica rigorosa e riduzione del nesting delle card**: Adottare un font matematico dedicato (`KaTeX_Math` o serif scientifico) per formule, variabili ed operatori (evitando caratteri latini come "V" al posto di $\lor$), rimuovendo il doppio contenimento a matrioska nella vista Studio per ottenere la pulizia tipica di Linear o Raycast.

---

### Ciò che funziona già e va preservato
- **Impianto strutturale e guscio dell'applicazione (Titlebar + Rail)**: L'architettura con rail laterale compatto, breadcrumb contestuali navigabili e ricerca globale rapida (`Ctrl K`) in alto a destra è ergonomica, solida e perfettamente adatta a una trasposizione fluida in GPUI.
- **Visualizzazione grafica scientifica integrata**: I grafici vettoriali cartesiani (parabola e moto armonico) sono puliti, leggibili, ben integrati nella card e molto efficaci nel legare teoria ed esercizio senza appesantire la schermata.
- **Progettazione orientata alla tastiera**: La costante presenza delle scorciatoie native (`Ctrl ↵`, `Spazio`, `1-4`, `Ctrl K`) eleva Athena da semplice pagina web a vero strumento professionale per studenti ad alta produttività.

## g4
### profilo-scuro-1440

- [ALTA] Ridondanza e rumore visivo nella triade di pulsanti delle card tratto (`.card-tratto .actions`) → Sostituire i tre pulsanti secondari grigi identici: mantenere `Correggi` come button outline compatto (`border: 1px solid var(--line2); padding: 4px 10px; font-size: 12px; border-radius: 6px;`), degradare `Vedi osservazioni` a link testuale (`color: var(--fg3); font-size: 12px; text-decoration: none;`) e spostare `Non usarlo` in un menu contestuale a tre punti o switch a destra (`margin-left: auto;`).
- [ALTA] Barre di stima/slider senza riferimenti e con alone sfocato (`.range-track`, `.range-thumb`) → Eliminare il glow non traducibile in GPUI; impostare altezza fissa della barra (`height: 6px; background: var(--raised); border-radius: 999px;`), segmento di confidenza solido (`background: rgba(134,184,255,0.28); border-radius: 999px;`) e thumb netto (`width: 12px; height: 12px; border-radius: 50%; background: #EEF1F7; box-shadow: 0 1px 3px rgba(0,0,0,0.5);`); aggiungere tick marks verticali sopra la scala numerica (`width: 1px; height: 4px; background: var(--line2); margin-bottom: 4px;`).
- [MEDIA] Squilibrio della colonna destra dominata da card informative statiche (`.aside-col`) → Le card "Come leggere le barre" e "Cosa non registro" rubano un terzo del viewport per testi di consultazione una tantum; comprimere la spiegazione in un banner outline sottile (`border: 1px dashed var(--line2); background: transparent; padding: 12px;`) o dentro un popover d'aiuto, portando la card interattiva "Le tue correzioni" in primo piano in alto.
- [MEDIA] Basso contrasto e gerarchia piatta del blocco evidenza (`.prova`) → Il contenitore si confonde con la card principale; differenziarlo con ancoraggio semantico: `background: rgba(255,255,255,0.02); border-left: 2px solid var(--accent); border-radius: 0 8px 8px 0; padding: 10px 14px; margin-top: 10px; color: var(--fg2); font-size: 13px; line-height: 18px;`.
- [BASSA] Icone di categoria sovradimensionate e con sfondo saturo (`.category-icon`) → Riquadro icona troppo pesante per lo standard Raycast; compattare da 40px a `width: 28px; height: 28px; border-radius: 6px; background: var(--raised); border: 1px solid var(--line);` con icona SVG a `width: 15px; height: 15px; stroke-width: 1.5; color: var(--fg2);`.

---

### profilo-chiaro-1440

- [ALTA] Traccia e cursore di stima quasi invisibili sul bianco (`.range-bar`) → La fascia azzurra pastello perde ogni contrasto su fondo card chiaro; impostare traccia su `background: #E4E7EC; height: 6px;`, intervallo su `background: #D1E0FF; border: 1px solid #84ADF6;` e cursore con stacco netto su `width: 12px; height: 12px; background: #1D2939; box-shadow: 0 1px 3px rgba(16,24,40,0.18);`.
- [ALTA] Card e blocchi interni piatti e slavati (`.card`, `.prova`) → Su canvas `#F5F7FA`, le card bianche sfumano senza definizione; applicare ombra multi-livello GPUI-compatibile (`box-shadow: 0 1px 3px rgba(16,24,40,0.06), 0 1px 2px rgba(16,24,40,0.04); border: 1px solid #E4E7EC;`) e staccare il blocco prova con `background: #F8F9FB; border-left: 2px solid #2F6BDB; border-radius: 0 6px 6px 0;`.
- [MEDIA] Punti elenco rossi allarmanti nella lista privacy (`.privacy-list li`) → I bullet quadrati rossi (`var(--err)`) comunicano errore bloccante invece di rassicurazione; sostituire con icona scudo o spunta neutra a basso impatto (`width: 5px; height: 5px; border-radius: 50%; background: #6B7384; margin-right: 8px;`).
- [MEDIA] Basso contrasto nei badge di confidenza (`.badge-fiducia`) → Testo verde e ocra poco leggibile sui fondi pastello desaturati; standardizzare su `padding: 2px 7px; border-radius: 5px; font: 500 11px/16px var(--mono);`: per Fiducia alta usare `background: #ECFDF3; color: #027A48; border: 1px solid #A6F4C5;`, per Media `background: #EFF8FF; color: #175CD3; border: 1px solid #B2DDFF;`.
- [BASSA] Scarsa nitidezza del badge notifica nel rail laterale (`.nav .badge`) → Il badge "23" arancione su grigio chiaro ha contrasto debole; applicare `background: #FEE4E2; color: #B42318; border-radius: 999px; padding: 1px 6px; font-size: 11px; font-weight: 600; font-variant-numeric: tabular-nums;`.

---

### impostazioni-scuro-1440

- [ALTA] Assenza dello stato attivo nel sub-rail di navigazione (`.settings-nav button`) → Nessuna voce è evidenziata, rendendo impossibile capire quale sezione sia attiva; aggiungere sull'elemento corrente `background: var(--hover); color: var(--fg); font-weight: 500; border-left: 2px solid var(--accent); border-radius: 0 var(--r-xs) var(--r-xs) 0; box-shadow: inset 1px 0 0 var(--accent);`.
- [ALTA] Disallineamento e dispersione spaziale dei controlli (`.setting-row`) → Input testo, segmented control e toggle switch hanno larghezze casuali sparse a destra; agganciare i controlli a una colonna fissa: `display: grid; grid-template-columns: 1fr 240px; align-items: center; gap: 16px;`, limitando gli input di testo brevi a `width: 100%; max-width: 240px; height: 32px; padding: 0 10px; border-radius: 6px; background: var(--surface); border: 1px solid var(--line2);`.
- [MEDIA] Distacco chilometrico tra titolo gruppo e microcopy (`.card-header`) → "Generale" a sinistra e "come ti chiama e quando ti avvisa" all'estrema destra creano un salto visivo di oltre 500px; raggrupparli a sinistra con `display: flex; flex-direction: column; align-items: flex-start; gap: 3px; margin-bottom: 12px;` con sottotitolo a `font: 400 13px/18px var(--font); color: var(--fg3);`.
- [MEDIA] Contrasto piatto del Segmented Control (`.seg`) → I tasti inattivi affondano nella card e la selezione stacca poco; definire contenitore `background: #11151D; border: 1px solid var(--line2); padding: 2px; border-radius: 7px;` e tasto attivo `background: var(--hover); color: #FFFFFF; border-radius: 5px; box-shadow: 0 1px 2px rgba(0,0,0,0.4); font-size: 12px; height: 28px;`.
- [BASSA] Icone d'aiuto `(i)` ridondanti accanto a label già chiare (`.info-icon`) → L'icona appesantisce label che hanno già il testo esplicativo sotto; rimuovere l'icona dove la riga di spiegazione è già visibile o ridurla a `width: 13px; height: 13px; color: var(--fg3); margin-left: 4px; vertical-align: middle; cursor: help;`.

---

### impostazioni-chiaro-1440

- [ALTA] Segmented Control indistinguibile nel tema chiaro (`.seg button[aria-pressed=true]`) → Il segmento attivo bianco su sfondo quasi bianco `#EEF1F6` non ha stacco; applicare alla cornice `background: #E9ECEF; border: 1px solid #D0D5DD; padding: 2px; border-radius: 7px;` e al bottone attivo `background: #FFFFFF; color: #111520; font-weight: 500; border-radius: 5px; box-shadow: 0 1px 3px rgba(16,24,40,0.12), 0 1px 2px rgba(16,24,40,0.06);`.
- [ALTA] Toggle switch disattivato con thumb cromaticamente invertito (`.switch[aria-checked=false]`) → La manopola scura quasi nera su guida grigia sembra un interruttore invertito o guasto; correggere con pista disattivata `background: #D0D5DD;` e thumb solido `background: #FFFFFF; border-radius: 50%; box-shadow: 0 1px 2px rgba(16,24,40,0.15);`.
- [MEDIA] Frammentazione dei raggi di curvatura (`border-radius`) → Convivenza disordinata di card a 20px, bottoni segmented a pillola 999px e input a 12px; ricondurre a scala geometrica compatta Raycast/Linear: card `border-radius: 10px;`, campi input `border-radius: 6px;`, segmented control `border-radius: 7px;` (segmenti interni `5px;`), bottoni `border-radius: 6px;`.
- [MEDIA] Separatori di riga deboli e ritmi verticali disomogenei (`.setting-row`) → Divisori grigio slavato `#10182814` che sporcano la lettura; impostare `min-height: 50px; padding: 10px 0; border-bottom: 1px solid #EAECF0; display: flex; align-items: center; justify-content: space-between;`.
- [BASSA] Scatola di ricerca in topbar priva di stacco (`.tb-search`) → L'input bianco su sfondo topbar chiaro si confonde con l'intestazione; definire `background: #FFFFFF; border: 1px solid #D0D5DD; box-shadow: 0 1px 2px rgba(16,24,40,0.04); height: 32px; padding: 0 10px; border-radius: 6px; font-size: 13px;`.

---

### primo-avvio-scuro-1440

- [ALTA] Popover di onboarding flottante senza backdrop né freccia di ancoraggio (`.tour-popover`) → Il tooltip galleggia ambiguo tra rail e contenuto oscurando il saluto "Ciao Marco" senza puntatore verso "Oggi"; applicare backdrop opaco GPUI-friendly (`background: rgba(5,7,12,0.60); position: fixed; inset: 0;`), evidenziare il target con `box-shadow: 0 0 0 2px var(--accent); z-index: 50;` e ancorare il popover con freccia a sinistra (`left: 216px; top: 48px; border-radius: 10px; border: 1px solid var(--line2);`).
- [ALTA] Incoerenza macroscopica del dato fake (badge "23" su Ripasso) (`.nav[data-id=ripasso] .badge`) → In schermata di benvenuto a zero materie e con card che dichiara "Nessun ripasso per ora", il badge con 23 notifiche distrugge la coerenza del mockup; forzare `display: none;` per tutti i badge di notifica nel flusso di primo avvio.
- [MEDIA] Pulsante "Rivedi il tour" visibile durante il tour attivo (`.btn-review-tour`) → Presenza illogica e rumorosa in alto a destra mentre l'utente è allo step 1/5; applicare `display: none;` durante la modalità `[data-tour-active="true"]` e renderlo accessibile solo a tour concluso.
- [MEDIA] Conflitto tra tre azioni primarie blu contemporanee (`button.btn-primary`) → Competono visivamente "Avanti" nel tour, "+ Aggiungi la tua prima materia" nella guida e "+ Aggiungi materia" nella card sottostante; lasciare l'accento blu pieno solo sul flusso attivo e trasformare il bottone nella card secondaria in box tratteggiato cliccabile (`background: transparent; border: 1px dashed var(--line2); color: var(--fg2);`).
- [BASSA] Griglia heatmap "La tua settimana" vuota a celle grigie (`.empty-heatmap`) → La matrice 8x8 di quadratini vuoti sembra un componente grafico non caricato; sostituire con un box compatto: `height: 76px; border: 1px dashed var(--line); border-radius: 8px; display: grid; place-items: center; color: var(--fg3); font-size: 12px;`.

---

### primo-avvio-chiaro-1440

- [ALTA] Popover bianco mimetizzato su card bianche (`.tour-popover`) → Senza blur di sistema (vietato in GPUI), il popover bianco su sfondi chiari perde definizione dei bordi; rafforzare i limiti con contorno e ombra multi-strato: `background: #FFFFFF; border: 1px solid #CFD4DC; box-shadow: 0 12px 28px -4px rgba(16,24,40,0.16), 0 4px 10px -2px rgba(16,24,40,0.06); border-radius: 10px;`.
- [ALTA] Mancanza di contrasto negli indicatori di progressione a step (`.setup-step-num`) → I cerchi numerati 1, 2, 3 azzurrini su bianco risultano sbiaditi; differenziare: per lo step attivo usare `width: 24px; height: 24px; border-radius: 50%; background: #2F6BDB; color: #FFFFFF; font-weight: 600; font-size: 12px;`, per gli step futuri `background: #F2F4F7; color: #667085; border: 1px solid #D0D5DD;`.
- [MEDIA] Sovrapposizione percettiva tra CTA del popover e CTA della pagina (`.popover-footer button` vs `.hero-cta`) → Il bottone "Avanti ->" e il bottone "+ Aggiungi la tua prima materia" sono entrambi blu primari a 40px di distanza; mettere la card sottostante in stato passivo durante il tour (`pointer-events: none; opacity: 0.55;`) per forzare l'attenzione sul wizard.
- [MEDIA] Card vuote sottostanti troppo pesanti rispetto al contenuto assente (`.empty-card`) → "Le tue materie" e "Ripassi di oggi" occupano metà schermo con cornici e padding sproporzionati; ridurre a `padding: 14px; background: #FAFAFA; border: 1px solid #EAECF0; border-radius: 8px;` e rimpicciolire l'icona placeholder da 40px a 20px.
- [BASSA] Header del popover con dots e pulsante "Salta" disallineati (`.popover-header`) → Step "1/5", dots blu e "Salta" appaiono compressi; impostare `display: flex; align-items: center; justify-content: space-between; margin-bottom: 8px;`, dots a `width: 6px; height: 6px; border-radius: 50%; gap: 4px;` e link "Salta" con `color: #667085; font-size: 12px; font-weight: 500; text-decoration: none;`.

---

### I 3 interventi che cambiano di più

1. **Unificazione della scala dei raggi (`border-radius`) e delle ombre per GPUI**: Eliminare la frammentazione attuale (capsule `999px` su segmented, card a `20-24px`, controlli a `12px`) che conferisce un'estetica da template web Bootstrap/Tailwind standard. Portare l'intero design system su una scala compatta e rigorosa ispirata a Raycast/Linear: finestra `12-14px`, card `10-12px`, controlli e input `6-8px`, badge `5px`. Rimpiazzare ogni accenno di bagliore con doppie ombre solide multi-stop compatibili al 100% con il rendering GPUI.
2. **Ristrutturazione dei form e dei controlli interattivi (Segmented Control e Switch)**: Risolvere i difetti di contrasto che affliggono il tema chiaro (segmenti bianchi indistinguibili su sfondo grigio chiaro e toggle spenti con thumb nero invertito) e imporre una griglia coerente a due colonne con ancoraggio a destra (`grid-template-columns: 1fr 240px;`). Eliminare la voragine orizzontale di 500px tra titoli di sezione e spiegazioni contestuali.
3. **Messa a fuoco dell'onboarding e pulizia degli stati vuoti**: Introdurre un backdrop oscurato durante il tour per impedire la sovrapposizione casuale del popover sul titolo e la competizione tra molteplici bottoni primari blu. Ripulire le incongruenze nei dati di mock (azzeramento immediato del badge "23" al primo avvio) e alleggerire visivamente le card placeholder a zero dati.

---

### Cosa funziona già e va preservato

1. **Struttura del layout (Guscio Titlebar + Rail laterale a 204px)**: L'impostazione fissa desktop nativa con navigazione verticale compatta a sinistra, breadcrumb nella barra del titolo e area contenuti scrollabile con container queries è solida, equilibrata e pronta per essere implementata in GPUI.
2. **Design semantico della fiducia AI e box "La prova"**: L'approccio trasparente che scompone le inferenze dell'assistente in tratti specifici, fasce di probabilità e citazione puntuale delle sessioni osservate è un elemento UX d'eccellenza per un software universitario, da proteggere e valorizzare.
3. **Scelte tipografiche e palette scura di fondo**: L'adozione della famiglia `Geist` abbinata a `Geist Mono` per dati e tempi, unita ai toni scuri neutri (`#0E1117`, `#151922`) con accenti mirati, garantisce una base visiva di alta qualità, professionale e lontana dai cliché delle app Rust amatoriali.

## g5
### materie-dettaglio-scuro-1024
- [ALTA] Grid asimmetrico dei KPI sotto l'hero (3 card sopra, 2 card sotto con larghezze sfasate) → `.hero-stats-grid { display: grid; grid-template-columns: repeat(5, 1fr); gap: 12px; }` oppure 3 colonne fisse con span coerente.
- [ALTA] Bottone primario "Studia" con raggio a pillola (`border-radius: 9999px`) incoerente con il linguaggio Raycast/Linear squadrato delle card → `.btn-primary { border-radius: 8px; height: 36px; padding: 0 16px; font-weight: 500; font-size: 13px; }`.
- [MEDIA] Basso contrasto del badge "Esame mer 9 dicembre" (marrone spento su sfondo scuro) → `.badge-exam { background: rgba(245, 158, 11, 0.12); color: #fbbf24; border: 1px solid rgba(245, 158, 11, 0.25); border-radius: 6px; padding: 3px 8px; }`.
- [MEDIA] Indicatore circolare "68%" con arco gradiente critico per GPUI → sostituire con donut SVG a stroke solido e raggio fisso: `svg.gauge { width: 52px; height: 52px; } circle { stroke-width: 5; stroke: #3b82f6; }`.
- [BASSA] Nodi secondari della mappa concetti ("Riemann", "Taylor") con testo a 10px a contrasto debole → `.node-card { font-size: 12px; font-weight: 500; color: #f1f5f9; } .node-meta { font-size: 11px; color: #94a3b8; }`.

### calendario-settimana-scuro-1024
- [ALTA] Blocchi tratteggiati di studio ("Urti", "Serie n...") quasi invisibili sullo sfondo e titoli troncati a una riga → `.block-dashed { background: rgba(59, 130, 246, 0.08); border: 1px dashed rgba(147, 197, 253, 0.35); padding: 4px 8px; } .block-title { font-size: 12px; line-height: 1.2; white-space: normal; }`.
- [ALTA] Indicatore orario corrente (linea rossa 14:20): inizia a Giovedì ma attraversa Ven/Sab disorientando la colonna di "oggi" → confinare la linea al solo giorno corrente: `.current-time-line { grid-column: 4; width: 100%; border-top: 2px solid #ef4444; position: relative; }`.
- [MEDIA] Sovrapposizione di due toolbar con chip pillola (`border-radius: 9999px`) con eccessivo peso visivo → `.filter-chip { border-radius: 6px; height: 26px; padding: 0 8px; font-size: 12px; border: 1px solid rgba(255, 255, 255, 0.08); background: rgba(255, 255, 255, 0.03); }`.
- [MEDIA] Eventi compatti "Ripasso..." troncati con padding interno eccessivo → `.event-mini { height: 22px; padding: 0 6px; font-size: 11px; border-radius: 4px; display: flex; align-items: center; }`.
- [BASSA] Griglia del weekend (Sabato/Domenica) priva di separatori evidenti → `.calendar-col { border-right: 1px solid rgba(255, 255, 255, 0.05); }`.

### studio-scuro-1024
- [ALTA] Card della domanda socratica ("? Dal grafico, quanto vale...") con bordo marrone scuro che scompare nel fondo anziché essere il punto focale → `.prompt-card { background: rgba(245, 158, 11, 0.06); border: 1px solid rgba(245, 158, 11, 0.3); border-left: 4px solid #f59e0b; border-radius: 8px; padding: 12px 16px; }`.
- [ALTA] Taglio verticale delle card inferiori ("Prerequisiti", "Padronanza") a 1024px di altezza dovuto all'eccessiva altezza del grafico oscillazioni → ridurre il contenitore grafico da ~260px a `height: 190px;` e impostare `.studio-scroll { overflow-y: auto; max-height: calc(100vh - 56px); }`.
- [MEDIA] Tasto invio tondo (`border-radius: 50%`) disallineato dal composer e hint "Ctrl Invio" privo di respiro → `.btn-send { border-radius: 6px; width: 32px; height: 32px; } .shortcut-hint { font-size: 11px; color: #64748b; margin-right: 8px; }`.
- [MEDIA] Segmented control tab ("Socratico / Spiega / Esercita") con stato attivo poco distinguibile → `.tab-group { background: rgba(255, 255, 255, 0.05); padding: 2px; border-radius: 8px; } .tab-item[data-active="true"] { background: rgba(255, 255, 255, 0.12); color: #ffffff; font-weight: 500; }`.
- [BASSA] Legenda sotto il grafico sinusoidale compressa contro l'asse delle ascisse → `.chart-legend { margin-top: 12px; padding-top: 8px; border-top: 1px solid rgba(255, 255, 255, 0.06); font-size: 12px; color: #94a3b8; }`.

### ripasso-scuro-1024
- [ALTA] Fascia superiore della flashcard con gradiente marrone/arancio sfumato e sporco (rumore visivo non lineare e critico per GPUI) → `.flashcard { background: #161922; border: 1px solid #232736; border-top: 2px solid #f59e0b; background-image: none; }`.
- [ALTA] Tasto principale "Mostra la risposta [Spazio]" a pillola gigante (`border-radius: 9999px; height: 48px;`) stile mobile consumer → `.btn-reveal { border-radius: 8px; height: 40px; padding: 0 20px; font-size: 14px; font-weight: 500; }` con badge `.kbd-badge { background: rgba(0, 0, 0, 0.15); border-radius: 4px; padding: 2px 6px; font-size: 11px; }`.
- [MEDIA] Barra di progresso superiore a colore unico azzurro non allineata alla legenda a 3 stati ("Nuove 4", "In apprendimento 3", "Da ripassare 9") → `.progress-bar-split { display: flex; height: 6px; border-radius: 3px; overflow: hidden; } .seg-new { background: #3b82f6; } .seg-learn { background: #f59e0b; } .seg-review { background: #10b981; }`.
- [MEDIA] Istruzioni tastiera inferiori (`[Spazio] gira la carta 1 - 4 valuta...`) con testo scuro su fondo nero quasi illeggibile → `color: #94a3b8; font-size: 12px; gap: 8px;` con `.kbd { background: #1e293b; border: 1px solid #334155; border-radius: 4px; padding: 1px 5px; color: #f1f5f9; }`.
- [BASSA] Illustrazione molla-massa isolata in un riquadro a destra creando asimmetria vuota a sinistra → `.flashcard-content { display: grid; grid-template-columns: 1.3fr 0.7fr; align-items: center; gap: 24px; min-height: 220px; }`.

### strumenti-chiaro-1024
- [ALTA] Barra di ricerca principale con ombra sfocata pesante stile Google Search (`box-shadow` con blur ampio vietato/falso in GPUI) e altezza eccessiva → `.search-input { height: 40px; border-radius: 8px; border: 1px solid #cbd5e1; box-shadow: 0 1px 2px rgba(0, 0, 0, 0.05); background: #ffffff; }`.
- [ALTA] Sezione "Recenti" con 4 card distribuite su un grid a 3 colonne, lasciando un elemento orfano su seconda riga con 2 slot vuoti → `.recent-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 12px; }`.
- [MEDIA] Card strumenti nel tema chiaro prive di contrasto e bordo netto, sfumate nell'off-white → `.tool-card { background: #ffffff; border: 1px solid #e2e8f0; border-radius: 8px; box-shadow: 0 1px 2px rgba(0, 0, 0, 0.04); }`.
- [MEDIA] Tag filtri su due righe disallineate con chip pillola consumer → `.filter-row { display: flex; flex-wrap: nowrap; overflow-x: auto; gap: 8px; } .filter-pill { border-radius: 6px; height: 26px; font-size: 12px; }`.
- [BASSA] Box preview formule dentro le card (`↳ d/dx...`) a pillola con grigio sporco → `.formula-preview { border-radius: 6px; background: #f8fafc; border: 1px solid #e2e8f0; font-family: ui-monospace, monospace; font-size: 12px; color: #334155; }`.

### profilo-chiaro-1024
- [ALTA] Slider di intervallo con pomello tondo ("thumb") che crea una falsa affordance (sembra un controllo interattivo ma è una metrica statistica passiva) → rimuovere il thumb circolare e mantenere solo il segmento colorato: `.range-track { height: 6px; border-radius: 3px; background: #e2e8f0; position: relative; } .range-fill { height: 6px; border-radius: 3px; background: #3b82f6; }`.
- [ALTA] Ripetizione ossessiva di 3 bottoni completi (`[Correggi]`, `[Vedi osservazioni]`, `[Non usarlo]`) per ogni singola riga di tratto → condensare in un unico bottone secondario e icona overflow: `.row-actions { display: flex; gap: 8px; } .btn-detail { height: 28px; border-radius: 6px; border: 1px solid #cbd5e1; font-size: 12px; }`.
- [MEDIA] Box "La prova" anonimo e grigio chiaro che sembra un campo disabilitato anziché un insight AI → `.proof-box { background: #f8fafc; border-left: 3px solid #3b82f6; border-radius: 0 6px 6px 0; padding: 10px 14px; font-size: 12px; color: #334155; }`.
- [MEDIA] Badge "Fiducia alta / 41 osservazioni" incolonnato a destra senza coesione visiva → `.confidence-badge { display: inline-flex; align-items: center; gap: 6px; padding: 3px 8px; border-radius: 6px; background: #f0fdf4; border: 1px solid #bbf7d0; font-size: 11px; font-weight: 500; color: #166534; }`.
- [BASSA] Spaziatura verticale eccessiva tra le voci (`padding: 32px 0`) che causa scrolling inutile → `.trait-item { padding: 18px 0; border-bottom: 1px solid #f1f5f9; }`.

### oggi-scuro-1024
- [ALTA] Carico cognitivo insostenibile da "dashboard infinita" (11 widget verticali tra cui heat map semestrale, grafici a linee e doppi istogrammi) → rimuovere le metriche analitiche a lungo termine da "Oggi" e spostarle in una vista Analitica: limitare "Oggi" a Hero riprendi, 4 KPI sintetici, Timeline odierna, Dubbi OCR e Briefing 7 giorni.
- [ALTA] Grafico radiale concentrico a 4 cerchi ("Copertura dei concetti") incompatibile con GPUI (gradienti conici/archi complessi vietati) → sostituire con barre orizzontali lineari per materia: `.subject-bar-track { height: 6px; border-radius: 3px; background: #1e2330; } .subject-bar-fill { height: 6px; border-radius: 3px; }`.
- [MEDIA] Coesistenza anarchica di border-radius sui bottoni della stessa pagina (pillola su "Riprendi", 6px su "Inizia ora", 4px su "Conferma =1") → unificare al token: `.btn, .action-btn { border-radius: 6px; height: 30px; font-size: 12px; font-weight: 500; padding: 0 12px; }`.
- [MEDIA] Card "Dubbi sulla lettura" con confronto OCR a corpo 10px e formule non allineate alla baseline → `.ocr-diff-box { display: grid; grid-template-columns: auto 1fr; gap: 6px 12px; font-family: ui-monospace, monospace; font-size: 12px; background: rgba(0, 0, 0, 0.3); padding: 8px 12px; border-radius: 6px; }`.
- [BASSA] Griglia del "Briefing - 7 giorni" con card ad alto contrasto e testi compressi che duplicano la schermata Calendario → `.briefing-card { border: 1px solid rgba(255, 255, 255, 0.06); padding: 8px; border-radius: 6px; font-size: 11px; }`.

---

### I 3 interventi che cambiano di più
1. **Abolizione totale delle pillole (`border-radius: 9999px`) a favore dello standard Linear/Raycast**: Sostituire bottoni CTA, tag filtri e box di ricerca con un raggio uniforme di `6px` (controlli/input/chip) e `8px` (card compatte). Questo singolo cambio rimuove immediatamente la sensazione di template web/mobile consumer e conferisce il rigore di un'app desktop nativa.
2. **Perimetrazione con bordi 1px e azzeramento ombre sfocate (GPUI-ready)**: Eliminare ombre diffuse e gradienti decorativi sfumati; strutturare la separazione visiva unicamente tramite `border: 1px solid rgba(255, 255, 255, 0.08)` (scuro) o `border: 1px solid #e2e8f0` (chiaro). Garantisce contrasto nitido e traducibilità istantanea in GPUI senza cali di framerate.
3. **Drastica potatura del carico cognitivo nella schermata "Oggi"**: Riconvertire la dashboard da visualizzatore esaustivo di tutto il database universitario a cabina di regia del singolo giorno di studio, espellendo grafici semestrali e heatmap storiche verso una sezione dedicata.

---

### Ciò che funziona già e va preservato
- **Architettura del guscio applicativo**: Rail laterale sinistro compatto e titlebar con breadcrumbs e palette `Ctrl+K` pulita, ergonomica e ben proporzionata allo spazio desktop.
- **Densità e sostanza accademica**: La modellazione dei dati (concetti solidi/incerti, stima di confidenza `62 ± 9`, verifica OCR letta vs attesa, compiti socratici) è eccellente e distingue il prodotto dai comuni to-do manager generici.
- **Palette cromatica scura di base**: Il blu-grigio notte (`#0f1117` / `#161922`) con accenti cromatici dedicati per ciascuna materia (blu Analisi, arancio Fisica, verde Geometria, viola Chimica) crea un'atmosfera di concentrazione professionale e leggibile.
