# Revisione dei mockup UI v2 (D-08)

Revisione con `antigravity` (agy-ui, modello Gemini 4 Argon high per il primo giro, Flash `--rapido` per il secondo) sulle catture 1440 e 1024 di tutte le schermate, nei due temi. Il primo giro (3 chiamate da 12 catture, Argon) è scaduto a 15 minuti con risposta parziale (solo Oggi); il secondo (5 chiamate da 5-7 catture, Flash) è andato a buon fine. L'esito integrale è in `REVISIONE-agy-grezza.md` (g1-g5). Quota Argon: da 85,1% a 72,8% dopo il primo giro.

## Corretto in questa voce

| Punto | Gravità | Esito |
|---|---|---|
| Corner Aura: 180° in materie, 135° altrove (nel 135° con fascia di 88 px il gradiente finiva con un taglio netto sul bordo inferiore della fascia) | ALTA (coerenza) | Corretto: **180°, da `color-mix(c 22%)` a trasparente al 100%**, in tutti i file (linguaggio, oggi, materie, banco, profilo, impostazioni, primo-avvio, ripasso). Perché: una sola direzione, nessun taglio, in GPUI è un `linear_gradient(180°)` a due stop |
| Guscio diverso fra pagine: icone della rail (sun/house/layout-dashboard, library/book-open…), badge (4, 12, 14, 15, 7, 23), voci di breadcrumb (`Athena › X`, nessuno in calendario), testo della ricerca (5 varianti), icona del marchio, iniziali e nome dell'avatar (GM, AM, MR, G, GR, SM) | ALTA | Corretto: icone uguali in tutte le pagine, un solo badge (Ripasso 23, stile `.rbd`), breadcrumb `<b>Pagina</b>`, ricerca «Cerca o chiedi ad Athena», marchio sparkles, avatar «Marco Rossi / MR» (oggi dice ora «Marco») |
| Altezza della finestra (860 px in alcune pagine, a tutta altezza in altre) e ricerca che andava a capo in ripasso | ALTA | Corretto con blocco comune a ≥1101 px: `.win` a tutta altezza, ricerca 264×32 px, raggio `--r-sm`, avatar 28 px con lo stesso gradiente |
| Calendario: chevron al posto di frecce e Profilo/Impostazioni ancorati in fondo alla rail | MEDIA | Corretto (frecce ← →, rail come le altre) |
| Catture in tema chiaro di Materie dettaglio con la rail sbiadita | BASSA | Non era un difetto: capture a metà animazione d'ingresso. Ricatturate con `#fermo` |

## Esito degli ALTA per schermata (agy, 1440 e 1024)

Esito: **C** corretto, **N** non accolto (motivo), **P** decisione del proprietario. Nessun R rimasto. Le MEDIA/BASSA non elencate restano suggerimenti per il porting.

**Oggi**
- C: troppe CTA piene nei dubbi OCR. «Conferma» passa a `.btn.soft` (accento tenue), la sola primaria resta «Inizia ora».
- C: assi dei grafici a `fg2` (`.ax`, `.axm`; anche assi di banco, studio, ripasso).
- C: Briefing coerente col Piano di oggi (aggiunto «14:30 Limiti notevoli», ora corrente 14:12).
- C (chiaro): ricerca poco visibile, stesso blocco comune.
- P: pagina di ~3300 px, 14 card, dati ripetuti 4 volte: decisione del proprietario, resta segnalata.
- N: `.scan` con righe e Caveat non traducibili: nel porting il manoscritto è l'immagine della fonte (K-21), non CSS.
- N (chiaro): fondo diverso del Piano di oggi: è il tono `raised` voluto per la riga corrente.

**Materie**
- C: footer Fisica 1 con pill sovrapposti: era la transizione delle azioni rapide a metà, catturata dopo il toggle `#hover`; ora senza transizione all'avvio, e le catture usano `#fermo`.
- C: giorni all'esame incoerenti (19/26/45/58 contro 27/36/63/82): erano i contatori animati catturati a metà; con `#fermo` danno 27, 36, 63, 82 come sidebar e brief. Corretto anche «Mancano 23 giorni» di linguaggio.html (27).
- N (chiaro): card pastello «da giocattolo»: l'aura al 22% è la firma v2 approvata.
- C: 5 stat card dense → 4 più ariose (padding 16/18, gap 16, 2 colonne sotto 1100 px; tolto «Tempo studiato», già in Profilo e nel grafico, sottotitoli su una riga).
- C (chiaro): connettori della mappa a `fg2` con opacità .6 (frecce comprese).
- N: ultima fonte e «Aggiungi PDF» tagliati: il pannello scorre dentro la finestra.

**Calendario**
- C: blocchi da 60 min: titolo su due righe (line-clamp 2), icona 11 px, ora del giorno 56 px, metadati a `fg2` (passati con opacità .82, nel chiaro `fg`).
- C (chiaro): tratteggiati con fondo 9% e bordo pieno del colore.
- C: rail identica alle altre (stesse icone, badge 23, separatore, Profilo e Impostazioni in fondo); verificato a 1440 e 1024. Il solo elemento in più è la riga «Sincronizzato alle 14:09» di Oggi, che è di quella pagina.

**Strumenti**
- C: stella dei preferiti sempre visibile (`fg2`, opacità .85).
- C: Recenti e Preferiti su 4 colonne (2 sotto 860 px) e slot «Tocca una stella per aggiungere» in Preferiti: niente orfani né slot vuoti.
- N: dot colorati nei filtri: tinta del dominio (D-01).

**Banco**
- N: «V» al posto di ∨: il glifo è già `∨` (U+2228); Geist lo disegna simile a una V. Font matematici KaTeX/STIX non sono caricabili in GPUI come tali: nel porting il tipografico è `athena-typeset`.
- C (scuro e chiaro): testi di aiuto (`.hint`) e assi a `fg2`.
- N (chiaro): formula con `\lor` e KaTeX: stesso motivo.

**Studio**
- C (scuro e chiaro): domanda socratica in tinta accento con barra sinistra (prima corallo di Fisica, che sembrava un errore).
- C (chiaro): breadcrumb a `fg2` in tutte le pagine.
- N: effetto matrioska: il contenitore è la card della conversazione con riquadri di lavoro dentro; è la gerarchia voluta.

**Ripasso**
- N (scuro, 1024): gradiente della card: è lineare, ammesso dal brief, e coincide con l'aura.
- N: «m» e «k» in font matematico: sono già corsivo serif.
- N (chiaro): rail attiva «illeggibile»: nella cattura è testo `fg` su pill accento tenue, leggibile; il rilievo non regge.
- N: CTA «Mostra la risposta» nera/senza pill: la pill e l'accento sono il linguaggio v2.

**Profilo**
- N: tre bottoni per tratto: già gerarchici (Correggi con bordo, gli altri senza).
- C: barre di stima: glow del cursore sostituito da ombra netta, etichette dell'asse a `fg2`, nel chiaro traccia più scura e fascia più piena.
- N (chiaro): card piatte: bordo e ombra sono quelli del linguaggio.

**Impostazioni**
- C: sezione attiva del sotto-menu assente (stile solo su `aria-current=page`, usato `true`).
- N: controlli a larghezze diverse: allineati a destra su una riga, come in Linear/Raycast.
- C (chiaro): segmented control con fondo più scuro e ombra sul segmento attivo.
- C (chiaro): interruttore spento con cursore bianco e ombra (era nero).

**Primo avvio**
- N: popover senza backdrop né freccia: ha l'anello di evidenza sul bersaglio e la sua freccia; il backdrop scurente non rientra nei vincoli GPUI del brief.
- C: badge «23» su Ripasso rimosso (zero dati al primo avvio); anche «Importa le fonti» in basso diventa secondaria.
- N (chiaro): popover mimetizzato: ha già bordo e ombra `sh-float`.
- C: numeri dei passi con fondo e bordo accento più forti.

**Catture 1024**
- C: KPI sotto l'hero (ora 4 card).
- N: pill del bottone «Studia»/«Mostra la risposta»: scelta del linguaggio.
- C: blocchi tratteggiati del calendario; N: linea dell'ora confinata a oggi (standard dei calendari, resta su tutta la riga).
- C: domanda socratica; N: card inferiori di Studio tagliate: scroll della pagina.
- C: Recenti 4 colonne; N: ombra della ricerca (ammessa, già lieve).
- C: cursore delle barre di Profilo; N: tre bottoni (sopra).

**Conteggio ALTA vagliati**: C 31 (3 del primo giro + 11 + 17), N 23, P 1.

## Voci K-* nuove proposte dai mockup

- **K-17 GraphMap**: grafo di prerequisiti con nodi per padronanza, archi, hover che evidenzia (Materie dettaglio, anche banco).
- **K-18 Avatar** (o aggiungere a K-11): iniziali con gradiente della tinta.
- **K-19 Stat card compatta**: valore tabulare + etichetta + dettaglio su due livelli (le 5 stat del dettaglio materia, i KPI di Oggi).
- **K-20 Blocchi di calendario**: BlockCard con tipi lezione/studio/ripasso/esame, stato tratteggiato e troncamento su due righe.
- **K-21 Rigatura di quaderno / manoscritto**: componente `Scan` che mostra l'immagine della fonte con il testo letto a confronto (sostituisce `repeating-linear-gradient` e font corsivo).
- **K-22 Segmented con contatore** e **chip di filtro con pallino** (domini degli strumenti).

## Rimasto

- P: lunghezza di Oggi e dati ripetuti (decisione del proprietario).
- Freccia del popover del tour (primo-avvio) sotto l'anello di evidenza: da rivedere nel porting (BASSA).
- Aura 180°: decisa, applicata ovunque.

## Studio v3 (Athena S-11, 2026-11-13)

Revisione `agy-ui revisione` (Gemini 3.8 Flash high; Argon a quota zero) sulle 6 catture `studio-v3-*`. Esito: **C** corretto, **N** non accolto.
- ALTA C: Lezione guidata ripetuta tre volte → la tessera in evidenza dice «In corso nella chat» con «Indice dei passi», tolta dalle Uscite.
- ALTA C: manca «passo precedente» → pulsante ← nella riga della lezione.
- ALTA C: due primarie in fondo (Avanti e invio) → invio secondario finché il campo è vuoto.
- ALTA C/N: «Nuova nota» nella scheda Quaderno e «Salva nella nota» → «Aggiungi al quaderno» come sulle figure; N: «Crea nota» resta anche in Fonti (come NotebookLM, riferimento del proprietario).
- ALTA C: a meno di 1150 px aprire un pannello laterale comprime l'altro.
- MEDIA N: ricerca web ridotta a una riga: è nel riferimento NotebookLM del proprietario.
- MEDIA C: metadati con ellissi, «intera» dentro il sottotitolo, area di clic della casella 34 px.
- MEDIA C/N: tessera orfana su due colonne; N: Flashcard aggiunte (rinviate, D4) e «Mappa concettuale».
- MEDIA C: filetto sotto le tre testate; spunta sulla voce scelta del menu di riga, «Metti a fuoco» con mirino; N: menu che si apre in su (lo fa `menu_dropdown` nel porting).
- MEDIA C: scheda della citazione sopra la riga, con ponte per il mouse; N: ombra più leggera nel chiaro (`sh-float` è del linguaggio).
- MEDIA C: note del Quaderno con hover e menu «…».
- BASSA: non applicate (allineamento A/B, griglia nel chiaro, trattini spenti nello scuro).
