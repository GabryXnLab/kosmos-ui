# Revisione di fedeltà: dettaglio della materia (P-03)

2026-11-13, Kosmos v1.1.7, 1 giro di revisione (`gemini-3.8-flash-high`, Argon a quota 0: inventa difetti, ogni punto verificato sulla tavola).
Tavole (% pixel diversi, soglia 0.2): 1440 scuro 8,05 · 1440 chiaro 9,32 · 1024 scuro 5,84 · 1024 chiaro 6,67 · 760 scuro 7,95 · 760 chiaro 8,51.
Corretto in questo giro: layout 8+4 (mappa, fonti) e 7+5 (padronanza, esercizi) come il mockup; testata e KPI a tutta larghezza; titolo `Text::display`; mappa demo a 16 concetti del mockup (tono dalla sola padronanza, già allineato alle soglie del mockup); palette «Materia» e chip dell'esame di Oggi aprono `Route::Subject`.

| # | Punto (gravità del revisore) | Esito |
|---|---|---|
| 1 | Esercizi: barre affiancate invece di impilate (ALTA) | inventato: sono impilate |
| 1b | Esercizi: riga 34 / 6 / 85 % e etichette % sopra le barre | vero, MEDIA, rimasto: le etichette sopra le barre sono di Kosmos (BarChart), la riga di riepilogo non è fatta |
| 2 | Padronanza: previsione, obiettivo 80 %, nota (ALTA) | vero, rimasto: il service non ha previsione né obiettivo (D14) |
| 3 | Testata: secondo anello «obiettivo» (ALTA) | vero, rimasto: dato assente nel service (D14) |
| 4 | Spazio vuoto a fondo pagina (ALTA) | inventato: è l'altezza della finestra di cattura |
| 5 | Mappa: layout disordinato e nodo «DA STUDIARE» (ALTA) | in parte vero, rimasto: layout e stato evidenziato del nodo sono di `GraphMap` (non c'è uno stato «suggerito») |
| 6 | KPI: terza riga di micro-copy (MEDIA) | vero in parte (mancano «prossimo fra 2 h», «dubbi di OCR»: dati assenti) |
| 7 | Fonti: solo 3 righe, tag OCR, barra (MEDIA) | demo con 3 fonti; OCR e pagine per fonte assenti nel service |
| 8 | Barra laterale: voci Cerca/Audio, manca Studio e badge (MEDIA) | fuori ambito (guscio), non toccato |
| 9 | Fonti: contatore «9 · 2 manoscritte» al posto di «Tutte le fonti» | vero, BASSA, rimasto |

## Difetti e proposte per Kosmos
- `crates/kosmos/src/modules/dashboard.rs:206-207`: senza `aside` la regione principale resta a `main_span` colonne su 12 (hero e KPI al 66 % di larghezza). Proposta: con `aside` vuoto usare 12 colonne.
- `GraphMap` (`plot/chart/graph.rs`): niente stato «suggerito» per il nodo (bordo doppio + pill «DA STUDIARE») e altezza data dal livello più popoloso, quindi la mappa resta più bassa di quella del mockup. Proposta: `GraphNode::flag(testo)` e `.min_height(px)`.
- `BarChart`: nessuna etichetta di valore sopra le colonne impilate (nel mockup % di giusti per settimana).

## Sessione 11 (Kosmos v1.1.8, commit 6426bd93 nella worktree p11-materia)

Tavole (% pixel diversi, prima → dopo): 1440 scuro 8,05 → 7,40 · 1440 chiaro 9,32 → 10,12 · 1024 scuro 5,84 → 7,77 · 1024 chiaro 6,67 → 10,42 · 760 scuro 7,95 → 9,71 · 760 chiaro 8,51 → 11,12. Il peggioramento è atteso: la pagina è più alta (mappa a 400 px, riepilogo esercizi, 6 fonti) e il mockup resta più corto della cattura; la percentuale misura il disallineamento verticale oltre che la forma.
Revisione `agy-ui`: non eseguita in questo giro (ondata con build in coda, la tavola 1440 scuro è stata letta a mano).

| Punto | Esito |
|---|---|
| Testata con `Dashboard` senza aside (12 colonne) | corretto (6426bd93) |
| KPI dentro la card della testata | difetto di Kosmos: `Dashboard.kpis` li mette in tile sotto la card, non dentro |
| Mappa: altezza (`min_height(400)`) | corretto |
| Nodo «DA STUDIARE» (`GraphNode::flag`) | corretto, ma il service non ha un «concetto suggerito»: è segnato chi non ha stima di padronanza (nel demo «Eq. differenziali», nel mockup «Studio di funzione»); manca un campo «suggerito» |
| Esercizi: etichette (`value_labels`) | corretto: mostrano il totale della barra, non la % di giusti del mockup |
| Esercizi: riga di riepilogo | corretto con i soli numeri della vista (giusti/sbagliati della settimana corrente, % giusti totale); «contro il 57 % di 8 settimane fa» omesso |
| Demo: 6 fonti | corretto: titoli e tipi (PDF, slide, foto) come nel mockup; stato «Da imparare» invece di «indicizzato» e niente «in lettura 62 %» (il demo non fa girare l'apprendimento) |
| Previsione/obiettivo 80 %, secondo anello, «prossimo fra 2 h», «dubbi di OCR», tag OCR e pagine | omesso per dato (D14) |
| Grafici sotto la piega a 1440×900 | aperto: con KPI separati e mappa a 400 px restano sotto la piega |

## Sessione 12 (Kosmos v1.1.9, worktree rev-materie)

Tavole (% pixel diversi, v1.1.9): 1440 scuro 7,38 · 1440 chiaro 9,89 · 1024 scuro 7,76 · 1024 chiaro 10,42 · 760 scuro 9,58 · 760 chiaro 11,02 (le percentuali misurano anche il disallineamento verticale: la pagina è più alta del mockup). Un giro `agy-ui revisione` (`gemini-3.8-flash-high`, Argon a quota 0: ogni punto verificato sulla tavola 1440 scuro).

| # | Punto (gravità del revisore) | Esito |
|---|---|---|
| 1 | KPI fuori dalla card della testata (ALTA) | difetto di Kosmos: `Dashboard.kpis` li mette in tile sotto la card (`modules/dashboard.rs`); vero, già in sessione 11 |
| 2 | Mappa: `Successioni` sopra `Funzioni`, archi a gomito (ALTA) | vero in parte, aperto: l'ordine dentro il livello lo decide `GraphMap` (riduzione degli incroci), non l'app; gli archi curvi invece ci sono già |
| 3 | «Studia: Studio di funzione» e pill «DA STUDIARE» su quel nodo (ALTA) | omesso per dato (D14): il service non ha un concetto suggerito; il flag va al concetto senza stima |
| 4 | Etichette dei nodi troncate («Serie numeric…») (ALTA) | vero, difetto di Kosmos: larghezza fissa del nodo in `GraphMap` |
| 5 | Chip dell'esame senza data e a sinistra (MEDIA) | aperto, BASSO valore: la data c'è nella testata dell'elenco, qui il chip dice «fra N giorni» |
| 6 | KPI: icone piene, ripassi non in ambra (MEDIA) | difetto di Kosmos (`MetricTile`), micro-copy omessa per dato (D14) |
| 7 | Fonti: estensioni nei titoli, trattini (MEDIA) | inventato: il titolo è il nome del file reale |
| 8 | Fonti: «Da imparare» ovunque, mai «Indicizzato» (MEDIA) | **corretto**: il simulatore demo non emetteva mai `SourceLearn`; ora i PDF e le slide arrivano `learned` (stato «Pronta · 12 concetti», verificato con una cattura 1440 scuro), le foto restano «Da imparare» come farebbe il service (commit di questa sessione). Il testo «Indicizzato» del mockup in Athena è «Pronta» |
| 9 | Fonti: «Tutte le fonti» invece di «9 · 2 manoscritte» (MEDIA) | aperto: «manoscritte» richiede il tipo di scrittura dell'OCR, assente nel service (D14) |
| 10 | Mappa compressa a sinistra (MEDIA) | inventato: la mappa riempie la colonna di 8 (tavola) |
| 11-13 | Rail, topbar, delta dell'anello (BASSA) | guscio, fuori ambito |

Grafici (padronanza, esercizi) sotto la piega a 1440×900: **chiuso, non è un difetto**: nel mockup `materie.html#dettaglio` stanno nella riga dopo mappa e fonti, quindi sotto la piega anche lì (la differenza è solo la testata più alta di ~60 px per i KPI separati, difetto di Kosmos al punto 1).
Resta omesso per dato (D14): previsione e obiettivo 80 %, secondo anello, micro-copy dei KPI, tag OCR, pagine per fonte.

## Difetti e proposte per Kosmos (sessione 12)
- `crates/kosmos/src/modules/dashboard.rs`: `kpis` dentro la card della testata, come `.hero2` del mockup.
- `GraphMap` (`plot/chart/graph.rs`): larghezza del nodo adattata all'etichetta più lunga (oggi tronca «Serie numeric…») e ordine dei nodi del livello per minimizzare gli incroci (nel mockup `Funzioni` sta sopra `Successioni`).
