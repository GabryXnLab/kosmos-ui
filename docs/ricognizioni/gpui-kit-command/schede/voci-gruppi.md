# Scheda: voci e gruppi della palette (CommandItem, CommandGroup, CommandEntry)

Fonte: gpui-kit `crates/component/src/command/item.rs` (rev 370ff11), Apache-2.0, classe `copiabile`.
Kosmos ha già `Command` (voce piatta con `group` come stringa) e `CommandPalette` in `crates/kosmos/src/overlays/palette.rs:60`.

## Cosa fa
- `CommandItem` è una voce con etichetta opzionale, icona, parole chiave, azione, flag `checked`, `disabled` e un contenuto riga personalizzato (item.rs:9-19).
- `CommandGroup` è una sezione con titolo opzionale e un elenco di voci. Il titolo sparisce se il filtro nasconde tutte le voci (item.rs:200-206).
- `CommandEntry` è l'elemento di primo livello: voce sciolta, gruppo o separatore (item.rs:261-271). Un separatore a inizio, a fine o accanto a un altro separatore dopo il filtro non si disegna (item.rs:267-270).
- Filtro: la query vuota accetta tutto. Altrimenti confronto «contiene», senza maiuscole, su etichetta e parole chiave (item.rs:125-137). Percorso rapido per ASCII senza allocare, `to_lowercase` per Unicode (item.rs:178-191).
- Confronto con Kosmos: il filtro di Kosmos è fuzzy con punteggio, ordinato dentro il gruppo (`overlays/fuzzy.rs:126-143`); qui è solo sottostringa, quindi Kosmos è già più ricco. Il raggruppamento di Kosmos è implicito (stringa `group`, ordine di prima comparsa, palette.rs:185-189); la 1.0 ha gruppi e separatori espliciti.

## Differenze rispetto a Kosmos `Command`
| Tema | gpui-kit | Kosmos |
|---|---|---|
| azione GPUI al posto di un id stringa | `action` (item.rs:64); mostra anche il tasto attivo | solo `id` e `shortcut` testuale |
| spunta «scelto» | `checked` (item.rs:74), a destra, ignorata se c'è un tasto (state.rs:1233) | assente |
| contenuto riga libero | `child` con closure pura, può girare più volte (item.rs:95) | assente |
| etichetta opzionale | sì, per contenuti liberi | obbligatoria |
| gruppi | struttura con titolo e separatori | stringa |
| keywords, disabled | sì (item.rs:80, 193) | già presenti |
| `same_layout` | confronto per riusare righe e misure fra ricostruzioni identiche (item.rs:150) | assente |

## Stati
Normale, selezionata (evidenziata), disabilitata (testo attenuato, non cliccabile, saltata dalla tastiera), spuntata. Hover seleziona la riga (state.rs:1217-1226).

## API pubblica
`CommandItem`: new, label, icon, action, checked, keywords, child, disabled (da `Disableable`). `CommandGroup`: new, label, item, items, heading. `CommandEntry`: Item, Group, Separator, con `From` da voce e da gruppo. Tutti `Clone` (azione clonata con boxed_clone, item.rs:21-33).

## Focus, tastiera, accessibilità
- Su/giù avanzano di una voce con giro completo e saltano le disabilitate (state.rs:642-662). Kosmos ha lo stesso giro ma `step` non salta le disabilitate (palette.rs:158-165): da correggere.
- Invio conferma solo se la voce non è disabilitata (state.rs:706-711). Esc svuota prima la query e chiude solo alla seconda pressione (state.rs:675-690); in Kosmos non verificato.
- Conferma: invia l'azione, poi chiama il gestore di conferma in differita con il percorso (sezione, posizione) (state.rs:715-724).
- Riga con ruolo opzione di lista, nome dall'etichetta (il testo è in un figlio non accessibile), `selected` e `disabled` esposti (state.rs:1208-1215, 1241).

## Prestazioni
Elenco appiattito in titoli e voci, una sola lista virtualizzata (state.rs:80). L'icona è in `Box` per non gonfiare ogni voce (item.rs:12-14). Altezze dei modelli di riga misurate una volta e riusate (state.rs:731-806). `same_layout` evita rimisure se il modello è invariato; con `child` non vale mai, perché l'altezza può cambiare (item.rs:143-150). Query minuscola calcolata una volta per ricalcolo.

## Test
item.rs:318-357: un clone mantiene azione e figlio pigro, usabili dopo `drop` dell'originale. item.rs:360-385: etichetta opzionale; corrispondenza su etichetta, parole chiave, maiuscole e Unicode. In state.rs ci sono molti test su spunta (2458), salto delle disabilitate (2612), selezione e conferma.

## Metodologia
Il modello è dato (voci), la vista deriva da esso. La derivazione è separata dal rendering. Il confronto `same_layout` serve alla stabilità fra ricostruzioni dell'host. Test sul comportamento di filtro puro, senza finestra.

## Come starebbe in Kosmos
- Aggiungere a `Command` il campo `checked` (builder `checked(bool)`): spunta a destra con `IconName::Check` e colore da `Palette`, dimensione dalla scala icone, niente colori scritti; nascosta se c'è `shortcut`.
- Gruppi espliciti: un `CommandGroup` con titolo da `Labels` se manca; i separatori restano esclusi finché il filtro non li rende ambigui (regola item.rs:267-270). Valutare se serva, dato che `group` stringa copre il caso comune.
- `child` personalizzato: solo se un'app lo chiede (domanda delle app non vista nella scheda).
- Azione GPUI al posto dell'id: generica, ma cambia l'API; meglio un `on_run` per id come oggi, più un metodo `action` opzionale.
- Interazione (focus, ruolo `ListBoxOption`, hover animato) da `components/interact`; spaziature da `Space` (`s1`..`s3`); testi (segnaposto, «nessun risultato») da `Labels`.
- Correzioni a costo minimo: salto delle disabilitate in `step`, Esc che svuota la query prima di chiudere.

## Licenza e strada
Apache-2.0: copia con attribuzione possibile, ma la struttura di Kosmos è diversa (token, interact, fuzzy), quindi conviene portare solo la logica. Candidati: item.rs:178-191 (`contains_ignore_case`, probabilmente superata dal fuzzy di Kosmos), item.rs:261-306 (`CommandEntry` con le `From`), state.rs:642-662 (salto disabilitate). Attribuzione: copyright degli autori di gpui-kit come da `LICENSE-APACHE` della fonte, testo della licenza, eventuale `NOTICE` (nessuno trovato nella radice della fonte), riga in `THIRD-PARTY.md` con rev 370ff11. Strada: copia con attribuzione per le poche funzioni; il resto già coperto o clean-room.
