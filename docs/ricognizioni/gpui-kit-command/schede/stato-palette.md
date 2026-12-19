# Scheda: stato-palette (CommandState + Command)

Fonte: gpui-kit rev 370ff11, `crates/component/src/command/` (`state.rs`, `command.rs`, `item.rs`). Licenza Apache-2.0, classe `copiabile`.
Confronto con Kosmos: `crates/kosmos/src/overlays/palette.rs` (327 righe) e `overlays/fuzzy.rs`. Kosmos oggi: `Command` (id, label, gruppo, icona, scorciatoia, keywords, disabled) e `CommandPalette` aperta come overlay.

## Cosa fa

Motore della palette separato dalla vista. `CommandState` (state.rs:159) è una entità che possiede campo di ricerca, scroll virtuale, modello di righe e indice evidenziato. `Command` (command.rs:64) è un `RenderOnce` che installa nello stato il modello (voci, gruppi, separatori, opzioni) a ogni render e disegna il contenitore (state.rs:1271).
Il modello è piatto: intestazioni, voci, separatori (state.rs:83). I gruppi si appiattiscono in righe così la lista virtuale scorre una sola sequenza.

Filtro (state.rs:414): se la ricerca è attiva e il filtro acceso, tiene le voci il cui label o una keyword contiene la query, senza distinguere le maiuscole (item.rs:125, 178; ramo ASCII senza allocare). Niente punteggio e niente riordino: l'ordine è quello del modello. Un gruppo senza voci perde anche l'intestazione. Un separatore compare solo se dopo c'è qualcosa, quindi spariscono quelli iniziali, finali e doppi (state.rs:430-433).

Differenze rispetto a Kosmos oggi:
- Kosmos filtra con punteggio fuzzy, per gruppo, e mette in testa i comandi dinamici (fuzzy.rs `arrange`): in questo la 1.0 è più povera, non va portata.
- La 1.0 ha il modello di selezione che a Kosmos manca (sotto).

## Stati

- Selezione: indice nei soli risultati, oppure nessuna (state.rs:159 campo e 505). Dopo ogni cambio di query la selezione va alla prima voce non disabilitata, e se non ce ne sono resta vuota (state.rs:505-513). Kosmos riporta sempre a zero, anche se disabilitata.
- «Nessuna selezione voluta»: il proprietario può azzerarla con `set_selected_index(None)` e un rinnovo del modello non la rimette (state.rs:320-350).
- Caricamento (state.rs:370): mostra lo spinner nel campo e nasconde il messaggio di vuoto finché la risposta non arriva (state.rs:1271-1416). Pensato per `on_query` asincrono. Kosmos ha il provider sincrono `on_palette_query` e nessuno stato di attesa.
- Vuoto: slot personalizzabile, altrimenti messaggio (state.rs:1243).
- Non ricercabile: senza campo; il focus va al contenitore (state.rs:358-366).
- Voce disabilitata: visibile, saltata dalle frecce, Invio la ignora (state.rs:644-666, 706-712). In Kosmos le frecce la attraversano e solo Invio la ignora (palette.rs:167).

## API pubblica

`CommandState`: `new`, `query`, `set_query`, `selected_index`, `set_selected_index`, `matched_count`, `focus`, `set_loading`, `is_loading`.
`Command` builder: `new`, `item`, `items`, `group`, `separator`, `searchable`, `filterable`, `highlight_matches`, `on_query`, `on_select`, `on_confirm`, `on_cancel`, `placeholder`, `aria_label`, `empty`, `max_h`, `scroll_bounce`, `bordered`, `header`, `footer`, più `Sizable` e `Styled`.
Le callback ricevono un `IndexPath` (sezione, riga) nel modello originale, non l'indice filtrato (state.rs:308-318). Le voci possono portare un'azione GPUI che viene spedita alla conferma (state.rs:706-728).

## Focus, tastiera, accessibilità

- Contesto tasti «Command»: su, giù, Invio, Esc (state.rs:68-76). Giù dal niente va all'ultima voce, su al primo; giro circolare (state.rs:644-666).
- Esc svuota prima la query, poi chiude; l'azione di annullamento resta propagata così il dialogo ospite la vede una volta sola (state.rs:691-704). In Kosmos Esc chiude subito.
- Passare il mouse seleziona senza scorrere, per evitare il ciclo hover-scorri-hover con una riga tagliata (state.rs:611-624).
- Callback `on_select`, `on_query`, `on_confirm` differite fuori dal prestito dello stato (state.rs:530-558, 706-728); `on_cancel` è l'unica sincrona. Test dedicati sull'ordine.
- Accessibilità: la lista ha ruolo ListBox (state.rs:1339, voci 1209 con ruolo ListBoxOption) e il campo prende `aria_label`; i tasti mostrati usano le scorciatoie reali della voce (state.rs:1146). Kosmos usa `Role::ListItem` per ogni voce tramite `interact`.

## Prestazioni

- Lista virtuale con altezze per riga (state.rs:1370-1410). Le righe visibili sono le sole disegnate e misurate. Altezze di modello: intestazione e voce misurate una volta (state.rs:732-810), separatore fisso (state.rs:36), voci personalizzate misurate solo quando entrano in vista (state.rs:1085-1128).
- Chiave di misura: larghezza utile, rem e stile del testo; si rimisura solo se cambia (state.rs:561-598). Un cambio di scorciatoia rimisura solo la riga visibile.
- Un nuovo modello identico non cancella le misure né lo scroll (`same_layout`, item.rs:143).
- Il filtro è lineare per ogni battuta e rialloca gli elenchi di righe e match (state.rs:414-503); la selezione e la query sono confrontate prima di notificare per non ridisegnare a ogni fotogramma (state.rs:1001-1020 per il segnaposto).
- Kosmos: la lista è uno scroll normale con tutte le righe e un elemento per voce, adeguato a decine di voci, non a migliaia. Il costo del modello misurato lo vale solo con righe di altezza variabile.

## Test

36 test GPUI in `state.rs` dalla riga 1417. Casi utili da riprodurre come specifica: gruppi senza corrispondenze nascosti (1903), keyword senza label (2132), tutte le voci disabilitate (2281), prima voce abilitata tardi con scroll (2650), frecce con salto dei disabilitati e giro (2352), selezione per indice originale (2384), ordine delle callback (1540, 1656), rimisura per larghezza, rem e tipografia (2758-2826), destra-a-sinistra (3116).

## Metodologia

Il motore tiene tutto lo stato interattivo in un'entità, il componente è solo una vista del modello. Le callback si differiscono per non toccare lo stato mentre è prestato. Le righe vengono misurate in prepaint e rinotificate al fotogramma successivo (state.rs:600-609). Un test per ogni invariante del modello (disabilitati, ordine, scroll).

## Come starebbe in Kosmos

Non portare `CommandState` intero: dipende da `InputState`, `v_virtual_list`, `Scrollbar`, `Theme` di gpui-component, tutti con colori non da `Palette`. Portare le regole.
1. Selezione: prima voce non disabilitata dopo ogni query, nessuna se tutte disabilitate; frecce che saltano i disabilitati e girano. Piccolo patch a `step` e a `new` in `palette.rs`; test sul modello puro (indice, elenco con disabilitati).
2. Esc: prima svuota, poi chiude. Cambia il comportamento dell'overlay già in uso: decisione di prodotto da confermare con le app prima di farlo.
3. Separatori nel modello e rimozione di quelli orfani. Un solo `Command::separator()`. Oggi i gruppi bastano; da valutare solo se un'app lo chiede.
4. Stato di caricamento per `on_palette_query` asincrono: `Space` per la distanza, `Labels` per il testo di attesa (nuova stringa nelle due lingue, guardia `labels_guard`), spinner dei componenti Kosmos esistenti. Serve prima la domanda delle app.
5. Virtualizzazione: solo se le app superano alcune centinaia di voci; usare una lista Kosmos già virtualizzata, non portare le misure per riga. Altezza fissa `Shape::control_h`, quindi niente misurazione: bastano range e offset.
6. `set_selected_index`, `matched_count`, evidenziazione del match nelle label (`highlight_matches`): rinviare.
7. Colori: tutti da `Palette` (selezione `hover`, barra `accent`, testo disabilitato `fg3`); durate da `Motion`; distanze da `Space`; focus e ruoli solo da `components/interact`. Testi di vuoto e suggerimenti da `Labels`. Niente numeri scritti.

## Licenza e strada

Apache-2.0. Strada: clean-room delle regole di selezione e dei test (sono comportamento), nessuna copia di codice, perché il motore non si innesta sulle astrazioni di Kosmos. Se si copiasse un tratto (es. lo scorrimento circolare, state.rs:644-666): mantenere il copyright «2024 - 2026 Longbridge» e la licenza, indicare le modifiche, nessun `NOTICE` nella fonte (verificato), riga in un `THIRD-PARTY.md` che in Kosmos oggi non esiste e va creato. Esito: già coperto in parte (fuzzy, overlay, tastiera di base); mancante: selezione senza disabilitati, Esc a due tempi, caricamento, virtualizzazione.
