# Revisione Oggi (13 nov 2026, Kosmos v1.1.7, `wt/fed-oggi`)

Revisore: `gemini-3.8-flash` (Argon a quota 0, un solo giro su tavole 1440 scuro+chiaro, dopo le correzioni di legenda); i punti sono verificati sulla cattura. Catture a 2500 px di altezza (760: 3300), come le tavole precedenti.

Tavole (pixel diversi, v1.1.6 → v1.1.7): 1440 scuro 9,59 → 8,80 %, chiaro 10,13 → 9,58 %; 1024 10,67 → 10,48 / 12,87 → 11,41 %; 760 13,34 → 11,88 / 13,33 → 12,30 % (760 ora alto 3300: il briefing entra intero, prima era tagliato).

## I 3 ALTA di v1.1.6: tutti risolti
- Etichette X dei ripassi (14 su 14, «media 5» a destra): corretto da Kosmos, verificato a schermo.
- Legenda del conto alla rovescia: ora `RadialBar::legend_below` con contenitore 220 px (a 180 il nome «Tempo trascorso» si troncava). Copertura: `legend_below` con anelli da 170 px, card da 470 px, nomi interi e centro «54%» dentro il buco (prima usciva dagli anelli).
- Orari del briefing a 7 colonne non più troncati; sotto 7 colonne diventa lista verticale (760 px, verificato).

## Punti della revisione (4 ALTA dichiarate dal revisore)
- Briefing: lezioni/eventi tratteggiati, niente azione a fondo tessera, icone di tipo: **vero in parte**. Aggiunte le icone (`BookOpen`, `GraduationCap`, `CalendarDays`, `Flag`) ma `week_grid` non le disegna (limite Kosmos, vedi sotto); azione omessa (nessuna rotta di destinazione definita nel service). Tratteggio delle lezioni: scelta dell'app (`EventKind::Outline`), non toccata.
- Copertura «legenda a destra, quadratini, `· XX% visti`, nota»: **vero ma voluto**: a 375 px il nome lungo si tronca, si è scelto `legend_below` (consiglio K-21). Pallini tondi invece di quadratini: Kosmos. `% visti`, «per materia» e nota: assenti, dati/testi non in service.
- Riprendi (formula, «Prossimo passo», eyebrow con ora): **vero, rimasto**: il service non ha formula né passo successivo (D14); icona `BookOpen` nel chip oro aggiunta, eyebrow «ieri» resta nel secondo chip.
- KPI «Ripassi dovuti» con bottone «Ripassa», senza chip delta né quadratini per materia: **vero, rimasto**: il bottone è la funzione (avvia il ripasso), il delta/scomposizione per materia non esistono nel service.
- MEDIA/BASSA (rail, padronanza con chip su due righe, Lavori in corso, KPI Esercizi `87 %` contro `34`): **in parte veri**; chip su due righe = limite Kosmos; «Esercizi giusti» mostra il conteggio perché il service non dà la percentuale (inventato come difetto, dato diverso).
- Inventati: «barretta laterale mancante» (c'è, 3 px) e «Studio in settimana tutte barre piene» (oggi è evidenziato).

## Difetti di Kosmos (riportati, non toccati)
- `crates/kosmos/src/modules/timeline/week.rs`: `TimelineItem::icon` non è disegnato nelle tessere `week_grid` (le etichette di tipo restano solo testo). Proposta: icona 13 px davanti al `label`.
- `crates/kosmos/src/components/section_header.rs:71-82`: i 5 `LegendChip` della Padronanza vanno a capo sotto il titolo e il lato destro resta vuoto; proposta: titolo senza `flex_1` quando l'azione è avvolgibile.
- `crates/kosmos/src/plot/chart/beside.rs:43-49` / legenda sotto: marcatore tondo, il mockup ha quadratino 10 px r=3.
- `BarChart` Ripassi: l'altezza non riempie la card quando la Copertura accanto è alta (resta vuoto sotto l'asse).

## Barra del titolo
Presenti: frecce, breadcrumb «Oggi», ricerca «Cerca o chiedi ad Athena» con `Ctrl K`, «Attività 2», interruttore del tema. Differenze vere: manca l'avatar (voluto, D14), breadcrumb senza icona sole (BASSA, `app/nav.rs`), manca il footer «Sincronizzato» nella rail. Nessun difetto ALTA.

## Dati demo
Delta delle materie (card Materie) da +29/+34 a circa +3/+8 pt: `backend/sim_overview.rs` passa le sole ultime 5 misure (8 giorni) della serie, la card calcola ultimo meno primo.
Ore notturne: piano e briefing sono pieni ma tutti i blocchi cadono alla stessa ora (02:57-03:44, ora corrente + offset): non vuoti, non spostati al giorno dopo.

---

# Sessione 12 (13 nov 2026, Kosmos v1.1.9, `wt/rev-oggi`)

Tavole `today-*` su athena 506ff2db: 1440 scuro 8,97 % · chiaro 11,27 % · 1024 9,32 / 11,68 % · 760 10,03 / 10,25 %. Un giro agy non fatto: Argon a quota 0 fino al 16/11 e il ripiego inventa difetti; i punti sono verificati a mano su tavola e catture (1440×2500).

| Punto | Gravità | Esito |
|---|---|---|
| «Riprendi» senza formula e «Prossimo passo» | ALTA | **omesso per dato (D14)**, decisione dell'orchestratore: il service non dà formula né passo successivo |
| KPI «Ripassi dovuti» senza delta (`+3`) e scomposizione per materia | ALTA | **omesso per dato (D14)**, stessa decisione |
| Tessere delle lezioni del briefing senza azione | ALTA | **corretto**: il mockup collega ogni tessera a `calendario.html`; ora ogni tessera (lezione, studio, evento, esame) ha l'azione «Apri» che porta al Calendario (`screens/today/briefing.rs`, `TimelineItem::action`, stringa `TODAY_BK_OPEN`). Le etichette del mockup («Inizia», «Prepara», «Apri appunti») dipendono dal tipo e dall'esito, non dal service: una sola etichetta generica |
| Legenda della copertura sotto invece che affiancata | MEDIA | **provato e rimesso `legend_below`**: con `legend_beside(170)` la card da 375 px tronca i nomi reali («Analisi Matema…», «Geometria e Alg…») e il «consolidati» al centro sfiora l'anello; i nomi del mockup sono brevi («Analisi 1»). I marcatori sono ora quadrati (v1.1.9) |
| Chip della Padronanza a capo, `% visti`, nota della copertura | MEDIA | Kosmos (`section_header.rs`) / dato (nessun `% visti` nel service) |
| Eyebrow «Riprendi da ieri, 18:40» | MEDIA | omesso per dato (D14): c'è «ieri», non l'ora |
| Avatar, footer «Sincronizzato» | BASSA | omessi (D14, non esiste il dato) |

Nessun ALTA vero e correggibile rimasto. Gli orari del demo di Oggi dipendono dall'ora della cattura (blocchi a «ora + 1 h»): non è un difetto.

### Giro agy (gemini-3.8-flash-high, ripiego da Argon a quota 0, 2026-11-13)

Tavola `today-1440-scuro` su main 0c7a1bcd. Il revisore ha dichiarato 4 ALTA, 4 MEDIA, 3 BASSA: **ALTA veri e correggibili nell'app: 0**. Output integrale: `.claude/.cache/ondata12/agy-oggi.md` (athena).

| Punto del revisore | Gravità | Esito |
|---|---|---|
| 1 «Riprendi» senza formula, chip bibliografico e «Prossimo passo» | ALTA | omesso per dato (D14), già deciso |
| 2 «Piano di oggi» con 2 voci invece di 6, barra di avanzamento da togliere | ALTA | in parte inventato: la barra verde c'è anche nel mockup; le lezioni del giorno stanno nel briefing, non nel piano; le voci sono i blocchi del piano (`sim_plan.rs:27-38`). Vedi sotto: i blocchi del demo non hanno la materia |
| 3 «Esercizi giusti» come 87 % con «142 su 163» | ALTA | omesso per dato (D14): `kpis.correct_exercises` è un conteggio, non ha il totale |
| 4 «Ripassi dovuti»: bottone «Ripassa» deforma la card, mancano ripartizione e delta | ALTA | bottone: inventato (le quattro card hanno la stessa altezza nella cattura; è l'azione `hero.rs:107-112`); ripartizione/delta: omesso per dato (D14) |
| 5 Rail senza «Studio», con Esercizi/Cerca/Audio, nessun footer «Sincronizzato» | MEDIA | guscio (`app/shell.rs:321`, `Studio` compare con una materia aperta), fuori ambito; footer omesso (D14) |
| 6 Saluto senza nome, riepilogo diverso | MEDIA | omesso per dato (D14): nome utente e stima «in anticipo sul piano» non sono nel service |
| 7 «Serie»/«Giorni di fila», barrette invece di sparkline, badge «record» | MEDIA | scelta di progetto (`hero.rs:115-118`, `trend_strip` su dati giornalieri); «record 19» omesso (D14) |
| 8 Lavori in corso con titoli generici e «fallito» senza azione | MEDIA | omesso per dato (D14): il service non dà il nome del file; il «fallito» è uno stato reale del demo |
| 9-11 clipping inferiore, ore decimali, avatar | BASSA | voluto / omesso (D14) |

**Vero e correggibile (MEDIA, scoperto qui):** nella cattura i blocchi di Oggi non portano la materia (mockup: «Analisi 1 · 12 min»). Stessa causa del Calendario, vedi `REVISIONE-calendario.md`: `backend/sim_plan.rs:75-78`.

## Difetti di Kosmos (invariati dalla sessione 10)
`timeline/week.rs` non disegna `TimelineItem::icon` (ora le icone ci sono: verificato, v1.1.9 le disegna); `section_header.rs:71-82` chip a capo; `RadialBar::legend_beside` tronca i nomi lunghi a 375 px senza adattare la larghezza del disegno (proposta: lato del disegno proporzionale alla card).
