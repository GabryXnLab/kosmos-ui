# Revisione di fedeltà: Studio (P-07)

## Sessione 12 (Kosmos v1.1.9, worktree rev-studio, ramo wt/rev-studio)

Mockup `studio.html`, schermi `study` (Quaderno chiuso, come il mockup) e `study-notes` (Quaderno aperto, default dell'app).
Tavole (% pixel diversi): study 1440 scuro 6,62 · 1440 chiaro 7,72 · 1024 scuro 6,21 · 1024 chiaro 7,64 · 760 scuro 7,28 · 760 chiaro 9,02;
study-notes 1440 scuro 7,64 · 1440 chiaro 10,28 · 1024 scuro 8,53 · 1024 chiaro 11,21 · 760 scuro 10,83 · 760 chiaro 12,49.
Giro `agy-ui revisione`: non eseguito (Argon a quota 0 fino al 16/11, il ripiego inventa difetti); la tavola 1440 scuro è stata letta a mano
e ogni punto verificato sul codice e sul service.
**Attenzione alle tavole `study-notes-1024-*`**: nel lotto mostrano la schermata Oggi («Benvenuto in Athena»), non Studio (lo scenario non era
partito a quella larghezza); vanno rifatte. Il difetto a 1024 è stato misurato con catture proprie dalla worktree.

| # | Punto | Esito |
|---|---|---|
| 1 | A 1024 col Quaderno aperto il pannello esce dalla finestra, «Modello» tagliato (ALTA) | **corretto** (commit di questa sessione): `fit_study` e `notebook_chat_floor` riservavano 60 px per il Contesto chiuso, ma il Contesto non è più un pannello a lato (è la cella 4/12 della griglia, che sotto il breakpoint va sotto la chat): minimo 540 + Quaderno 280 > 788 disponibili. Ora il minimo è la sola chat (480) e al Quaderno resta il resto (308 a 1024). Test: `study_fit_closes_context_then_narrows_notebook` (primo + Quaderno ≤ finestra a 1024, rail 236). Ricatturato a 1024: Quaderno tutto dentro la finestra. |
| 2 | Padronanza senza incertezza «± 9» e riga di stima (ALTA) | **corretto in parte**: `MasteryEstimate.uncertainty: Option<f64>` esiste nel service ma non è mai valorizzata (`study/context.rs:126`, «il modello non ha una varianza»); la card ora la mostra («62% ± 9») quando il service la dà (D11), con test `mastery_shows_its_uncertainty_only_when_the_service_gives_one`. Finché il service dà `None` non compare niente. La riga «stima da 9 risposte e 2 esercizi» e il delta «+8 in 2 settimane»: omessi per dato (D14). |
| 3 | Grafico in alto tagliato dal bordo della card della chat | voluto: la lista scorre in fondo all'ultimo messaggio (`scroll_to_end` in `screens/study/mod.rs:136` a ogni messaggio); il grafico è l'inizio del messaggio precedente. |
| 4 | Allegati sotto il campo del messaggio (chip «appunti-lez14-p3.jpg», «Esercizio 3.7.pdf») | omesso: la funzione non esiste (né nel service né nel `Composer` dell'app: il testo parte da solo; l'incolla di un'immagine è altra cosa). Non è un difetto. |
| 5 | Selettore Socratico / Spiega / Esercita | omesso per dato (D14): il service non ha una modalità del tutor. |
| 6 | Card «Prerequisiti» e «Fonti del concetto» con pagine | presenti (E-15 provata), stati «mai visto / solido / incerto» dai dati del service. |
| 7 | Testata: pill «Tutte le fonti», «Esame 18 dic», «stima» | omesso per dato (D14). |
| 8 | «Tutor finto (modalità sviluppo)» e «Modello: …» tagliato nella testata a 1024 con Quaderno | aperto, BASSO: la pill è solo in sviluppo (`dev`); senza, il selettore sta nella card. Il contenitore azione di `SectionHeader` non va a capo (proposta Kosmos sotto). |
| 9 | Chat impilata a una colonna a 1440 col Quaderno aperto (default) | **domanda per il proprietario**, non decisa: il mockup non ha il Quaderno; con la finestra 1440 la colonna della chat (≈ 800 px) sta sotto il breakpoint `lg` e Contesto va sotto la chat. |
| 10 | Rail e topbar (voci Cerca/Audio/Esercizi, avatar «MR») | guscio, fuori ambito. |

### Giro agy (gemini-3.8-flash-high, ripiego da Argon a quota 0, 2026-11-13)

Tavola `study-1440-scuro` su main 0c7a1bcd (Quaderno chiuso). Dichiarati 5 ALTA, 5 MEDIA, 2 BASSA: **ALTA veri e correggibili: 0**. Output: `.claude/.cache/ondata12/agy-studio.md`.

| Punto del revisore | Gravità | Esito |
|---|---|---|
| 1 Padronanza: anello piccolo, «30 %» duplicato, niente «± 9», stima, chip | ALTA | duplicato: inventato (anche il mockup ha «62 %» nell'anello e «62 ± 9» accanto); anello 52 px contro ~84: scelta (`concept_block.rs:46`); incertezza: già gestita quando il service la dà; stima e chip: omessi (D14) |
| 2 Composer senza allegati, strumenti, «Ctrl Invio» | ALTA | omesso: funzione assente (punto 4 della sessione 12) |
| 3 Domanda socratica senza callout, suggerimenti dentro il composer | ALTA | callout: omesso (D14), il messaggio del tutor non marca la domanda; suggerimenti sopra il campo: voluto (`Composer::above`), niente icone |
| 4 Figura: titolo fisso «Grafico», senza «Calcolato dal motore», unità, legenda | ALTA | titolo parametrico, chip e unità: omessi (D14), la scena demo è una parabola senza parametri; i numeri sugli assi: **da verificare** (`study/plot.rs:79-92` li disegna, `scene_block.rs:50-67` no nella cattura), MEDIA se confermato |
| 5 «Fonti: … non trovata nel passo», «costo del turno» come debug | ALTA | inventato: sono esiti reali della verifica delle citazioni (scetticismo, regola 3) e il costo per turno (`study/blocks.rs:117`) è voluto |
| 6-7 Testata senza selettore modalità, 5 card invece di 3 | MEDIA | omesso (D14) / voluto (Contesto e Fonti sono funzioni dell'app) |
| 8-10 Prerequisiti senza icone, Fonti senza chip dorati, citazioni nel testo | MEDIA | omessi (D14) o già presenti con dati reali |
| 11-12 Guscio, scroll in cima alla chat | BASSA | guscio / voluto (`scroll_to_end`, punto 3 della sessione 12) |

## Difetti e proposte per Kosmos
- `SectionHeader::action` (`modules/`): il contenitore dell'azione non va a capo né si restringe; con due elementi larghi (pill + `session_picker`) il secondo esce dalla card. Proposta: `flex_wrap` o `min_w_0` sull'azione.

## Da provare a schermo (collaudatore)
Invio di un messaggio, apri/chiudi Quaderno, clic su una fonte del concetto; a 1024 col Quaderno aperto il pannello deve stare nella finestra.
