# Metodologie: zed-ui

Pattern trasversali osservati nelle 4 schede (Zed rev cb38974d3f5c, `crates/ui` e `crates/picker`, GPL-3.0-or-later,
`solo-idea`). Fonte `solo-idea`: solo idee a parole, nessun file:riga della fonte e nessun codice; chi le adotta parte da
qui e dalle schede, non dal sorgente. Per ognuna: dove la descrive la scheda, e se Kosmos la fa già.

## 1. Un solo componente di base, gli altri lo avvolgono

Tutti i pulsanti avvolgono un pulsante base che tiene focus, stati, accessibilità e raggi per lato; il concreto inoltra i
builder (scheda pulsanti, §Metodologia). Allo stesso modo un solo menu serve dropdown, tasto destro, comparsa e palette:
cambia solo l'innesco (scheda menu-avvisi, §Metodologia). In Kosmos c'è lo stesso principio in `components/interact`
(unico posto per focus, anello, ruolo, hover e pressione) e in `MenuBuilder`/`MenuItemSpec`; il picker generico
(proposta 08) lo estenderebbe agli overlay a elenco.

## 2. Delegato con default al posto di molti parametri

Il picker non possiede i dati: chiede a un delegato conteggio, selezione, disegno e conferma; quasi tutto il contratto
ha un default, così un caso semplice costa poche funzioni (scheda picker, §Metodologia). La presentazione (modale,
popover, incorporato) è un enum, non tre componenti. In Kosmos oggi la palette è legata a `Command`; l'idea vale per
la proposta 08.

## 3. Aggiornamento in due tempi e conferma in sospeso

Alla nuova query l'elenco si ricalcola subito coi dati che ci sono e di nuovo a calcolo asincrono finito; Invio arrivato
nel mezzo aspetta il risultato giusto invece di agire su quello vecchio (scheda picker, §Stati, §Focus). È una regola di
correttezza utile a ogni ricerca asincrona di Kosmos (palette con `on_palette_query`, `Combobox` se diventa asincrona).

## 4. Offset di testo in byte, provati con testo non ASCII

Le posizioni evidenziate sono in byte UTF-8 e si sommano quando si uniscono più parti; il test usa l'alfabeto greco
(scheda picker, §Test). Kosmos lavora in italiano, con accenti che `fuzzy_score` ignora: la proposta 02 deve riportare
le posizioni sul testo originale e provarle su lettere accentate.

## 5. La tastiera vince finché il mouse non si muove

Il menu ricorda chi ha dato l'ultimo input: un tasto premuto col puntatore fermo sull'innesco di un sottomenu non lo
chiude; solo un movimento del mouse restituisce il controllo al puntatore (scheda menu-avvisi, §Stati). Il focus si dà al
menu due fotogrammi dopo l'apertura, perché il contenuto rinviato non è ancora nell'albero del focus; alla chiusura torna
all'elemento di prima solo se era nel menu. In Kosmos non c'è oggi una prova di queste regole: proposta 05.

## 6. Logica geometrica in funzioni pure

Guide di rientro (pila di profondità), voci appiccicose (àncora e deriva), ridistribuzione delle colonne (propagazione coi
minimi) e pollice della scrollbar sono funzioni pure testate a parte dall'elemento che disegna (scheda indicatori,
§Metodologia, §Test). Kosmos lo fa già in parte (`components/tree/flat.rs` per le righe dell'albero,
`plot/chart/radar_geom.rs`); è la forma da tenere per le proposte 12 e 14.

## 7. Stato temporaneo per id, senza stato nel chiamante

Il riscontro «copiato» vive in uno stato legato all'id dell'elemento e decade con un timer in background, senza polling e
senza che la vista lo tenga (scheda pulsanti, §Prestazioni). Per Kosmos la durata va da `Motion` e col movimento ridotto il
cambio è immediato (proposta 03).

## 8. Gesti con anteprima e conferma a fine gesto

Il trascinamento del divisore lavora su un'anteprima e conferma al rilascio; il carico del trascinamento porta l'id del
proprietario per ignorare tabelle estranee (scheda indicatori, §Metodologia). Kosmos ha già trascinamenti (righe
dell'albero, `dragging` in `components/tree/render.rs`); il controllo del proprietario è un'idea da verificare lì.

## 9. Lacune della fonte da non copiare

La fonte non dà ruolo né valore a barre di avanzamento, avatar e indicatori, non gestisce le frecce nelle schede e non
offre la tastiera sul divisore delle colonne; scrive alcuni colori e durate nel componente (schede indicatori e pulsanti).
In Kosmos sono vietati dalle guardie (`style_guard`, `interact_guard`) e ogni voce derivata deve aggiungere ciò che manca
(ruolo, frecce, etichetta in `Labels`).

## 10. Prove come test di comportamento con finestra

I menu e il picker sono provati con una finestra reale e fotogrammi forzati, non con istantanee; il banco del picker usa
un delegato finto fatto di booleani «selezionabile sì/no» (schede menu-avvisi e picker, §Test). I pulsanti invece non
hanno test, solo anteprime di catalogo. Kosmos ha sia le catture (`scatta.sh`, `regressione.sh`) sia i test GPUI: le voci
RCP-zed-ui-05 e 07 chiedono i secondi.
