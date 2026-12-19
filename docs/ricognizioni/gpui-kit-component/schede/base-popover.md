# Scheda: base/popover (gpui-kit-component, Apache-2.0, copiabile)

Fonte: `crates/base/src/popover.rs` (circa 780 righe con i test; codice utile 1-471).

## Cosa fa
Popover senza stile: innesco più contenuto ancorato, con stato aperto/chiuso, chiusura e ciclo del focus.
Aspetto, posizionamento e animazione sono lasciati all'app (popover.rs:34-38). Il contenuto è un ruolo
dialogo non modale (popover.rs:434-437), `occlude` e `tab_group` (439). Posizionamento delegato a un `Popup`
(ancora, scarto, confine, callback di geometria: popover.rs:400-407), che sta in un altro file non letto.

## Stati
- Aperto/chiuso in `PopoverState` (popover.rs:39-49), iniziale con `default_open`, oppure controllato con `open`
  che a ogni render si sincronizza (389-391).
- Trigger riceve `is_open` e se aperto si segna «aperto», non «selezionato» (316-319; test 728).
- Chiuso: si disegna solo l'innesco (428-430). Nessuna uscita animata: il contenuto sparisce subito.

## API pubblica (solo builder)
`Popover::new`, `anchor`, `offset`, `boundary`, `on_position`, `mouse_button`, `trigger`, `trigger_with`,
`default_open`, `open`, `track_focus`, `overlay_closable`, `on_open_change`, `content`; è `Styled` (stile del
contenitore dell'innesco, 373-379). `PopoverState`: `is_open`, `show`, `dismiss`, `track_focus`.
Il contenuto riceve lo stato, quindi può chiuderlo (361-370).

## Focus, tastiera, accessibilità
- Apertura: ricorda l'elemento col focus (151), sposta il focus su quello tracciato o sul contenuto (118-123).
- Chiusura: rende il focus all'elemento precedente solo se il focus era dentro (156-163, 125-132). Se all'apertura
  non c'era focus, toglie il focus invece di lasciarlo su una maniglia fuori dall'albero (127-130).
- Apertura controllata: il focus si sposta dopo il fotogramma (`window.defer`, 172-178) per non riportare due
  volte il focus all'albero di accessibilità a metà prepaint (167-171).
- Tasti: Esc chiude (20, 23); Invio e Spazio sull'innesco alternano (21-22, 409-415); dentro il contenuto sono
  neutralizzati perché spettano al controllo con il focus, non all'innesco o a un dialogo esterno (24-28).
- Clic fuori chiude (446-468), disattivabile con `overlay_closable`. Bottone del mouse configurabile (416).
- Popup annidati: un menu aperto da dentro è disegnato fuori dai bordi; un clic dentro di esso non è «fuori»
  dal popover. Lo stato si registra come contesto differito (65, 96) e la chiusura per clic fuori controlla se ne
  esiste uno più recente, altrimenti rimanda il controllo a fine evento (450-465). Il contesto viene
  rilasciato anche se lo stato è raccolto senza chiudere (46-48, test 484).
- Sottoscrizione a `DismissEvent` (186-192) per chiudere da fuori, tenuta debole (182-184).
- Niente trappola Tab nella fonte: `tab_group` raggruppa soltanto.

## Prestazioni
Nessuna virtualizzazione. Stato in `use_keyed_state`, quindi raccolto quando l'innesco esce dall'albero (test 484:
innesco in una lista virtuale). Alloca closure e `AnyElement` per render, come ogni `RenderOnce`.

## Test
Sei `gpui::test` (popover.rs:473-780): contesto differito rilasciato alla distruzione (483) e a chiusura (497);
apertura con clic e chiusura fuori, `on_open_change` = [true, false], focus tolto (553); clic nel popup annidato
non chiude, fuori chiude entrambi (618); `default_open` senza attivazione (661); trigger «aperto» (728); apertura
da tastiera (753). Tutti riutilizzabili come casi per Kosmos.

## Metodologia
Separare stato e vista (`PopoverState` entità, `Popover` `RenderOnce`); commenti che spiegano il perché di ogni
ordine di eventi (race di chiusura contro riapertura: «open» è quello disegnato, 421); test per ogni regressione.

## Come starebbe in Kosmos
Kosmos ha già `Popover` (`crates/kosmos/src/panels/popover.rs:38`, catalogo.rs:155): innesco, `content`,
`content_closable`, `placement`, `align`, `open_initially`, `on_open_change`; chiusura con Esc e clic fuori,
`focus_trap`, rilascio del focus, ribaltamento, uscita animata con `overlays::presence` (141) e `OverlayCard`.
Quindi la fonte fa in più, e Kosmos non ha:
1. Popup annidati (menu o select dentro il popover): oggi il clic nel menu chiude il popover (panels/popover.rs:
   145-148 chiude senza controllo). Serve un registro dei popup differiti, magari dentro `presence`, con test.
2. Apertura controllata (`open`) con focus differito.
3. Esc e Invio/Spazio dell'innesco nel contesto del contenuto; Kosmos li fa su «Popover» (da verificare).
4. `overlay_closable(false)`, `mouse_button`, `boundary`, `on_position` (freccia). Marginali; `boundary` utile nelle
   viste con pannelli. Passano da `Placement`/`Align`, nessuna misura scritta: restano token (`Space`, `Shape`).
5. Test: nested, stato rilasciato se l'innesco sparisce, nessun focus a chiusura.
Resta in Kosmos: tutto ciò che è stile (`Palette`, `Shape`, `OverlayCard`), le presenze animate e `interact` per
l'anello. Testi: nessuno nella fonte; Kosmos non aggiunge `Labels` (il ruolo dialogo vuole un nome: usare l'etichetta
dell'innesco, da valutare).

## Licenza e strada
Apache-2.0, Copyright 2024-2026 Longbridge (LICENSE-APACHE alla radice; nessun `NOTICE`). Per il punto 1 conviene la
copia con attribuzione di popover.rs:79-85, 94-97, 446-468 e dei test 483-511, 618-660, con intestazione di
provenienza nel file, copia della licenza e riga in `THIRD-PARTY.md`. Dipende da `GlobalState::register_deferred_popover`
(fuori da questa famiglia): va portato anche quel registro, o riscritto sopra `presence`.
