# Sessione 13 (13 nov 2026, Kosmos v1.2.3, athena 8179881c) — riepilogo per schermata

Tavole finali da un solo binario (108 catture, 0 fallite). Le sezioni «Sessione 12» delle `REVISIONE-<schermata>.md` restano la fonte dei punti; qui l'esito di quelli chiusi dopo. Nessun giro agy nuovo (Argon dal 16/11): è il residuo di P-10.

| Schermata | 1440 scuro | Corretto in sessione 13 | Collaudo | Aperto |
|---|---|---|---|---|
| Oggi | 9,03 % | blocchi del piano con la materia (athena d93076e1) | ok (briefing → Calendario, chip esame) | dock sulla legenda a 760 px (P-09) |
| Materie | 7,71 % | piede Studia/Ripassa/+ Fonte (7f13d0d3), tessera data `DateTile` in «Prossimi esami» (ff4f9180) | ok | — |
| Materia | 7,53 % | etichette della mappa su due righe (Kosmos v1.2.3) | ok | ordine dei nodi dentro un livello (lo decide `GraphMap`) |
| Calendario | 8,63 % | ALTA dei blocchi senza materia (d93076e1), «N blocchi», Ripianifica ghost/Nuovo blocco con icona (c530811a), legenda sotto le chip (Kosmos v1.2.2) | ok | nomi degli esami troncati nella colonna |
| Strumenti | 5,60 % | nessuna modifica | ok | — |
| Banco | 7,65 % | spunta su «Verificato» (69612f75), considerazioni a capo (05c67ab2) | ok | proposta per Kosmos: variante di `ListRow` che va a capo (`list_row.rs:232` tronca sempre col preset athena) |
| Studio | 6,65 % | fonti del concetto cliccabili (2eb31256), Quaderno che si riduce (f0a8413a), numeri sugli assi (089d4dff) | ok | — |
| Esercizio / Ripasso | 7,21 % | «Code di oggi» anche in Esercizio (09914bda) | ok | Ripasso a carte: deciso di no (D14) |
| Impostazioni | 4,54 % | scorrimento continuo con ancore (bd5d0552), sottotitoli a destra (36f3423c) | ok a 1440 | a 760 px la riga di chip taglia due voci (P-09) |
| Profilo | 8,07 % | prova in `Callout` «La prova.» (b516111b) | ok | azioni omesse per dato (D14) |
| Primo avvio / tour | 6,13-7,28 % | nessuna modifica (bottoni ← → a 760 px da v1.2.1) | ok (5 passi, 760 px, data_dir vuoto) | scheda del passo 4 sul dock a 760 px (P-09) |
