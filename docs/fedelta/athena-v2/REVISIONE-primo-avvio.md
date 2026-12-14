# Revisione di fedeltà: Primo avvio, stato vuoto (P-08)

Sessione 12 (13 nov 2026, Kosmos v1.1.9, `wt/rev-oggi`). Nessuna tavola: confronto a occhio fra le catture `vuoto-*` (`ATHENA_DEV_FAKE=1 ATHENA_DEV_SCENARIO=vuoto`, 1440×900 e 1440×1250 per il fondo) e la pagina sotto il tour di `primo-avvio.html`. Il tour (anello, scheda, `app/tour.rs`) non è rivisto: è di un altro agente. Giro agy non fatto (Argon a 0 fino al 16/11).

Struttura: coincide. Titolo «Benvenuto in Athena», sottotitolo identico, scheda «Per cominciare» con i tre passi numerati e testi identici, bottone primario «Aggiungi la tua prima materia» + «Collega Google Calendar», «Prossimi esami» a destra, riga «Le tue materie» / «Ripassi di oggi» / «La tua settimana», «Le fonti» con trascina-qui e testo sulla scrittura a mano.

| Punto | Gravità | Esito |
|---|---|---|
| «Benvenuto in Athena, Marco» e avatar «MR» | BASSA | omessi per dato (D14): l'app non ha un nome utente |
| «Rivedi il tour» nel hero | MEDIA | aperto: nell'app sta in Impostazioni › Generale (d5cb26ac); un bottone nel hero tocca `app/tour.rs`/`shell.rs`, fuori dal mio perimetro |
| «tre passi, dieci minuti» | BASSA | «dieci minuti» omesso: non è un dato misurato (D14) |
| Passo 2 con bottone «Importa le fonti» accanto al primario | MEDIA | voluto: senza una materia non c'è dove importare; il bottone compare a materia creata |
| Card tratteggiata «Aggiungi la tua prima materia» con «0» | MEDIA | resa come `EmptyState` con icona `+` e azione «Aggiungi una materia» (non tratteggiata, senza contatore `0`): stessa funzione. Il tratteggio non esiste in Kosmos (`Card` solo piena) |
| «Prossimi esami»: azione «Aggiungi un esame» | MEDIA | l'app mostra «Aggiungi una materia» (l'esame è un campo della materia: senza materia non esiste); corretto per il modello dati |
| «Ripassi di oggi»: azione «Comincia a studiare» | MEDIA | omessa: senza fonti non c'è niente da studiare; resta il testo |
| «La tua settimana»: heatmap vuota | MEDIA | `EmptyState` con icona e testo, senza reticolo vuoto: Kosmos ha lo stato vuoto di `CalendarHeatmap` (K-08) ma qui serve il testo con la promessa |
| «Le fonti»: riquadro a larghezza piena con EmptyState orizzontale | BASSA | card da 8 colonne, EmptyState verticale con «Comincia da una materia» |

Nessun ALTA. Azioni da provare a mano (collaudatore, da `data_dir` vuoto): «Aggiungi la tua prima materia» e «Aggiungi una materia» aprono Materie col modulo di creazione già aperto; «Collega Google Calendar» apre Impostazioni.

## Difetti e proposte per Kosmos
Variante tratteggiata di `Card`/`IconTile` (card «prima materia»); `EmptyState` orizzontale con azione (riquadro «Le fonti»). Ancore del tour: K-24.
