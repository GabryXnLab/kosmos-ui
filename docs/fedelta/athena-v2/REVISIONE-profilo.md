# Revisione di fedeltà: Profilo (P-07)

## Sessione 12 (Kosmos v1.1.9, worktree rev-profilo)

Tavole (% pixel diversi, v1.1.9, prima del giro): 1440 scuro 7,91 · 1440 chiaro 10,48 · 1024 scuro 7,97 · 1024 chiaro 10,89 · 760 scuro 9,19 · 760 chiaro 11,00. Un giro `agy-ui revisione` (`gemini-3.8-flash-high`, Argon a quota 0: ogni punto verificato sulla tavola e sul codice). Le tavole nuove le rifà l'orchestratore.

| # | Punto (gravità del revisore) | Esito |
|---|---|---|
| 1 | Barra, prova e azioni a filo sotto l'icona invece che sotto il testo (ALTA) | **corretto**: rientro di 52 px (tile 40 + spazio 12) in `screens/profile/traits.rs`, verificato con cattura 1440 scuro (commit di questa sessione) |
| 2 | Chip «Fiducia alta/media/bassa» al posto di `0.42 ±0.35` (ALTA) | omesso per dato (D14): il service dà valore, ± e osservazioni, non un livello di fiducia; soglie su ± sarebbero un numero inventato. Il valore ± è il dato onesto (regola 6) |
| 3 | Prova in callout con «La prova.» e linguaggio naturale (ALTA) | aperto, MEDIA: la riga ha il testo del service (`proof_line`); il riquadro è `Callout` di Kosmos, non adottato in questo giro |
| 4 | Azioni: «Vedi le N osservazioni», «Non usarlo», icone (ALTA) | «Vedi le osservazioni» omesso per dato (D14: il service non elenca le osservazioni di un tratto); «Dimentica» azzera stima e osservazioni, «Non usarlo» del mockup è un'altra semantica (disattivazione), quindi non rinominato; icone sui bottoni: aperto, BASSA |
| 5 | Legenda con mini-barra e chip Alta/Media/Bassa (MEDIA) | omesso per dato (D14), segue il punto 2 |
| 6 | «Le tue correzioni» assente senza override (MEDIA) | inventato in parte: la card compare solo con correzioni vere (nel mockup sono dati di esempio); il demo non ne ha |
| 7 | Banner «Il profilo non contiene giudizi» (MEDIA) | tenuto: ribadisce la regola 6 sopra i tratti; costa ~50 px |
| 8 | Barra di 5 schede non nel mockup (MEDIA) | tenuto: Mappa, Dubbi, Segnalazioni e Fatti sono schermate reali del profilo, il mockup mostra solo la prima |
| 9 | Testata: sottotitolo, chip «6 tratti · 313 osservazioni», «Esporta il profilo» (MEDIA) | aperto, BASSA: il chip è calcolabile dalle righe ma non è stato aggiunto; «Esporta (JSON)» dice cosa esce davvero |
| 10 | Icone tutte uguali (BASSA) | **corretto**: icona per `TraitKey` (`trait_icon`: Target, Crosshair, Scale, Gauge, Timer, HandHelping, Zap, TrendingUp, Hourglass, ArrowLeftRight, CalendarDays, Battery) |
| 11 | «Cosa non registro»: lucchetto, quadratini rossi (BASSA) | aperto: il quadratino arrotondato richiede `.rounded` (style_guard), servirebbe un helper di Kosmos |
| 12 | Scala con tacche e unità (BASSA) | omesso per dato (D14): i tratti del modello sono adimensionali (−1…1, 0…1) |

I tratti del mockup (ritmo di studio, orari, esercizi che ti riescono) non esistono nel modello (whitelist D11 = i 12 `TraitKey`): non aggiunti.

**Correzione di un tratto (Segmented del mockup)**: raggiungibile, «Correggi» apre un campo numerico con Salva/Annulla (`traits.rs`, `trait_actions`) e «Non è vero» toglie la correzione. Il `Segmented` del mockup non c'è e non serve: `ProfileFix::Set { value: f64 }` accetta un numero libero, non una scelta discreta. Non catturata (serve un clic): al collaudatore.

## Difetti e proposte per Kosmos
- `RangeBar` (`components/range_bar.rs`): solo due estremi, nessuna tacca intermedia con unità (serve solo se un giorno i tratti avranno unità).
- Manca un marcatore elenco quadrato (6 px) per «Cosa non registro»; oggi è il carattere «•».
