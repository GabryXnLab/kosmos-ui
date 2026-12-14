# Revisione di fedeltà: Ripasso ed Esercizio (P-07)

## Sessione 12 (Kosmos v1.1.9, worktree rev-studio)

Mockup `ripasso.html` (sessione di ripasso a **carte**: domanda grande, «Mostra la risposta», valutazione 1-4 con l'intervallo previsto).
Schermi: `exercise` (la scheda esercizio: risposta, fiducia 1-5, voto del motore) confrontato col mockup; `review` (l'elenco «Da ripassare», senza mockup)
guardato per coerenza. Tavole `exercise`: 1440 scuro 7,00 · 1440 chiaro 8,88 · 1024 scuro 6,99 · 1024 chiaro 9,50 · 760 scuro 8,70 · 760 chiaro 10,43.
`review`: senza mockup (nessuna percentuale). Giro `agy-ui`: non eseguito (Argon a quota 0), tavola letta a mano e punti verificati su codice e service.

| # | Punto | Esito |
|---|---|---|
| 1 | Carta che si gira («Mostra la risposta», `Spazio`, voto 1-4 «come ricordi») invece di campo + «Invia» | diverso per progetto, non un difetto: in Athena il voto lo calcola il motore dall'esito della risposta (D14, regola 3) e la fiducia (1-5) è dichiarata prima; l'autovalutazione a 4 voci del mockup darebbe il voto all'utente. Da decidere col proprietario se serve anche una modalità «a carte» per le domande aperte. |
| 2 | Testata «Sessione di oggi» con legenda Nuove 4 / In apprendimento 3 / Da ripassare 9 e «7 completate · 16 rimaste · circa 9 min» | parziale: «Carta N di M» e la barra ci sono (da `position`); la ripartizione per stato e i minuti stimati: omessi per dato (D14), il service non li dà. |
| 3 | «Questa sessione»: Ricordate 6 su 7, tempo medio 41 s, ritenzione per settimana | parziale: «Com'è andata» dà risposte e giuste/sbagliate per materia; tempo medio e ritenzione settimanale: omessi per dato (D14). |
| 4 | «Code di oggi» con barre per materia e «Prossimi ripassi» con date | presenti nella schermata (Review e Exercise), dai dati del service. |
| 5 | Illustrazione della domanda (molla con massa) | omessa: gli esercizi non portano figure nel service. |
| 6 | Card della domanda più grande (testo 20 px, in alto un'ombra calda) | MEDIA, aperto: il testo della domanda è a corpo normale; non corretto in questo giro (lo stile della scheda è di `exercise/card.rs` e va rivisto insieme a una modalità «a carte» se il proprietario la vuole). |
| 7 | `review`: pagina coerente con `ripasso.html` (hero, elenco con R%, code, esiti) | coerente: stessa griglia 8+4 e stessi toni; il bottone «Comincia il ripasso» porta a `exercise`. Il mockup non ha la pagina d'ingresso, quindi nessun confronto puntuale. |

Nessun ALTA correggibile rimasto aperto: i punti 1-3 e 5 dipendono da dati o da una decisione di prodotto, non dal desktop.

### Giro agy (gemini-3.8-flash-high, ripiego da Argon a quota 0, 2026-11-13)

Tavola `exercise-1440-scuro` su main 0c7a1bcd. Dichiarati 2 ALTA, 4 MEDIA, 2 BASSA: **ALTA veri: 0** (uno scende a MEDIA correggibile). Output: `.claude/.cache/ondata12/agy-ripasso.md`.

| Punto del revisore | Gravità | Esito |
|---|---|---|
| 1 Colonna destra: «Com'è andata / Da rivedere / Prossimi ripassi» invece di «Code di oggi» e «Questa sessione» | ALTA | **vero e correggibile nell'app, MEDIA**: il punto 4 della sessione 12 («Code di oggi presenti») valeva solo per `review`. In `exercise/session.rs:27-34` la colonna ha solo `outcomes/weak/upcoming_card`; la card «Code di oggi» (per materia, `REVIEW_QUEUES`) è in `screens/review/mod.rs:78`: estrarla e metterla in testa alla colonna, dai dati di `practice.due`. «Tempo medio» e ritenzione settimanale: omessi (D14) |
| 2 Card della domanda: testo piccolo, niente gradiente, niente stato/bandierina/matita, niente figura | ALTA | gradiente e testo grande: già in elenco (punto 6 della sessione 12, MEDIA, `exercise/card.rs:28` usa `Text::h2`); chip di stato, bandierina, matita, figura: omessi (D14) |
| 3 Barra «Sessione di oggi» senza ripartizione e minuti | MEDIA | omesso (D14), già annotato |
| 4 Rail, 6 titlebar e avatar | MEDIA | guscio, fuori ambito |
| 5 Testata «Esercizio» con sottotitolo | MEDIA | voluto: il sottotitolo spiega che il voto lo calcola il motore (D14); si potrebbe nascondere a sessione avviata, `exercise/mod.rs:324`, scelta di prodotto |
| 7 Pulsante «Invia» piccolo, niente hint di tastiera | BASSA | diverso per progetto (campo + Invia, non carte) |
| 8 Spazio verticale inferiore | BASSA | la schermata è breve: voluto |

## Difetti e proposte per Kosmos
Nessuno nuovo.

## Da provare a schermo (collaudatore)
Risposta a un esercizio con esito (fiducia obbligatoria, voto del motore, «Mostrami la soluzione»); da `review` «Comincia il ripasso» apre l'esercizio con «Carta 1 di N».
