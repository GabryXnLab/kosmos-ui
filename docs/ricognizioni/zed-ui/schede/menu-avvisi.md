# Scheda: menu e avvisi (zed-ui, crates/ui)

Fonte `solo-idea` (GPL-3.0-or-later): comportamento a parole, nessun codice. Rev cb38974d3f5c. Cita solo i file, in
`crates/ui/src/components/`: `context_menu.rs`, `right_click_menu.rs`, `popover_menu.rs`, `popover.rs`,
`dropdown_menu.rs`, `modal.rs`, `notification/`, `banner.rs`, `callout.rs`, `tooltip.rs`, `keybinding.rs`,
`keybinding_hint.rs`, `navigable.rs`.

## Cosa fa
- Menu contestuale (`context_menu.rs`): vista con focus proprio che elenca voci, intestazioni, separatori, righe
  libere e sottomenu. Una voce porta etichetta, icona (con posizione, taglia, colore), stato spuntato (segno a sinistra
  o a destra), azione o gestore, gestore secondario, disabilitata, "slot finale" (azione secondaria sulla riga, anche
  visibile solo al passaggio del mouse) e un pannello laterale di documentazione che appare con la voce selezionata.
- Il menu si può ricostruire sul posto (rebuild) senza perdere selezione né sottomenu aperti; esiste una variante
  "persistente" che resta aperta dopo la conferma e una che ricostruisce il menu padre dopo ogni conferma.
- Menu a tasto destro (`right_click_menu.rs`): avvolge qualunque elemento; al clic destro costruisce il menu e lo
  ancora al puntatore oppure a un angolo scelto dell'elemento; blocca il menu nativo e la propagazione.
- Menu a comparsa (`popover_menu.rs`): innesco (bottone) che apre/chiude una vista ancorata; maniglia esterna per
  mostrare, nascondere, alternare, chiedere se è aperto o ha il focus, ricostruire il contenuto. Cambia lato da solo
  se sotto non c'è spazio (test nello stesso file). Offset di default derivato da padding+bordo.
- Dropdown (`dropdown_menu.rs`): bottone con freccia che usa il menu a comparsa; stili, taglia, tooltip, larghezza piena.
- Popover (`popover.rs`): superficie che galleggia, con un "aside" opzionale accanto.
- Banner (`banner.rs`) e callout (`callout.rs`): avvisi in linea con gravità (info, successo, avviso, errore),
  icona, titolo, descrizione (anche scorrevole), slot azioni, pulsante di chiusura, bordo in alto o in basso.
- Modale (`modal.rs`): intestazione (icona, titolo, descrizione, X), sezioni con titolo e meta, piede con slot
  iniziale e finale. Modale d'allerta (`notification/`): titolo, azione primaria, etichetta di chiusura, larghezza,
  contesto di tasti, gestori di azioni, focus tracciato. Toast di annuncio: illustrazione, titolo, elenco puntato,
  azione primaria e secondaria, chiusura. Notifica collaborativa: avatar, testo, accetta/rifiuta.
- Tooltip (`tooltip.rs`): titolo, riga meta più piccola e attenuata, scorciatoia a destra; costruttori che ricavano la
  scorciatoia da un'azione (anche relativa a un focus). Anteprima di link.
- Scorciatoie (`keybinding.rs`, `keybinding_hint.rs`): tasti ricavati dall'azione, resi per piattaforma (simboli su
  macOS, parole altrove), modalità vim, visibilità globale, stato disabilitato, testo piano per l'accessibilità.
- Navigable (`navigable.rs`): involucro che dà frecce su/giù a un elenco di elementi focalizzabili già esistenti,
  con scorrimento fino all'elemento.

## Stati
- Voce: normale, selezionata (tastiera o hover), disabilitata, spuntata, con sottomenu aperto, non selezionabile
  (intestazione, separatore, riga libera). Menu: chiuso, aperto, aperto con sottomenu, persistente.
- Modello hover/tastiera: il menu ricorda chi ha l'ultimo input (puntatore o tastiera). Il test "digitare con il
  puntatore sull'innesco del sottomenu lo lascia aperto" e "il puntatore che esce dopo un tasto lo chiude"
  (`context_menu.rs`) fissano la regola: la tastiera vince finché non si muove il mouse.
- Dropdown: espanso/compresso, esposto come stato per l'accessibilità (`dropdown_menu.rs`).

## API pubblica (solo builder, fatti)
- Menu: costruttore con closure, `header`, `separator`, `entry`, `toggleable_entry`, `custom_row`, `action`,
  `action_checked`, `link`, `submenu`, `submenu_with_icon`, `extend`, `item`, `selectable`, `keep_open_on_confirm`,
  `rebuild_parent_on_confirm`, `embedded_view` (vista libera dentro il menu), `fixed_width`, `spacing`, `key_context`.
- Voce: `new`, `icon`, `icon_position`, `toggle`, `action`, `handler`, `secondary_handler`, `disabled`,
  `documentation_aside`. Sottomenu: `new`, `id`, `disabled`, `icon`, `custom_trigger`.
- Comparsa: `new`, `menu`, `trigger`, `trigger_with_tooltip`, `anchor`, `attach`, `offset`, `with_handle`, `on_open`,
  `full_width`. Tasto destro: `menu`, `maybe_menu`, `trigger`, `anchor`, `attach`. Dropdown: `style`, `trigger_size`,
  `trigger_tooltip`, `handle`, `attach`, `offset`, `tab_index`, `aria_label`, `aria_description`, `aria_value`.
- Avvisi: `severity`, `icon`, `title`, `description`, `actions_slot`, `dismiss_action`, `wrap_content`, `border_position`.
  Tooltip: `simple`, `text`, `for_action`, `with_meta`, `meta`, `key_binding`. Modale: `header`, `section`, `footer`,
  `show_dismiss`. Navigable: `entry` (ordine di chiamata = ordine di traversal).

## Focus, tastiera, accessibilità
- Frecce su/giù saltano le voci non selezionabili e vanno a capo (dall'ultima alla prima e viceversa); Home/End
  vanno a prima/ultima (`context_menu.rs`). Conferma su nessuna selezione chiude il menu; conferma su voce disabilitata
  non esegue; conferma su sottomenu lo apre, dà il focus al suo contenuto e seleziona la prima voce. Freccia destra
  apre il sottomenu, sinistra torna al padre e riseleziona la voce innesco. Escape in un sottomenu chiude solo lui e
  rida il focus al padre. Conferma secondaria esegue il gestore secondario. Test sull'andare indietro oltre le
  intestazioni (stesso file).
- Alla chiusura il focus torna all'elemento che lo aveva prima dell'apertura, ma solo se il focus era nel menu
  (`popover_menu.rs`, `right_click_menu.rs`). Il focus al menu si dà due fotogrammi dopo l'apertura, perché i
  contenuti rinviati non sono ancora nell'albero del focus: evita sfarfallii del bottone padre.
- Perdita di focus (blur) chiude il menu, con una breve tregua dopo il ritorno da un sottomenu per non chiudersi da
  solo. Esiste un'opzione per isolare il contesto di tasti del sottomenu da quello del padre.
- Dropdown: ruolo combobox, nome, descrizione, valore, azioni di espandi/comprimi per tecnologie assistive
  (`dropdown_menu.rs`). Test su focus/selezione con accessibilità attiva e no (`context_menu.rs`).
- Un clic sull'innesco di un menu già aperto lo chiude (`popover_menu.rs`).

## Prestazioni
- Contenuto del menu e tooltip disegnati in livello rinviato con priorità e con occlusione degli eventi sotto; posizione
  agganciata alla finestra con margine fisso, nessun layout a parte. Nessuna virtualizzazione: i menu sono corti; il
  menu lungo scorre. La ricostruzione sul posto riusa selezione e sottomenu invece di ricreare la vista.
  Non ho trovato misure o benchmark nel codice.

## Test
- `context_menu.rs`: circa 20 test di integrazione con finestra reale: sottomenu a lato dell'innesco o sul lato dove
  entra, contenuto del sottomenu con il focus, aggiornamento di sottomenu annidati che conserva antenati e focus,
  vista incorporata che mantiene il focus al clic, conferma senza selezione. Mancano test sulla ricerca per lettera.
- `popover_menu.rs`: apre sotto o sopra secondo lo spazio; `dropdown_menu.rs`: allineamento al bordo agganciato.

## Metodologia
- Un solo menu, composto a catena, per ogni caso (dropdown, tasto destro, comparsa, palette di azioni): cambia
  solo l'innesco. L'innesco è un elemento custom che apre/chiude e ricorda il focus precedente.
- Il menu è il proprietario della navigazione; i sottomenu sono altri menu legati al padre, non liste annidate.
- Le scorciatoie si ricavano dall'azione, non si scrivono come testo: la stessa fonte alimenta voce di menu, tooltip
  e hint.
- Le prove sono test di comportamento con finestra e fotogrammi forzati, non istantanee.

## Come starebbe in Kosmos
Già in Kosmos (`INDICE.md`): `Callout`, `Kbd`, `Dialog`/`DialogCard`/`DialogAction`, `Toast`/`ToastStyle`, `Popover`,
`OverlayCard`, `tooltip`, `context_menu`, `menu_dropdown`, `menu_button`, `MenuBuilder`, `MenuItemSpec`, `MenuTrigger`,
`PopupMenu` (rieesportato da gpui-component, con sottomenu e voci spuntabili), `bind_navigation_keys`. Da verificare
nel codice, non nell'indice, prima di portare:
1. Pannello laterale di documentazione di una voce (assente nell'indice): `OverlayCard` accanto al menu, colori da
   `Palette` (livello `float`), raggio `Shape`, spazi `Space`; testi solo da `Labels`.
2. Slot finale sulla riga visibile solo in hover/selezione: azione secondaria con anello e ruolo da
   `components/interact`, apparizione animata con le durate di `Motion` (rispetta `KOSMOS_REDUCED_MOTION`).
3. Regola "tastiera vince finché il mouse non si muove" per i sottomenu: oggi non c'è prova in Kosmos. Solo come test
   di comportamento sui menu esistenti, non come nuovo componente.
4. Tasto destro con ancoraggio al puntatore o a un angolo, e ritorno del focus all'elemento precedente: da confrontare
   con `context_menu`; se manca, un `MenuTrigger` di tipo clic destro dentro `components/interact`.
5. Tooltip con scorciatoia a destra e riga meta attenuata: controllare se `tooltip` accetta un `Kbd`; la scorciatoia
   dalle azioni è in gpui, non in Kosmos.
6. Banner (avviso a tutta larghezza con gravità) distinto da `Callout`: in Kosmos probabilmente basta una
   variante di `Callout`; non un componente nuovo.
7. `Navigable` (frecce su elementi focalizzabili arbitrari, con scorrimento): confrontare con `bind_navigation_keys`.
Gravità: usare i colori di stato derivati da `Palette`, mai valori fissi. Presenza animata in uscita come da
`presence_guard`.

## Licenza e strada
- Clean-room: nessun codice portabile (GPL-3.0-or-later). Si ricostruisce il comportamento sopra, con test scritti
  da zero sui comportamenti 1-7. Fonte da non incollare nemmeno nei commenti.
- Già coperti: menu base, dropdown, popover, callout, dialog, toast, kbd, tooltip. Valore reale: punti 1-3, 7.
- Non verificato: il comportamento di `PopupMenu` di gpui-component (sottomenu, blur, focus di ritorno) rispetto a
  quanto sopra; la ricerca per lettera; le misure di prestazione.
