# Scheda: pulsanti e chip (zed-ui)

Fonte: `crates/ui/src/components/button/` (button_like, button, icon_button, split_button, toggle_button, copy_button,
button_link), `chip.rs`, `count_badge.rs`, `toggle.rs`, `choice_card.rs`, `disclosure.rs`, `traits/clickable.rs`.
Licenza GPL-3.0-or-later, classe `solo-idea`: sotto è descritto il comportamento, non il codice. Rev `cb38974d3f5c`.

## Cosa fa

- Un **pulsante base** (button_like.rs) fa da fondamenta: altezza dalla taglia, padding stretto sulle taglie piccole e
  largo sulle grandi, bordo solo nelle varianti «contornate», angoli arrotondabili per lato (serve ai gruppi: il
  primo si arrotonda a sinistra, l'ultimo a destra, i centrali no). Ogni pulsante concreto lo avvolge.
- **Button** (etichetta), **IconButton** (solo icona, forma quadrata o larga), **ButtonLink** (etichetta che apre un
  indirizzo, con icona di uscita escludibile), **SplitButton** (azione principale a sinistra, freccia di menu a destra,
  uniti in un solo riquadro con ombra), **ToggleButtonGroup** (righe di 1 o 2 file, un indice selezionato) e
  **CopyButton** (icona di copia che per due secondi diventa un segno di spunta verde con tooltip «copiato»).
- **Chip**: etichetta compatta non interattiva con icona opzionale, colori di fondo e bordo, altezza, tooltip; può
  restringersi e troncare l'etichetta, altrimenti non si comprime mai.
- **CountBadge**: bollino rotondo rosso tenue ancorato in alto a destra del genitore; il numero oltre 99 diventa «99+».
- **Checkbox / Switch** (toggle.rs): tre stati (spento, acceso, indeterminato), etichetta a inizio o fine, tooltip,
  scorciatoia mostrata, modalità «solo visualizzazione» e «segnaposto».
- **ChoiceCard**: riga-scheda cliccabile con indicatore radio o casella, descrizione, stato «non valido».
- **Disclosure**: pulsante-icona a freccia che cambia icona fra aperto e chiuso.

## Stati

- Riposo, hover, premuto, focus da tastiera, disabilitato, selezionato (con stile proprio da selezionato), caricamento
  (button.rs: sostituisce l'icona iniziale con uno spinner rotante, l'icona data viene ignorata).
- Stili: pieno, tinto (accento, errore, avviso, successo), contornato, contornato fantasma, tenue, trasparente.
- Disabilitato: cursore «non consentito» se il cursore normale era la manina; l'icona passa al colore di disabilitato;
  clic e clic destro non sono registrati. Nel pulsante contornato il focus si vede dal bordo, negli altri dal fondo di hover.
- Selezionato: può cambiare etichetta, colore dell'etichetta, icona e stile (`selected_label`, `selected_icon`).
- Lo stato «tre stati» di Checkbox: l'indeterminato ha icona propria; il disabilitato smorza bordo e segno.

## API pubblica

Solo metodi builder, come fatti. Comuni (button_like.rs, tratto di comportamenti condivisi): `disabled`,
`toggle_state`, `selected_style`, `on_click`, `cursor_style`, `tooltip`, `tab_index`, `track_focus`,
`visible_on_hover`, `size`, `style`. Il tratto «cliccabile» (traits/clickable.rs) ha solo due metodi, gestore di clic e
stile del cursore.
- Button: `new(id, etichetta)`, `color`, `label_size`, `start_icon`, `end_icon`, `key_binding`, `key_binding_position`,
  `wrap_key_binding`, `selected_label`, `selected_label_color`, `truncate`, `loading`, `alpha`.
- Sul pulsante base anche: `on_right_click`, `hoverable_tooltip` (il tooltip non sparisce se il mouse ci entra, può
  contenere link o pulsanti), `opacity`, `height`, `auto_height`, `on_a11y_action`.
- IconButton: `new(id, icona)`, `shape`, `icon_size`, `icon_color`, `selected_icon`, `selected_icon_color`,
  `indicator`, `indicator_border_color`, `hover_background`, `active_background`.
- CopyButton: `new(id, testo)`, `tooltip_label`, `custom_on_click`, `icon_size`, `visible_on_hover`, `disabled`.
- ToggleButtonGroup: `single_row`, `two_rows`, `style`, `size`, `selected_index`, `auto_width`, `tab_index`.
- Chip: `new`, `label_color`, `label_size`, `icon`, `icon_color`, `bg_color`, `border_color`, `height`, `truncate`,
  `tooltip`. CountBadge: `new(n)`. ChoiceCard: `radio`, `checkbox`, `description`, `invalid`, `on_click`.
- Disclosure: `new(id, aperto)`, `on_toggle_expanded`, `opened_icon`, `closed_icon`, `shape`, `tooltip`, `disabled`.

## Focus, tastiera, accessibilità

- Il pulsante base dichiara ruolo «pulsante» (sostituibile) e porta etichetta, descrizione, valore, scorciatoie,
  «espanso» e «attivato» come proprietà di accessibilità; azioni di accessibilità aggiuntive agganciabili (button_like.rs).
- Un `tab_index` esplicito registra il pulsante nell'ordine di tab; disabilitando un pulsante già a fuoco resta
  registrato come elemento, ma esce dalla sequenza di tab, così il focus non esce dalla vista.
- Nel gruppo di toggle la base di tab è passata per riferimento mutabile e avanzata del numero di celle: ogni cella
  ha un tab index consecutivo (toggle_button.rs). Non c'è navigazione a frecce: ogni cella è una sosta di tab.
- Il clic sinistro impedisce il comportamento predefinito del mouse-down (non ruba il focus al campo di testo che lo
  precede) e ferma la propagazione; lo stesso per il destro, che sintetizza un evento di clic con pulsante destro.
- ChoiceCard è focalizzabile e col cursore a manina solo se ha un gestore di clic; mostra il bordo di focus solo da
  tastiera; dichiara lo stato «attivato» (choice_card.rs). Switch ha ruolo «interruttore» e usa l'etichetta come nome
  se non ne ha uno esplicito (toggle.rs).
- Il tooltip è raccomandato su quasi ogni elemento interattivo (documentato nel tratto comune); per i pulsanti solo
  icona l'etichetta di accessibilità coincide di solito col tooltip.

## Prestazioni

Nessuna virtualizzazione e nessuna cache: elementi a consumo (`RenderOnce`) ricostruiti a ogni fotogramma, con
`Box<dyn Fn>` per gestori e tooltip. CopyButton tiene lo stato «copiato» in uno stato chiave per id e lo fa decadere con
un timer in background da due secondi, senza polling. Nulla di misurato nel codice.

## Test

Nessun `#[test]` nei file della famiglia. Ogni componente ha solo una anteprima di catalogo (`preview`) con gli stati
affiancati (ad es. ChoiceCard: radio e casella, spenti, accesi, non validi). Niente da copiare come prova.

## Metodologia

- Un unico pulsante base, gli altri lo avvolgono e inoltrano i builder: un posto solo per focus, stati e a11y.
- Stati colore come funzione dello stile: la stessa tabella dà riposo/hover/premuto/focus/disabilitato per ogni stile,
  invece di colori sparsi nei componenti. Kosmos fa già questo con `Palette`.
- Gli stati selezionati hanno etichetta, icona e stile propri: il pulsante-interruttore non richiede un componente a parte.
- Il tooltip «cliccabile» (hoverable) è un pattern separato dal tooltip semplice.
- Feedback temporaneo («Copiato») con stato per id e timer, senza che il chiamante tenga uno stato.

## Come starebbe in Kosmos

Già coperto da Kosmos (`docs/catalogo/INDICE.md`): `Button` (primary/ghost/danger, `loading`, `disabled_reason`,
`shortcut`, `badge`, `wrap`), `IconButton`, `Pill`, `Switch`, `Checkbox`, `RadioGroup`, `Segmented`, `Link`, `Spinner`,
`FilterChip`/`ChipGroup`. Mancano e hanno una domanda reale:
1. **Chip a interruttore** (Athena `handoff/kosmos-2/README.md:77`, KS3-23: «manca un `Chip` a interruttore» per
   `sim_panel`): una `Pill` selezionabile con `toggle_state`, stato premuto, focus e ruolo da `components/interact`.
   Fondo e bordo dal tono di `Palette`, raggio da `Shape`, padding da `Space`; nessun colore o altezza liberi come
   nella fonte (lì `bg_color`/`height` sono manopole di stile: da non portare).
2. **CopyButton**: `IconButton` + feedback temporaneo («Copiato», spunta) con durata da `Motion`; testi da `Labels`
   (nuove chiavi `copy`/`copied`); scrittura negli appunti via GPUI, stato per id.
3. **SplitButton** e **Disclosure**: composizione di `Button`/`IconButton` con raggi per lato (`Shape::inner` per gli
   angoli interni). Prima di farli verificare che le app li chiedano: nessuna riga della domanda li cita.
4. **CountBadge** (bollino sul genitore, tetto a 99+): `Button::badge` esiste ma è in linea; il bollino ancorato in
   alto a destra no. Il «99+» va come funzione di `Labels` per l'inglese/italiano.
5. **ChoiceCard**: scheda-selettore con descrizione e stato non valido; utile alle impostazioni. Verificare prima se
   `RadioGroup` con descrizione la rende superflua.
6. **Pulsante con clic destro**, **tooltip che resta aperto** e **azioni di accessibilità** nel pulsante: da valutare
   sull'`interact` esistente, non come API di stile.
Non portare: colori/altezze liberi (`bg_color`, `height`, `opacity`), gruppi a celle con const generics, navigazione di
tab per cella (meglio frecce, già proprie di `Segmented`/`RadioGroup`).

## Licenza e strada

GPL-3.0: **clean-room**, da questa scheda; chi implementa non apre i file della fonte. Dopo il codice:
`scripts/ricognizione/somiglianza.py` contro la fonte. Strada per voce: Chip a interruttore e CopyButton nuovi in
Kosmos; SplitButton/Disclosure/CountBadge/ChoiceCard solo con una domanda dalle app. Nessuna riga in `THIRD-PARTY.md`
(nulla copiato).
