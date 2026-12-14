# Revisione di fedeltà app ↔ mockup, G-23 e T-09 (athena-grafici)

Data 2026-11-21. Revisore: Antigravity (gemini-3.8-flash-high), 5 chiamate, una per famiglia di tavole, su 15 tavole
(scuro 1280 e 760, chiaro 1280), ritagliate in mockup e app. Escluse per brief: differenze di dati, stati senza clic
(cassetto, menu, tooltip), guscio esterno del mockup nell'area a tutto schermo, font di sistema, e le decisioni già prese
(`REVISIONE.md` dei mockup: nomi della finestra d'uscita, griglia tastiera 4+2+4, coordinate con «;»).

**Riepilogo: 36 ALTA, 40 MEDIA, 13 BASSA.**

Prefissi: I banco incorporato, A area 2D, T area 2D con tastiera, S area 3D, M simulazione. Gli ID sono sequenziali
per famiglia nell'ordine del documento. Dove una riga dice «vale anche per X» la differenza si ripete nelle altre tavole.

Note del vaglio (Claude): letto per campione A T-760 e S-1280, confermati. Le classi CSS e i colori citati da Antigravity
sono riferimenti suoi al mockup, non verificati nel codice; i riferimenti `file:riga` dell'app non sono verificati.
«Manca Salva / Non salvate» (A, T, S) può dipendere dalla scena di cattura senza sorgente (`save.target` assente):
da verificare prima di trattarlo come difetto. Il «Parametri» fluttuante e «Anima/Riadatta vista» sul canvas
(A, T, M) e il cassetto «Oggetti» aperto a 760 px (A, T, S, M) compaiono in più tavole: sono i difetti più trasversali.

## Banco incorporato (G-23)


### incorporato-banco-chiaro-1280

1. `I-1` | ALTA | Manca la colonna sinistra dedicata e persistente dei parametri: nel mockup è presente una colonna fissa di 292px (`.fields1`) con campi sempre visibili e interattivi (input «Funzione f(x)» con help, input «Intervallo del grafico», slider continuo da -5 a 5 con pulsante play per «Parametro a», input «Punto della tangente x₀»); nell'app la colonna è assente ed è sostituita da una barra orizzontale a fisarmonica compressa («PARAMETRI Funzione x^3-3*x [v Modifica]») che nasconde tutti i controlli (vale anche per incorporato-banco-scuro-1280) | Colonna sinistra / Centro-alto sotto la toolbar
2. `I-2` | ALTA | Manca la tabella strutturata «Punti notevoli»: nel mockup sotto il grafico è presente una card a tutta larghezza con testata (lucchetto e dicitura «5 · sola lettura, calcolati dal motore») e tabella a 4 colonne («Ruolo», «Punto esatto», «Approssimato», «Perché») con indicatori a pallino colorato; nell'app è sostituita da 4 riquadri sintetici («zero», «massimo», «minimo», «flesso») con coordinate grezze in testo a spaziatura fissa senza spiegazioni matematiche né approssimazioni (vale anche per incorporato-banco-scuro-1280) | Centro-basso sotto il grafico / Centro-alto sopra i pannelli
3. `I-3` | ALTA | Sovrapposizione e collisione delle etichette nel grafico: nel mockup le etichette dei punti notevoli («Max (-1, 2)», «Min (1, -2)», «Flesso», «−√3», «√3») sono chiaramente distanziate e provviste di alone di stacco sullo sfondo; nell'app, nel punto (0, 0), le etichette «flesso» e «intersezione asse y» sono stampate una sopra l'altra risultando illeggibili, e i marker sono quadratini blu vuoti anziché cerchi pieni bicolore r=5px (vale anche per incorporato-banco-scuro-1280) | Riquadro centrale del grafico, origine degli assi (0, 0)
4. `I-4` | ALTA | Manca il badge di verifica del motore nel grafico: nel mockup l'intestazione della card «Grafico» include a destra il chip pillola verde «✓ Verificato dal motore» (`.chip.ok`); nell'app il badge manca del tutto e sono presenti un pulsante anomalo «Riadatta vista» e un testo di suggerimento mouse non previsti (vale anche per incorporato-banco-scuro-1280) | Intestazione superiore della card Grafico
5. `I-5` | MEDIA | Presenza non prevista del pannello «Passaggi»: nel mockup del banco l'area di lavoro è divisa unicamente tra Parametri a sinistra e Grafico + Tabella a destra; nell'app la metà sinistra è occupata da un pannello a schede «Passaggi» (Dominio, Simmetria, Intersezioni, Derivata) che comprime la larghezza del grafico e viene tagliato in basso dalla barra di stato (vale anche per incorporato-banco-scuro-1280) | Metà sinistra dell'area centrale
6. `I-6` | MEDIA | Barra strumenti del grafico incompleta: nel mockup la barra flottante in alto a destra nel canvas (`.gv-bar`) contiene 7 pulsanti con separatore (Adatta vista, Zoom -, Zoom +, Mostra legenda, separatore verticale, Stacca in finestra con icona popout, Esporta con icona download, Espandi a schermo intero); nell'app mancano il separatore verticale, il pulsante «Stacca in finestra» e il pulsante «Esporta» (vale anche per incorporato-banco-scuro-1280) | Angolo superiore destro all'interno del grafico
7. `I-7` | MEDIA | Legenda del grafico impoverita: nel mockup la barra orizzontale inferiore (`.gv-leg`) include chip a pillola cliccabili per ogni elemento visualizzato (linea continua blu f(x), tratteggio arancione f'(x), tratteggio viola y=a, linea ciano tangente t, pallino giallo Punti notevoli); nell'app sono presenti solo due etichette statiche per f(x) e Punti notevoli (vale anche per incorporato-banco-scuro-1280) | Bordo inferiore della card Grafico
8. `I-8` | BASSA | Badge di categoria e allineamento nella testata del banco: nel mockup è presente un badge a pillola con icona sigma «Σ Analisi» affiancato al blocco titolo/sottotitolo; nell'app manca l'icona sigma «Σ» e il testo «Analisi» è allineato sulla stessa linea del titolo «Studio di funzione», impoverendo la gerarchia del sottotitolo (vale anche per incorporato-banco-scuro-1280) | Barra di testata dell'area di lavoro, accanto al titolo
9. `I-9` | BASSA | Presenza della barra console inferiore e pulsante tastiera flottante: nel mockup il banco massimizza l'altezza utile senza elementi inferiori; nell'app sono presenti la barra «Console / Mostra console» e l'icona flottante della tastiera virtuale che sottraggono oltre 40px verticali causando lo scroll prematuro dei contenuti (vale anche per incorporato-banco-scuro-1280) | Fondo finestra a tutta larghezza e angolo inferiore destro

### incorporato-banco-scuro-1280

10. `I-10` | MEDIA | Contrasto insufficiente e assenza di mascheratura per il testo sovrapposto sul grafico scuro: nel mockup lo sfondo scuro del grafico (`#151922`) usa linee griglia discrete (`rgba(255,255,255,0.07)`) e testi con contorno `paint-order: stroke; stroke: var(--bg); stroke-width: 3.5px`; nell'app il testo duplicato all'origine e le etichette degli assi su fondo scuro creano un blocco luminoso privo di stacco ottico | Centro del grafico, coordinate (0, 0) e asse y
11. `I-11` | BASSA | Basso contrasto della barra parametri compressa in tema scuro: la barra «PARAMETRI Funzione x^3-3*x» utilizza uno sfondo scuro poco differenziato con testo grigio a basso contrasto e icona cursori poco leggibile, rendendo poco percepibile la possibilità di modificare i parametri | Striscia orizzontale sopra le card di lettura

### incorporato-banco-scuro-760

12. `I-12` | ALTA | Mancato collasso a colonna singola del layout responsive: nel mockup a larghezza 760px la griglia a due colonne collassa verticalmente in colonna singola (`grid-template-columns: 1fr`), posizionando prima la card Parametri a piena larghezza (~700px) e subito sotto il Grafico a piena larghezza; nell'app il layout forza due colonne affiancate compresse (~330px ciascuna), soffocando il grafico e rendendo i dati illeggibili | Tutta l'area di lavoro centrale
13. `I-13` | ALTA | Scomparsa totale del badge di categoria e del sottotitolo nella testata: nel mockup a 760px la testata preserva il titolo, il sottotitolo con ellissi e il badge «Σ Analisi»; nell'app il badge di categoria e il sottotitolo descrittivo sono stati completamente rimossi, lasciando solo la stringa «Studio di funzione» isolata | Barra di testata del banco, centro-sinistra
14. `I-14` | ALTA | Gravi collisioni e troncamenti testuali nel grafico compresso: nel mockup il canvas mantiene proporzioni adeguate a tutta larghezza; nell'app a 330px l'etichetta «massimo» sbatte contro il numero «2» dell'asse, l'asse y invade il punto zero e la riga informativa superiore viene troncata e sovrapposta («Trascina per spostare · C... na i p») | Card del grafico, canvas e testata
15. `I-15` | MEDIA | Disposizione asimmetrica e disallineata delle card di lettura (readout): nel mockup la visualizzazione a 760px mantiene ordine verticale; nell'app le 4 card di readout si spezzano su due righe in modo asimmetrico (3 card sulla prima riga e la quarta «flesso» isolata a sinistra sulla seconda riga), lasciando un ampio vuoto antiestetico a destra | Fascia immediatamente sotto la barra parametri
16. `I-16` | MEDIA | Invasione verticale della barra di navigazione inferiore flottante: nel mockup la barra rail a 760px rimane sul lato sinistro ridotta a sole icone; nell'app viene disegnata una barra inferiore flottante a capsula con 8 voci che, sommata alla barra console, sottrae oltre 100px di altezza utile lasciando al banco un'area visibile inferiore a 280px | Bordo inferiore dello schermo
17. `I-17` | BASSA | Indicatore della scorciatoia da tastiera rimosso dal pulsante Esegui: nel mockup il pulsante primario conserva il badge «Ctrl ↵»; nell'app a 760px il pulsante mostra solo il testo «Esegui» senza l'indicazione del comando rapido | Angolo in alto a destra della testata del banco

## Area di lavoro 2D


### area-lavoro-chiaro-1280

1. `A-1` | ALTA | Manca il blocco primario di stato e salvataggio/esportazione in alto a destra: nel mockup sono presenti l'indicatore di modifiche con pallino arancione «● Non salvate», il menu a discesa con label «Esporta ˅» e il pulsante primario blu «Salva» (`bg-blue-600`, testo bianco, `rounded-md`), mentre nell'app mancano sia «● Non salvate» sia «Salva» (`apps/athena-desktop/src/graph/workspace/mod.rs:160` lo esclude se non c'è `save.target`), ed «Esporta» è frammentato in tre minuscole icon-button senza etichetta (`export.rs:85-98`) (vale anche per area-lavoro-scuro-1280 e area-lavoro-scuro-760) | Barra superiore (header in alto a destra)
2. `A-2` | ALTA | Presenza indebita del pannello fluttuante «Parametri» e dei pulsanti «Anima» e «Riadatta vista» sull'area grafica: nel mockup il canvas è completamente pulito e privo di overlay opachi (i parametri stanno esclusivamente nel pannello laterale), mentre nell'app `CanvasView` inietta la barra header interna (`CANVAS_HINT`, «Anima», «Riadatta vista», `canvas/mod.rs:420-443`) e un box opaco `Parametri` largo 240px (`canvas/view.rs:77`) che occlude le curve nel quadrante in alto a destra (vale anche per area-lavoro-scuro-1280 e area-lavoro-scuro-760) | Area grafica canvas (angolo superiore destro del grafico)
3. `A-3` | ALTA | Gruppo «Tangente» assente al primo livello della barra strumenti: nel mockup la barra strumenti espone 5 categorie distinte con selettore a discesa (`Sposta`, `Punto ˅`, `Analisi ˅`, `Tangente ˅`, `Misura ˅`), mentre nell'app `Tangente` è stata declassata a voce secondaria dentro `Analisi` (`tools.rs:117`), e il pulsante `Misura` appare privo del chevron `˅` (vale anche per area-lavoro-scuro-1280 e area-lavoro-scuro-760) | Barra degli strumenti (seconda riga, centro-sinistra)
4. `A-4` | ALTA | Barra di stato inferiore quasi totalmente vuota: nel mockup la barra inferiore espone a sinistra icona e strumento attivo con guida contestuale (`[⇲] Sposta t selezionata · trascina A per spostare... Canc... Esc...`) e a destra il badge ambra `◎ Aggancio: Zero (-√3, 0)`, le coordinate `x = -1,732  y = 0,000`, la scala `1:1` e il passo `Δ = 1`; nell'app quando lo strumento è `Move` il testo a sinistra viene soppresso (`tools.rs:105-106`) e a destra appare unicamente il testo `Esc per tornare` (`mod.rs:220`) (vale anche per area-lavoro-scuro-1280 e area-lavoro-scuro-760) | Barra di stato inferiore (footer)
5. `A-5` | MEDIA | Struttura e allineamento toolbar vs barra superiore sbilanciati: nel mockup la barra superiore contiene solo titolo, stato modifiche e azioni globali (Esporta, Salva, Esci), mentre Undo/Redo e il toggle del pannello laterale aprono la barra strumenti a sinistra, e i controlli vista (Griglia, Centra, 1:1, Fullscreen) chiudono la barra strumenti a destra; nell'app la barra superiore ospita una fila disordinata di 13 icon-button ammassate (`mod.rs:141-182`), lasciando la seconda riga vuota a destra (vale anche per area-lavoro-scuro-1280) | Barra superiore e barra strumenti (estremità destra e sinistra)
6. `A-6` | MEDIA | Titolo della barra superiore privo di espressione matematica e contesto: nel mockup il titolo riporta l'espressione corrente formattata e il contesto (`Area grafica · f(x) = x³ - a · x` con breadcrumb pill `< Analisi 1 > Studio`), mentre nell'app è renderizzata solo la stringa statica «Area grafica» senza formula né badge di ritorno (`mod.rs:140-155`) (vale anche per area-lavoro-scuro-1280 e area-lavoro-scuro-760) | Barra superiore (in alto a sinistra)
7. `A-7` | MEDIA | Intestazione del pannello laterale errata e priva di azioni rapide: nel mockup il titolo è «Algebra» con badge conteggio `8`, affiancato a destra dal pulsante tastiera virtuale `[⌨]` e dal pulsante rapido `+`; nell'app il titolo è «Oggetti» (`mod.rs:235`), il badge segna `9`, e l'header non ha pulsanti poiché l'aggiunta è demandata a un pulsante a fondo lista e la tastiera è nella barra superiore (vale anche per area-lavoro-scuro-1280) | Pannello laterale (header del pannello oggetti)
8. `A-8` | MEDIA | Rappresentazione card oggetti con stringhe DSL grezze invece di formattazione algebrica: nel mockup lo slider mostra come etichetta pulita `a = 3` e le funzioni espongono sottotitoli informativi («derivabile su ℝ», «definita su ℝ · massimo g(0) = a»); nell'app viene stampata la sintassi interna letterale `a=slider(-5,5,0.1,3)` e `f(x)=x^3-a*x` (`algebra.rs:206`), appesantendo la lettura (vale anche per area-lavoro-scuro-1280) | Pannello laterale (lista righe algebra)
9. `A-9` | MEDIA | Slider del parametro privo del pulsante di animazione Play: nel mockup la riga dello slider per `a = 3` presenta a destra della barra di scorrimento l'icona Play `▷` per avviare l'animazione direttamente dall'elemento; nell'app lo slider termina a destra con l'estremo numerico `5` e il play è stato delegato a `None` (`algebra.rs:223`) e al pulsante fluttuante sul grafico (vale anche per area-lavoro-scuro-1280) | Pannello laterale (riga slider parametro `a`)
10. `A-10` | MEDIA | Stile visivo della riga selezionata non conforme al mockup: nel mockup la riga attiva/selezionata ha un contorno perimetrale blu continuo (`border: 1.5px solid #3b82f6`, `rounded-lg`) e sfondo coordinato a contrasto; nell'app la card selezionata presenta un bordo tratteggiato con marker verticale arancione/marrone a sinistra (`ObjectRow` con stile non allineato) (vale anche per area-lavoro-scuro-1280) | Pannello laterale (riga attiva `Q=interseca_vicino`)
11. `A-11` | MEDIA | Assenza di callout ricchi per i punti notevoli sul canvas: nel mockup i punti salienti mostrano chip/badge con nome e coordinate complete (es. `Max (-1, 2)`, `Min (1, -2)`, `A (2, 2)`, `Zero (-√3, 0)`), mentre nell'app compaiono solo lettere secche mono-carattere (`M`, `P`, `Z`) prive di coordinate e di ring di focus visivo (vale anche per area-lavoro-scuro-1280) | Area grafica canvas (punti sul tracciato delle curve)
12. `A-12` | MEDIA | Card di errore priva del pulsante di correzione rapida: nel mockup la riga con errore sintattico (`k(x) = sin(x²`) espone il chip interattivo `🪄 Correggi in sin(x²)`, mentre nell'app l'errore è un messaggio statico non azionabile senza pulsante di auto-riparazione (`algebra.rs:199`) (vale anche per area-lavoro-scuro-1280) | Pannello laterale (card errore sintattico)
13. `A-13` | BASSA | Assenza del pulsante menu contestuale `···` sulla riga attiva: nel mockup la riga attiva espone l'affordance visiva `···` in alto a destra per aprire opzioni (colore, tratteggio, elimina), mentre nell'app il menu è nascosto dietro interazione contestuale senza icona visibile (`algebra.rs:227`) (vale anche per area-lavoro-scuro-1280) | Pannello laterale (angolo destro della card selezionata)
14. `A-14` | BASSA | Terminazione degli assi cartesiani senza freccia direzionale: nel mockup l'asse delle ascisse termina all'estremo destro con una freccia direzionale piena `►` e la lettera `x`, mentre nell'app gli assi sono segmenti continui senza freccia terminale (vale anche per area-lavoro-scuro-1280) | Area grafica canvas (estremità destra asse x)

### area-lavoro-scuro-1280

15. `A-15` | MEDIA | Contrasto e saturazione delle curve e degli assi insufficienti su sfondo scuro: nel mockup scuro le curve brillano con tonalità ad alta luminanza (arancione vivo `#fb923c`, ciano brillante `#38bdf8`, turchese `#2dd4bf`) e gli assi hanno una griglia delicata ma nitida (`#1e293b`); nell'app la retta orizzontale arancione `r(x)=4.2` e la curva cubica blu risultano spente e poco contrastate rispetto allo sfondo scuro di fondo (`#0f172a`), compromettendo la leggibilità dei dettagli | Area grafica canvas (curve e griglia di fondo)
16. `A-16` | MEDIA | Trattamento cromatico della card in stato di errore non armonizzato col tema dark: nel mockup scuro la card con errore ha un fondo scuro vinaccia/bordeaux (`#451a1a`) con bordo rosso desaturato e testo nitido; nell'app la gestione degli stati di errore e undefined nel tema scuro ricade su un contorno tratteggiato ocra/arancio con scarso contrasto percepito | Pannello laterale (card riga con errore/non definita)

### area-lavoro-scuro-760

17. `A-17` | ALTA | Layout responsivo compromesso con pannello laterale aperto a copertura dell'area grafica: nel mockup a 760px il pannello Algebra è chiuso per default per lasciare il 100% dello spazio al grafico ed è sostituito da un badge galleggiante compatto `[ | ] Algebra 8` in alto a sinistra; nell'app il pannello `Oggetti` è aperto come cassetto fisso largo ~340px (`panel_open: true` di default in `mod.rs:120`), soffocando l'area grafica a una striscia di appena 400px e tagliando le curve del grafico | Intera schermata (lato sinistro e centro)
18. `A-18` | ALTA | Sovraffollamento critico e assenza del menu overflow `···` nella barra superiore: nel mockup a 760px la riga superiore conserva solo `Area grafica`, `● Non salvate`, `Salva` e `✕`, mentre la toolbar comprime le icone ed espone il pulsante overflow `···` all'estrema destra; nell'app la riga superiore forza 12 icon-button in linea (`mod.rs:158-180`) che collidono con il titolo comprimendosi in uno spazio di pochissimi pixel per pulsante | Barra superiore (header, da centro a destra)
19. `A-19` | MEDIA | Mancata compattazione a icone con chevron degli strumenti nella toolbar a 760px: nel mockup a larghezza ridotta i pulsanti strumento passano da label testuali estese a compatte icone verticali con freccia (`[anelli] ˅`, `[tangente] ˅`, `[righello] ˅`), mentre nell'app la `ToolBar` mantiene le etichette per esteso (`[Sposta] [Punto ˅] [Analisi ˅] [Misura]`), sprecando spazio orizzontale prezioso | Barra degli strumenti (seconda riga)
20. `A-20` | MEDIA | Sovrapposizione simultanea del cassetto laterale e del pannello «Parametri»: nell'app a 760px, oltre al cassetto sinistro aperto per il 45% della larghezza, rimane attivo il box galleggiante `Parametri` sul lato destro del canvas, riducendo la porzione visibile del grafico a meno del 20% della finestra | Area centrale (tra cassetto oggetti e box parametri)
21. `A-21` | BASSA | Icona e affordance di chiusura del cassetto non coerenti: nell'app il cassetto laterale mostra una freccia `← Oggetti 9` stile navigazione a pagine anziché il pulsante toggle a pannello `[ | ]` mostrato nel mockup per ripiegare il cassetto | Pannello laterale (angolo superiore sinistro del cassetto aperto)

## Area di lavoro con tastiera a schermo (T-09)


### area-lavoro-tastiera-chiaro-1280

1. `T-1` | ALTA | Mancano il pulsante primario "Salva" (blu, h: 32px), il pulsante "Esporta ˅" e l'indicatore di stato "● Non salvate" nell'header dell'area di lavoro; nell'app sono sostituiti da un raggruppamento disordinato di 13 micro-icone grigie non raggruppate (zoom, copia, undo/redo, ecc.) che eliminano le affordance primarie di salvataggio del documento (vale anche per area-lavoro-tastiera-scuro-1280 e area-lavoro-tastiera-scuro-760) | Barra superiore / header in alto a destra
2. `T-2` | MEDIA | Manca lo strumento rapido "Tangente ˅" tra i pulsanti geometrici; inoltre i comandi Undo ↶ e Redo ↷ e il pulsante di reset scala "1:1" sono stati rimossi dalla toolbar grafica e spostati disordinatamente nell'header superiore (vale anche per area-lavoro-tastiera-scuro-1280) | Barra strumenti orizzontale sotto l'header
3. `T-3` | MEDIA | Presenza non prevista di un riquadro fluttuante "Parametri" con slider orizzontale e pulsanti "Anima" / "Riadatta vista" che copre il quadrante superiore destro del grafico cartesiano, duplicando ridondantemente lo slider già presente nella lista oggetti (vale anche per area-lavoro-tastiera-scuro-1280) | Area del grafico cartesiano, in alto a destra
4. `T-4` | MEDIA | Le etichette dei punti sul grafico sono ridotte a singole lettere minuscole/maiuscole isolate (M, P, Z) senza pill di sfondo né coordinate numeriche (nel mockup sono badge leggibili come "Max (-1, 2)" o "Zero (-√3, 0)"), e mancano le etichette con le formule lungo le rette (vale anche per area-lavoro-tastiera-scuro-1280) | Area centrale del grafico cartesiano
5. `T-5` | MEDIA | Il pannello sinistro (denominato "Oggetti" anziché "Algebra") manca del pulsante "+" e del toggle tastiera nel suo header, non ha la sezione collapsible "PUNTI NOTEVOLI", è privo delle icone pin e menu opzioni sulle card, e la card con errore mostra solo "non definito" senza messaggio diagnostico né pulsante "Correggi" (vale anche per area-lavoro-tastiera-scuro-1280) | Pannello laterale sinistro
6. `T-6` | MEDIA | La barra di stato inferiore è completamente vuota salvo per il testo "Esc per tornare": mancano l'indicazione dello strumento attivo (Sposta), le coordinate in tempo reale del cursore (x, y), l'indicatore di aggancio/snap e il passo scala (vale anche per area-lavoro-tastiera-scuro-1280 e area-lavoro-tastiera-scuro-760) | Barra di stato inferiore
7. `T-7` | BASSA | Nell'header della tastiera virtuale manca l'indicazione del campo di testo attivo ("campo: h(x)"), il pulsante "Chiudi ✕" appare come testo semplice privo di pill/sfondo e allineato in alto, e i simboli secondari sui tasti (esponenti, radici, |x|) hanno corpo tipografico ridotto e scarso risalto visivo | Tastiera virtuale a schermo, in basso al centro

### area-lavoro-tastiera-scuro-1280

8. `T-8` | MEDIA | Contrasto cromatico insufficiente nel tema scuro per i sub-script e i caratteri secondari della tastiera a schermo (esponenti 2, 3, simboli |, √, ∞, virgola) che appaiono in grigio scuro su tasto antracite, e griglia del canvas cartesiano con linee eccessivamente smorzate rispetto alla luminosità del mockup | Tastiera virtuale a schermo e sfondo del grafico cartesiano

### area-lavoro-tastiera-scuro-760

9. `T-9` | ALTA | La tastiera a schermo è posizionata a larghezza fissa disallineata a destra, provocando il troncamento completo delle prime tre colonne (tutti i numeri 7, 8, 9, 4, 5, 6, 1, 2, 3, 0) e della maggior parte dei tab superiori sotto il pannello sinistro, rendendo impossibile la digitazione | Tastiera virtuale a schermo, metà inferiore
10. `T-10` | ALTA | Il pannello laterale Oggetti/Algebra rimane aperto a larghezza fissa (~300px, oltre il 40% dello schermo) anziché collassare automaticamente in un pulsante compatto a pill floating ("[▦ Algebra  8]") come previsto dal mockup responsive | Pannello laterale sinistro
11. `T-11` | ALTA | L'area visibile del grafico cartesiano è compressa in una fessura di appena 120-150px tra il pannello laterale fisso e il blocco fluttuante "Parametri", rendendo il piano cartesiano inservibile e bloccando l'interazione touch/mouse | Area centrale del grafico cartesiano
12. `T-12` | MEDIA | La barra comandi a 760px non implementa il menu compatto di overflow con icona a tre puntini "..." per raggruppare gli strumenti in eccesso, provocando sovrapposizioni e taglio delle icone di controllo superiori | Barra strumenti superiore

## Area 3D


### spazio-chiaro-1280

1. `S-1` | ALTA | Widget telecamera 3D (Gizmo di orientamento): nel mockup in alto a destra nel canvas compare il box flottante con terna orientata x,y,z, angoli «θ 28° · φ 20°» e pulsanti vista «Alto / Fronte / Lato / Reimposta»; nell'app è assente e sostituito da un generico controllo zoom flottante «[ ] - +» privo di controlli angolari e viste ortogonali | in alto a destra nel canvas (vale anche per spazio-scuro-1280 e spazio-scuro-760)
2. `S-2` | ALTA | Scheda flottante anteprima sezione 2D: nel mockup in basso a destra sul canvas è presente la card «sec2d» (curva z = x² − 1, assi, tacche graduate e pulsante di chiusura «×»); nell'app è completamente assente | in basso a destra nel canvas (vale anche per spazio-scuro-1280 e spazio-scuro-760)
3. `S-3` | ALTA | Raggruppamento strumenti 3D nella toolbar: nel mockup la barra espone 5 gruppi distinti («Orbita», «Punto ▾», «Piano tangente ▾» attivo in pill azzurra, «Sezioni ▾», «Analisi ▾»); nell'app mostra solo «Sposta» e un unico menu a tendina «Analisi ▾» in cui sono confinati tutti gli altri 7 strumenti, mancando i gruppi di primo livello «Punto», «Piano tangente» e «Sezioni» | barra degli strumenti in alto (vale anche per spazio-scuro-1280 e spazio-scuro-760)
4. `S-4` | ALTA | Controlli viewport e salvataggio a destra nella toolbar: nel mockup sono presenti i pulsanti toggle «Griglia» (icona grid-3x3), «Riquadro 3D» (icona box), «Adatta alla vista» (maximize-2), il menu «Esporta ▾», l'indicatore «● Non salvate» e il pulsante primario «Salva»; nell'app mancano tutti ed è presente solo il pulsante «X» di chiusura finestra | estremità destra della toolbar in alto (vale anche per spazio-scuro-1280 e spazio-scuro-760)
5. `S-5` | ALTA | Telemetria coordinate, aggancio e dominio nella barra di stato: nel mockup a destra nella barra inferiore compaiono il badge dorato «Aggancio: sella O (0 ; 0 ; 0)», le coordinate cursore «x = 1,000  y = 0,500  z = 0,750» e il dominio «dominio [−1,5 ; 1,5]²»; nell'app compare unicamente la scritta statica «Esc per tornare» | barra di stato in basso a destra (vale anche per spazio-scuro-1280 e spazio-scuro-760)
6. `S-6` | ALTA | Indicatore strumento attivo e guida contestuale: nel mockup a sinistra nella barra inferiore compare il badge con icona in tile quadrata e nome («Piano tangente») affiancato dalla guida («Clicca un punto sulla superficie · Esc per tornare a Orbita»); nell'app c'è solo il testo generico «Trascina per ruotare, rotella per lo zoom» privo di indicatore strumento e guida d'azione | barra di stato in basso a sinistra (vale anche per spazio-scuro-1280 e spazio-scuro-760)
7. `S-7` | ALTA | Struttura card e controlli nel pannello Algebra: nel mockup le card mostrano notazione matematica formattata, etichetta semantica («sella iperbolica»), riga di stile con slider di quota/opacità («78%»), toggle reticolo e pulsante menu «...»; nell'app sono semplici rettangoli con punto colorato e testo grezzo monospazio su due righe («z=x^2-y^2 x=-1.5..1.5 y=-1.5..1.5»), prive di slider di quota e menu «...» visibile | pannello sinistro, corpo della lista (vale anche per spazio-scuro-1280 e spazio-scuro-760)
8. `S-8` | MEDIA | Struttura della barra superiore su due righe anziché riga singola: nel mockup la testata è un'unica barra orizzontale compatta (h: 48px) con strumenti e azioni allineati; nell'app è sdoppiata su due righe (riga 1 con titolo «Area grafica» e bottoni finestra; riga 2 con barra strumenti), consumando circa 80px di altezza e riducendo l'area del canvas 3D | testata / barra strumenti superiore (vale anche per spazio-scuro-1280 e spazio-scuro-760)
9. `S-9` | MEDIA | Titolo e azioni nell'header del pannello sinistro: nel mockup l'header recita «Algebra 3D», badge numerico «9» e pulsanti rapidi a destra per tastiera matematica («keyboard») e aggiungi riga («plus»); nell'app l'header recita «Oggetti», badge «2» e non ha alcun pulsante d'azione rapida | testata del pannello sinistro (vale anche per spazio-scuro-1280 e spazio-scuro-760)
10. `S-10` | MEDIA | Icona ed etichetta dello strumento di navigazione: nel mockup è presente l'icona rotate-3d con etichetta «Orbita»; nell'app compare l'icona puntatore mouse (mouse-pointer-2) con etichetta «Sposta» (in 3D la navigazione primaria è l'orbita, non lo spostamento piano) | primo pulsante a sinistra nella barra strumenti (vale anche per spazio-scuro-1280 e spazio-scuro-760)
11. `S-11` | MEDIA | Riquadro 3D (Bounding Box) e griglie di riferimento: nel mockup il volume 3D è inscritto in una gabbia reticolare prospettica con griglie di base/parete e numeri graduati sugli assi (-2, -1, 1, 2); nell'app ci sono solo 3 segmenti per gli assi senza frecce direzionali, senza numeri sulle tacche e senza gabbia reticolare di contenimento | centro del canvas 3D (vale anche per spazio-scuro-1280 e spazio-scuro-760)
12. `S-12` | MEDIA | Resa cromatica e contrasto della superficie nel tema chiaro: nel mockup la superficie 3D ha un gradiente azzurro/blu chiaro luminoso e semitrasparente con alto contrasto sullo sfondo chiaro; nell'app la superficie è blu scuro/nerastro con ombreggiature pesanti che la rendono visivamente opaca e cupa, con puntini bianchi di aliasing sulle faccette | superficie 3D al centro del canvas
13. `S-13` | BASSA | Suggerimento per traslazione telecamera (Pan): nel mockup è presente l'indicazione completa «Trascina per ruotare · Maiusc+trascina per spostare · rotella per lo zoom» con icona rotate-3d; nell'app è omessa la combinazione con Maiusc per lo spostamento | barra di stato in basso a sinistra (vale anche per spazio-scuro-1280 e spazio-scuro-760)
14. `S-14` | BASSA | Pulsante di aggiunta riga: nel mockup c'è un pulsante a tutta larghezza «+ Aggiungi…» fisso a fondo lista (sticky bottom); nell'app c'è un riquadro a bordo tratteggiato «+ Aggiungi un oggetto» inserito inline come ultima card scorrevole | fondo del pannello sinistro (vale anche per spazio-scuro-1280 e spazio-scuro-760)

### spazio-scuro-1280

15. `S-15` | MEDIA | Contrasto e visibilità degli assi cartesiani in tema scuro: nel mockup gli assi hanno frecce direzionali evidenti, tacche graduate marcate con etichette numeriche e box wireframe ben visibile su fondo #0f141c; nell'app i tre segmenti degli assi sono linee grigio scuro molto sottili senza freccia né numeri, con contrasto insufficiente rispetto al fondo nero #0a0e14 | centro del canvas 3D
16. `S-16` | MEDIA | Contrasto delle card nel pannello sinistro in tema scuro: nel mockup le card staccano con chiarezza dallo sfondo del pannello grazie a bordi sottili e gerarchia tipografica nitida; nell'app i rettangoli scuri (#161c26) e il testo monospazio grigio secondario presentano scarso contrasto e gerarchia piatta | pannello sinistro Algebra/Oggetti

### spazio-scuro-760

17. `S-17` | ALTA | Stato iniziale del pannello laterale a 760 px: nel mockup a larghezza 760 px il pannello Algebra 3D è chiuso di default per dedicare l'intero schermo alla vista 3D; nell'app il cassetto «Oggetti» si apre di default occupando ~320 px (oltre il 40% della larghezza), schiacciando la scena 3D nei restanti ~440 px dove il grafico risulta troncato e compresso | intera area di lavoro / layout a due colonne
18. `S-18` | ALTA | Pulsante Salva e menu strumenti a 760 px: nel mockup la barra compatta a 760 px preserva a destra il pulsante primario «Salva» e il menu overflow «...»; nell'app non compare alcun pulsante di salvataggio né menu overflow nella barra superiore | estremità destra della barra strumenti
19. `S-19` | MEDIA | Toolbar a doppia riga non ottimizzata per viewport compatto: nel mockup a 760 px la barra orizzontale compatta riduce gli strumenti a sole icone senza testo («Orbita», «Punto», «Piano tg», «Sezioni», «Analisi») in una sola riga; nell'app mantiene la doppia riga con etichette testuali complete («Sposta», «Analisi ▾»), sprecando altezza preziosa su uno schermo già ristretto | barra degli strumenti in alto
20. `S-20` | MEDIA | Sovrapposizione del widget zoom sulla scena compressa a 760 px: nel mockup il gizmo compatto è ben posizionato sopra il vuoto; nell'app il widget zoom flottante «[ ] - +» collide visivamente con la superficie 3D stipata nella metà destra dello schermo | quadrante superiore destro del canvas

## Area con simulazione di Fisica 1


### simulazione-chiaro-1280

1. `M-1` | ALTA | Manca l'intero pannello laterale sinistro "Parametri fisici": nel mockup c'è una sidebar fissa strutturata in 3 sezioni ("CONDIZIONI INIZIALI E COSTANTI" con slider $v_0, \theta, m$ e selettore gravitazionale segmentato Terra/Luna/Marte; "VETTORI E TRACCE" con checkbox colorate per $\vec{v}, \vec{a}, \vec{F}$, scia e attrito; "RISULTATI DEL MOTORE" con badge "✓ Verificati" e 3 tessere per gittata, quota max e durata). Nell'app è invece presente la barra generica "Oggetti" con un pulsante "+ Aggiungi un oggetto", mentre i controlli fisici sono assenti dalla sidebar (vale anche per simulazione-scuro-1280). Correzione: sostituire il cassetto "Oggetti" con il pannello `Parametri fisici` (larghezza 280px, padding 16px) articolato nelle 3 sezioni citate. | Pannello laterale sinistro
2. `M-2` | ALTA | Mancano completamente i due grafici temporali inferiori affiancati: nel mockup la metà inferiore dell'area di lavoro ospita due riquadri ("POSIZIONE" per $x(t), y(t)$ e "VELOCITÀ" per $|v|(t), v_y(t)$) con assi cartesiani, curve a contrasto, legende colorate e linea cursore verticale temporale sincronizzata con la simulazione. Nell'app l'intera metà inferiore non esiste ed è sostituita da un micro-grafico flottante a gradino di $E(J)$ posizionato disordinatamente sul canvas (vale anche per simulazione-scuro-1280). Correzione: implementare il contenitore inferiore a 2 colonne (altezza 190px, gap 12px) con i due grafici cartesiani sincronizzati. | Metà inferiore dello schermo
3. `M-3` | ALTA | Grave clutter e controlli flottanti sul canvas: nel mockup il canvas è un'area di disegno tecnica completamente sgombra. Nell'app sul canvas sono riversati disordinatamente 11 pulsanti a pillola ("Vettori", "F", "v", "a", "P", "Traccia", "Tabella", "Ideale", "Cursori", "Y(X)", "Corpo libero"), 7 slider numerici orizzontali ($v_0, \theta, g, h_0, m, b, c$), una stringa testuale con le scale delle frecce e il grafico dell'energia, che occludono la traiettoria (vale anche per simulazione-scuro-1280). Correzione: rimuovere tutti i controlli flottanti dall'area grafica e riallocarli ordinatamente nella sidebar sinistra e nella toolbar. | Area centrale e inferiore del canvas
4. `M-4` | ALTA | Mancano il sistema di riferimento cartesiano, le quote analitiche e l'angolo di lancio: nel mockup il moto si sviluppa su assi $x$ e $y$ con frecce, tacche numerate progressive (0, 2, 4, 6...), linea del terreno tratteggiata a quota $y=0$, quota massima $h_{max}$ con tratteggio verso l'asse $y$, gittata con quota verticale all'impatto e arco di lancio $\theta=50^\circ$. Nell'app non ci sono assi cartesiani, né numerazioni, né linea del terreno, né quote di picco/gittata, ma solo una debole curva parabolica continua (vale anche per simulazione-scuro-1280). Correzione: disegnare assi cartesiani con tacche metriche ogni 2 unità, suolo a tratteggio a 45° a $y=0$ e quote dinamiche di $h_{max}$ e gittata con linee guida tratteggiate (`stroke-dasharray: 4,4`). | Canvas grafico principale
5. `M-5` | ALTA | Barra degli strumenti errata: nel mockup la barra orizzontale superiore presenta gli strumenti specifici della simulazione ("Seleziona", "Vettori" con menu a tendina, "Righello", "Cronometro", toggle griglia, zoom "1:1", toggle schermo intero, "Esporta", stato "✓ Salvato"). Nell'app è presente la barra generica dell'editor geometrico intitolata "Area grafica" con i comandi "Sposta", "Punto", "Analisi", "Misura" e icone geometriche non pertinenti (vale anche per simulazione-scuro-1280). Correzione: implementare la toolbar dedicata alla simulazione con altezza 44px, raggruppamento pillola per gli strumenti e icone standardizzate a 16px. | Barra superiore (sotto la testata)
6. `M-6` | MEDIA | Barra di controllo temporale (Player) assente come modulo dedicato: nel mockup il player è una barra orizzontale a piena larghezza tra canvas e grafici con pulsante play primario ben visibile ("▶ Avvia", pillola blu pieno), pulsanti passo avanti/indietro, scrubber temporale a barra continua, timecode `t = 1,20 / 1,87 s` e selettore di velocità a pillole fisse (`0,25×`, `0,5×`, `1×`, `2×`). Nell'app i comandi player sono icone grezze sovrapposte in cima al canvas, prive di pulsante "Avvia" evidenziato, prive di durata totale e con la velocità gestita tramite uno slider continuo scomodo anziché le 4 pillole preset (vale anche per simulazione-scuro-1280). Correzione: inserire la barra player orizzontale (altezza 44px, padding orizzontale 16px) tra canvas e grafici con bottone primario `Avvia` (sfondo `#2563eb`, testo `#ffffff`) e gruppo pillole velocità discrete. | Tra canvas e grafici inferiori
7. `M-7` | MEDIA | Manca il badge di telemetria istantanea centrato sul canvas: nel mockup in alto al centro dell'area grafica fluttua un badge a pillola traslucido con le grandezze fisiche istantanee (`t = 1,20 s  x = 9,26 m  y = 3,97 m  |v| = 8,13 m/s  E = 36,0 J`). Nell'app non c'è alcun badge centrato, ma solo una stringa minuscola a sinistra (`t = 0,000 s · E = 72,000 J`) (vale anche per simulazione-scuro-1280). Correzione: creare il badge pillola flottante (`border-radius: 9999px`, sfondo `rgba(255,255,255,0.88)`, padding 6px 16px, font monospace tabular per i numeri). | Parte superiore centrale del canvas
8. `M-8` | MEDIA | Rappresentazione del corpo e scomposizione vettoriale imprecisa: nel mockup il corpo è una sfera blu con contorno scuro, da cui partono il vettore velocità $\vec{v}$ (scomposto con triangolo rettangolo tratteggiato nelle componenti $v_x$ e $v_y$) e il vettore accelerazione arancione $\vec{a}=\vec{g}$ con etichette nitide. Nell'app il corpo è un quadrato azzurro piatto e le frecce sono prive di scomposizione cartesiana e di label descrittive formattate (vale anche per simulazione-scuro-1280). Correzione: renderizzare il corpo come cerchio (raggio 7px) con proiezione tratteggiata delle componenti ortogonali e frecce proporzionali con etichette vettoriali conformi. | Canvas grafico, sul corpo in movimento
9. `M-9` | BASSA | Barra di stato inferiore incompleta: nel mockup la status bar presenta a sinistra lo strumento attivo con guida e shortcut ("Seleziona · Trascina il corpo o un vettore... Spazio avvia/pausa · ← → passo") e a destra i parametri operativi (`t = 1,20 s · Δt = 0,05 s · 1 m = 50 px`). Nell'app mostra solo l'avviso "Esc per tornare" allineato a destra (vale anche per simulazione-scuro-1280). Correzione: ripristinare la status bar completa (altezza 28px, font-size 12px, colore secondario `#64748b`) con hint contestuali e fattore di scala metrica. | Barra inferiore di stato

### simulazione-scuro-1280

10. `M-10` | ALTA | Contrasto critico e quasi invisibilità della traiettoria su sfondo scuro: nel mockup la curva della traiettoria è disegnata in azzurro vivido (`#3b82f6`) con scia stroboscopica bianca tratteggiata ad alto contrasto (> 7:1) su sfondo scuro (`#131722`). Nell'app la traiettoria è tracciata con una linea grigio scurissimo a contrasto insufficiente (< 1.4:1 rispetto a `#0d1117`), risultando pressoché impercettibile e inutilizzabile. Correzione: impostare per la traiettoria il colore blu brillante `#60a5fa` (spessore 2px) e per la scia tratteggiata bianco opaco `#f8fafc` al 65%. | Canvas grafico principale
11. `M-11` | ALTA | Contrasto insufficiente dei testi tecnici e delle legende sciolte: nell'app i testi sovrapposti al fondo scuro (la riga "Frecce, scala..." e le etichette degli slider $b, c, h_0$) usano un grigio fumo su fondo nero che viola le linee guida WCAG AA (contrasto misurato < 2.8:1). Nel mockup i testi secondari mantengono un valore di contrasto elevato (`#94a3b8` su `#131722`). Correzione: utilizzare `#94a3b8` per i testi secondari e `#f1f5f9` per i valori primari, rimuovendo comunque tali scritte dal canvas per portarle nei pannelli. | Centro e fondo del canvas
12. `M-12` | MEDIA | Scarsa visibilità e differenziazione dei vettori sul tema dark: nel mockup le frecce vettoriali staccano nettamente (verde brillante `#10b981` per la velocità, arancione brillante `#f97316` per l'accelerazione). Nell'app le frecce sono viola e azzurro cupo, prive di contrasto e difficili da distinguere dalla scia e dal fondo nero. Correzione: adottare per i vettori i token cromatici ad alta luminanza per dark mode (verde neon `#34d399` e ambra `#fb923c`) con tratto da 2px e punte piene. | Canvas grafico, attorno al punto mobile
13. `M-13` | BASSA | Mancanza di profondità visiva ed elevazione delle superfici: nel mockup le card dei parametri, il pannello player e i box dei risultati motore hanno una gerarchia di elevazione ben definita tramite sfondi differenziati (`#1e2533` su canvas `#131722`) e bordi sottili semi-trasparenti (`rgba(255,255,255,0.08)`). Nell'app le superfici scure sono piatte e prive di contrasto di superficie. Correzione: applicare il gradino di background surface dark (`#1a1f2c`) con bordo `1px solid rgba(255,255,255,0.08)` e raggio di curvatura 8px su tutti i pannelli. | Superfici della toolbar, sidebar e card

### simulazione-scuro-760

14. `M-14` | ALTA | Occlusione grave del canvas da cassetto laterale fisso: nel mockup a larghezza 760px la barra laterale dei parametri è collassata di default per garantire piena visibilità all'area di simulazione e ai grafici. Nell'app è invece aperto in modo permanente un cassetto scuro "Oggetti" che occupa circa il 45% della larghezza dello schermo (320px su 760px), coprendo brutalmente l'origine del moto, il corpo e gran parte della scena. Correzione: a breakpoint < 900px il pannello laterale deve essere nascosto per default e apribile esclusivamente a comparsa overlay tramite il pulsante sidebar della toolbar. | Parte sinistra dello schermo (da x: 0 a x: 320px)
15. `M-15` | ALTA | Mancanza del selettore a schede e del grafico responsivo unico: nel mockup a 760px l'area grafici inferiore si adatta allo spazio ristretto introducendo un selettore a pillola con 3 stati (`[Posizione x(t)]` attivo, `[Velocità v(t)]`, `[Affiancati]`) che permette di visualizzare un singolo grafico ad alta leggibilità a piena larghezza. Nell'app mancano sia i tab a schede sia l'intera area grafici inferiore. Correzione: implementare a fondo schermo il controllo a schede segmentate (altezza 32px) e renderizzare un singolo grafico cartesiano responsivo (altezza 220px, larghezza 100%). | Metà inferiore dello schermo
16. `M-16` | ALTA | Mancanza del badge compatto di telemetria nel canvas: nel mockup a 760px l'overlay superiore sul canvas si adatta alla larghezza ridotta mostrando la versione compatta a 3 grandezze (`t = 1,20 s  y = 3,97 m  |v| = 8,13 m/s`). Nell'app non è presente alcun badge di telemetria né completo né compatto. Correzione: implementare la versione reattiva del badge pillola centrato con soli 3 parametri chiave per viewport stretti. | Parte superiore centrale del canvas
17. `M-17` | MEDIA | Mancanza del menu overflow `...` nella barra strumenti: nel mockup a 760px le azioni secondarie della toolbar vengono raccolte in un menu compatto con icona `...` (overflow), preservando l'allineamento pulito di Seleziona, tool vettori, righello, cronometro e indicatore salvato. Nell'app la barra comprime disordinatamente le icone generiche di disegno fino al margine destro. Correzione: nascondere le icone secondarie dietro il pulsante `...` con menu a discesa per larghezze inferiori a 800px. | Barra superiore, lato destro
18. `M-18` | MEDIA | Barra player non adagiata su singola riga compatta: nel mockup a 760px i controlli player (Avvia, scrubber, tempo e pillole di velocità) si compattano armoniosamente su una sola riga a piena larghezza. Nell'app i controlli rimangono frammentati e parzialmente tagliati dal cassetto sinistro. Correzione: compattare la timeline su una riga singola (altezza 40px) riducendo il padding e garantendo uno scrubber con larghezza flessibile minima di 120px. | Centro-inferiore dello schermo
19. `M-19` | BASSA | Barra di stato compressa senza indicatori di scala: nel mockup a 760px la status bar mostra la versione condensata con strumento attivo e `t = 1,20 s · Δt = 0,05 s`. Nell'app è presente solo "Esc per tornare". Correzione: inserire lo stato attivo e il valore $\Delta t$ anche nella modalità compatta a 760px. | Barra inferiore di stato


## Giro 2 (2026-11-21)

Revisore: Antigravity (gemini-3.8-flash-high), 5 chiamate, una per famiglia, su 16 tavole (scuro 1280 e 760, chiaro 1280;
`spazio` anche chiaro 760), ritagliate a mockup + cattura. Le decisioni già prese (Salva/Non salvate senza sorgente, I-1/I-5
colonna parametri e Passaggi del banco, I-13/I-17 `bar_plan`, interruttori griglia/riquadro 3D, differenze di dati) sono
segnate «N». Vaglio (Claude): letta a campione `simulazione-scuro-1280` (conferma M-5 aperto, N-1 reale, grafici temporali
in 4 riquadri invece di 2) e `spazio-chiaro-760`.

| ID | esito | nota |
|---|---|---|
| I-1 | N | colonna parametri: banco comune approvato |
| I-2 | aperto | tabella «Punti notevoli» assente sotto il grafico (a 760 non c'è nemmeno il pannello Passaggi) |
| I-3 | aperto | marker ora cerchi pieni, ma all'origine «flesso», «zero», «int. asse y» ancora sovrapposte, senza alone e senza coordinate |
| I-4 | chiuso | chip «✓ Verificato dal motore» presente; tolti «Riadatta vista» e hint |
| I-12 | chiuso | a 760 colonna singola a piena larghezza |
| I-13 | N | `bar_plan` comune |
| I-14 | chiuso | nessuna collisione a 760 con la colonna singola |
| A-1 | N | Salva/Non salvate senza sorgente; Esporta presente |
| A-2 | chiuso | canvas sgombro, niente box «Parametri» né «Anima» |
| A-3 | chiuso | Tangente e Misura al primo livello (senza chevron: un solo strumento) |
| A-4 | chiuso | guida a sinistra e «Esc per tornare»; mancano badge aggancio, scala e passo (dati del motore) |
| A-17 | chiuso | a 760 cassetto chiuso, pillola «Oggetti 9» |
| A-18 | chiuso | riga superiore pulita, azioni nel menu «···» |
| T-1 | N | Salva/Non salvate; Esporta e header puliti (chiuso per il resto) |
| T-9 | chiuso | tastiera centrata, colonne e tab tutti visibili |
| T-10 | chiuso | a 760 pillola «Oggetti 9» |
| T-11 | chiuso | grafico a tutta larghezza, «Parametri» rimosso |
| S-1 | chiuso | gizmo con terna, angoli, Alto/Fronte/Lato/Reimposta (resa grezza a 760, vedi sotto) |
| S-2 | aperto | scheda flottante «sec2d» assente (1280) |
| S-3 | chiuso | cinque gruppi al primo livello |
| S-4 | chiuso | Adatta alla vista, Esporta, «···»; Salva N; griglia/riquadro 3D N |
| S-5 | aperto | aggiunto «dominio [−1,5 ; 1,5]²»; mancano coordinate cursore e badge aggancio |
| S-6 | chiuso | strumento attivo con icona e guida |
| S-7 | aperto | card con formule formattate, ma senza slider quota/opacità, toggle reticolo e menu «···» |
| S-17 | chiuso | a 760 cassetto chiuso, pillola «Algebra 3D 2» |
| S-18 | chiuso | menu «···» presente; Salva N |
| M-1 | aperto | pannello «Parametri fisici» presente; sezione «RISULTATI DEL MOTORE» (Verificati, gittata/quota/durata) assente o fuori vista, mancano checkbox scia e attrito |
| M-2 | chiuso | grafici temporali in basso con assi; sono 4 riquadri (x, y, \|v\|, E) invece dei 2 del mockup (MEDIA) |
| M-3 | chiuso | canvas sgombro |
| M-4 | aperto | assi, suolo, h max e gittata presenti; manca l'arco dell'angolo di lancio θ e l'etichetta asse y |
| M-5 | aperto | barra superiore con solo «Area grafica» e ✕: nessuno strumento di simulazione (Seleziona, Vettori, Righello, Cronometro, 1:1, Esporta) |
| M-10 | chiuso | traiettoria azzurra ad alto contrasto |
| M-11 | chiuso | testi sciolti rimossi dal canvas |
| M-14 | chiuso | a 760 pannello chiuso |
| M-15 | chiuso | a 760 selettore x / y / \|v\| / Affiancati con grafico unico |
| M-16 | chiuso | badge telemetria compatto a 760 |

### ALTA nuove

- `N-1` | ALTA | simulazione (scuro 1280/760, chiaro 1280): l'etichetta di gittata «14,456 m» è disegnata sopra il numero «14» dell'asse x e le due scritte si fondono; nel mockup «gittata 14,46 m» sta sopra la linea di terra. Canvas, punto di impatto.

Non ALTA ma da guardare: `spazio-chiaro-760` (scarto 21%) senza ALTA nuove; il gizmo 3D è visibilmente più grande del mockup, con Alto/Fronte/Lato/Reimposta come testo semplice in riga senza le pillole e il pannello copre parte della superficie (MEDIA).

### Riepilogo

36 ALTA del primo giro: 24 chiuse, 4 N (I-1, I-13, A-1, T-1), 8 ancora aperte (I-2, I-3, S-2, S-5, S-7, M-1, M-4, M-5).
Più 1 ALTA nuova (N-1): **9 ALTA aperte**.

## Giro 3 (2026-11-22)

Revisore: Antigravity (gemini-3.8-flash-high), 3 chiamate (banco, spazio, simulazione) sulle 9 ALTA del giro 2, tavole
scuro/chiaro 1280 e scuro 760. Cattura più alta dove il contenuto stava sotto la piega (`tavole.sh`: banco 1400 px,
simulazione 1250 px) e riga `sezione(f,y=1)` nella DSL dello spazio. Vaglio (Claude) sulle catture.

| ID | esito | nota |
|---|---|---|
| I-2 | chiuso | tabella «Punti notevoli» a 4 colonne sotto il grafico; a 760 il revisore ha trovato una tabella derivata doppia che scavalcava Passaggi: tolta (16ab7797), ordine in colonna singola grafico → Passaggi → tabella |
| I-3 | chiuso | punti coincidenti in un'etichetta sola «zero · int. asse y · flesso (0, 0)» con coordinate e alone (7d593693) |
| S-2 | chiuso | card «Sezione y = 1» presente (era la DSL della tavola senza `sezione`) |
| S-5 | N | dominio presente; coordinate del cursore e aggancio compaiono solo col puntatore (cattura statica): collaudo a schermo |
| S-7 | chiuso | menu «···» sempre visibile sulle card 3D (Kosmos v1.9.3 `actions_always`); slider quota/opacità e reticolo N: la DSL 3D non li ha |
| M-1 | chiuso | «Risultati del motore» con gittata, quota max, durata; «Verificati» e «attrito» N (il motore non li espone), scia = chip «Traccia» |
| M-4 | chiuso | etichette x (m) / y (m), arco θ = 50° dalla traccia del motore |
| M-5 | chiuso | barra della simulazione: Seleziona, Vettori, Esporta; Righello, Cronometro, 1:1 N (strumenti inesistenti, palco a scala fissa) |
| N-1 | chiuso | «gittata 14,46 m» 50 px sopra il suolo, dentro il palco |

### ALTA nuove

Nessuna (spazio e simulazione); nel banco la sola ALTA nuova (tabella doppia a 760) è corretta e ricatturata.

MEDIA rimaste: gizmo 3D grande a 760, frecce e tacche sugli assi 3D, titolo della card sezione senza la formula, «y (m)»
vicino a «h = …», la curva che sfiora «m» della gittata, colonna «Perché» troncata a 1280.

### Riepilogo

**0 ALTA aperte** (S-5 passa a N con collaudo a schermo).

## Giro 4 (2026-11-22, G-25)

Rifiniture MEDIA del giro 3 decise dal proprietario. Revisore: Antigravity (gemini-3.8-flash-high), una chiamata su spazio
scuro 760, spazio chiaro 1280, banco chiaro 1280 (catture prima: `.claude/.cache/collaudo/g25-prima/` di Athena, dopo: `g23/`).

| Punto | esito | nota |
|---|---|---|
| gizmo 3D a 760 | chiuso | sotto 900 px terna 64 px, angoli e Reimposta come icona; Alto/Fronte/Lato solo da 900 px (`area3d/gizmo.rs`) |
| frecce e tacche degli assi 3D | chiuso | semiasse positivo con freccia, tacche 0,035·half, numeri sulle tacche positive se ≤ 6 e non sotto la lettera (`athena-geo` `scene3.rs`) |
| formula nel titolo della card sezione | chiuso | «Sezione y = 1 · z = f(x, 1)»: sostituzione, non forma semplificata (servirebbe il CAS via servizio) |
| colonna «Perché» troncata a 1280 | chiuso | larghezze fisse 130/170/160/440 (`bench/mod.rs` `notable_table`) |

### ALTA nuove

Nessuna. Residui facoltativi: MEDIA numeri «1» di z e y vicini all'origine nella camera di default (offset in spazio schermo
e alone); BASSA colore degli assi `#444` poco contrastato sul tema scuro, «Perché» a larghezza fissa (~50 px liberi a destra),
angoli del gizmo compatto non centrati sotto la terna.
