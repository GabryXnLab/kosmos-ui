# Scheda: indicatori e dati (zed-ui, crates/ui, GPL-3.0-or-later, solo-idea)

Fonte: componenti avatar, indicator, progress (barra e anello), icona decorata, riepilogo diff, tabella con colonne
ridistribuibili, schede, voce d'albero, guide d'indentazione, voci appiccicose, scrollbar, risolutore di angoli,
animazione comune. Solo comportamento a parole; i file sono in `crates/ui/src/components/` e `styles/`.

## Cosa fa
- **Avatar** (avatar.rs): cerchio con immagine, dimensione di default un rem; con bordo il contenitore cresce di un
  pixel per lato, così la facepile può "ritagliare" l'avatar con il colore dello sfondo. Immagine mancante: sfondo
  disabilitato e icona persona attenuata al centro. Filtro scala di grigi. Un indicatore opzionale si sovrappone.
- Due indicatori dell'avatar: **stato audio** (muto / audio spento, chip rosso in basso a destra con icona e
  tooltip) e **disponibilità** (libero/occupato, pallino col 40% della dimensione dell'avatar, **arrotondato a
  pixel intero** perché dimensioni non intere danno ovali; bordo da 2 px opzionale).
- **Indicator** (indicator.rs): tre forme, pallino, barra (a tutta larghezza, angoli alti arrotondati, per il bordo
  inferiore di una scheda) o icona piccolissima; colore semantico e bordo opzionale (non per l'icona).
- **Progress** (progress/): barra con minimo visibile 2% anche a valore zero, passa a un colore "oltre" se il valore
  supera il massimo; anello disegnato a tracciato (due archi per il fondo, arco proporzionale con valore limitato a
  0..1 e partenza in alto), spessore 4 px, raggio derivato da dimensione e spessore.
- **Icona decorata**: icona con sovrapposizione posizionabile (X, triangolo, pallino) con alone del colore di superficie.
- **DiffStat**: «+ n» e «− m» nei colori VCS aggiunto/rimosso, numeri con separatore migliaia, spazio sottile fra segno e cifra, tooltip.
- **Tab / TabBar**: scheda con posizione relativa alla selezionata (primo, medio, ultimo; il bordo cambia lato per fondere la selezionata col contenuto), slot iniziale/finale, lato della chiusura; barra con gruppi di figli iniziali e finali attorno a una fascia scorrevole.
- **Voce d'albero** (tree_view_item.rs): voce da 28 px con disclosure, stato espansa/selezionata/focalizzata, bordo di focus visibile.
- **Guide d'indentazione**: dato un vettore di profondità per le righe visibili, calcola segmenti verticali (colonna, riga di inizio, lunghezza) con una pila: sale/scende di profondità chiude o apre guide; se la riga dopo l'intervallo visibile è più rientrata, la guida "continua fuori vista". Click sulla guida, hitbox personalizzabile, stato attivo/hover/normale.
- **Voci appiccicose**: dato l'elenco delle voci in cima alla finestra con la loro profondità, trova l'"àncora": la prima voce la cui profondità è minore del suo indice (antenato già fissato) oppure quella seguita da una voce uscita di un livello; se la profondità supera l'indice di uno la voce è "in deriva" (scorre via spinta dalla successiva).
- **Colonne ridistribuibili**: trascinare il divisore sposta larghezza solo fra colonne vicine; il resto si propaga a sinistra o destra finché ogni colonna rispetta il minimo (5% di default o minimo scelto, oppure non ridimensionabile); le colonne nascoste cedono la loro quota alle visibili; doppio clic sul divisore ripristina la larghezza iniziale; si trascina su un'anteprima e si conferma a fine drag.
- **Scrollbar**: pollice con minimo 25 px, tracciato opzionale, assi scelti; comparsa 50 ms, scomparsa 400 ms dopo 1 s di inattività; politica di rivelazione (anche per cambio contenuto o solo per scroll); funziona con liste uniformi, liste a altezza variabile e gestori di scroll.
- **Angoli**: raggio interno = raggio esterno − bordo − padding, mai negativo, annidabile a più livelli.
- **Animazione comune**: rotazione continua con un periodo in secondi, senza ridisegnare la vista, fase condivisa fra tutti gli spinner; ingressi da lato con dissolvenza, easing "quint out".

## Stati
Avatar: con/senza immagine, grigio, bordo, indicatore. Indicator: forma × colore × bordo. Progress: sotto, a pieno, oltre il massimo. Tab: selezionata/no × posizione. Albero: espansa, selezionata, focalizzata, hover. Scrollbar: visibile, in animazione, pollice nascosto col tracciato, nascosta, disattivata; pollice in stato normale/hover/trascinato. Guide: normale, hover, attiva.

## API pubblica (solo fatti: nomi dei metodi builder)
Avatar: new, grayscale, border_color, size, indicator. Indicator: dot, bar, icon, color, border_color. DiffStat: new, label_size, tooltip. Barra di avanzamento: new, value, max_value, bg_color, fg_color, over_color. Anello: new, value, max_value, size, stroke_width, radius, bg_color, progress_color. Tab: new, position, close_side, start_slot, end_slot. TabBar: new, track_scroll, start_child(ren), end_child(ren). Voce d'albero: new, on_click, on_hover, tooltip, tab_index, expanded, on_toggle, root_item, focused, track_focus. Tabella: new, header, row, uniform_list, variable_row_height_list, striped, width, width_config, interactable, pin_cols, column_filter, hide_row_borders, hide_row_hover, empty_table_callback. Scrollbar: new, always_visible, id, show_along, style, reveal_policy, with_track_along, with_stable_track_along, tracked_scroll_handle. Guide: indent_guides con with_left_offset, on_click e due callback di calcolo/rendering. Voci appiccicose: sticky_items con with_decoration.
I colori sono passati dal chiamante come valori o come ruolo semantico; i colori fissi (ombra nera all'8%) sono scritti nel componente.

## Focus, tastiera, accessibilità
Solo la voce d'albero porta semantica: etichetta, selezionata, livello (1 radice, 2 figlio), espansa solo sulla radice, indice di tab, handle di focus esterno, bordo `focus_visible`. Avatar, indicatori, progress, DiffStat non espongono ruolo né valore (nessun ruolo di progressbar). Tab non gestisce frecce. Il divisore delle colonne si usa solo col mouse (nessuna via da tastiera). Lacuna da non copiare.

## Prestazioni
Tabelle e liste a righe uniformi virtualizzate; variante a altezza variabile dichiarata più lenta (misura riga per riga). Guide e voci appiccicose si calcolano solo sull'intervallo visibile più una riga di coda; strutture a capacità inline piccola (12/8) per evitare l'heap. La rotazione non ridisegna la vista. Lo scrollbar tiene un solo stato animato e ridisegna al cambio di hitbox. Non ci sono misure nei test.

## Test
Esistono test su: calcolo delle guide (indent_guides.rs), politica di rivelazione, posizione dello scroll che cambia indipendentemente dal contenuto (anche con ancoraggio in basso), tema applicato al bordo del tracciato (scrollbar.rs), geometria del drag delle colonne (redistributable_columns.rs, funzione pura estratta apposta). Nessun test su avatar, progress, tab, albero.

## Metodologia
1. Logica geometrica come funzioni pure testabili (guide, drag colonne, pollice) separate dall'elemento di disegno.
2. Stato di animazione come macchina a stati esplicita (visibile, in animazione con delta, pollice nascosto, nascosto, disattivato).
3. Fasi di drag con anteprima e commit a fine gesto; il payload del drag porta l'id dell'entità proprietaria per ignorare tabelle estranee.
4. Estensioni a trait per comportamenti comuni (rotazione condivisa) invece di opzioni per ogni componente.
5. Aggiramenti dichiarati nel codice (pixel interi per i cerchi) con commento «HACK».

## Come starebbe in Kosmos
Già coperti (INDICE.md): Avatar, Dot, StatusDot, Pill, ProgressBar, ProgressRing, Spinner, Tabs, TreeView, DataTable con Column/ColumnSize, DiffView, ScrollArea, `Shape::inner` per gli angoli concentrici.
Mancanti e candidati, in ordine di valore:
1. **Facepile / pila di avatar** con sovrapposizione e bordo del colore di superficie, "+N" oltre il massimo. Dimensione da `Shape`, bordo `Palette` (superficie), distanza da `Space`, etichetta del +N da `Labels`. Avatar con indicatore di stato (pallino al 40%, arrotondato a pixel intero) via `Dot`.
2. **Guide d'indentazione e voci appiccicose** per `TreeView`/liste lunghe: portare solo l'algoritmo (pila di profondità, àncora, deriva); colori da `Palette` (bordo, bordo attivo), sfasamento da `Space`, hover/attivo animati con `components/interact`. Test: stessi casi sul vettore di profondità, più continua-fuori-vista.
3. **Ridimensionamento colonne a ridistribuzione** per `DataTable`: propagazione del trascinamento con minimi, doppio clic per ripristinare, anteprima + commit, colonne nascoste. Aggiungere sempre l'accesso da tastiera (frecce sul divisore, `interact` per focus e anello) e l'etichetta del divisore in `Labels`, dove la fonte non lo offre.
4. **DiffStat** (conteggi con separatore migliaia e colori di stato derivati da `Palette`), **icona decorata** (sovrapposizione X/triangolo/pallino), **barra di avanzamento oltre il massimo** (colore di errore da `Palette`, quota minima visibile) e **valore ignoto** `fg3` con «—» (regola di Kosmos, la fonte non la ha).
5. Scrollbar a rivelazione: verificare cosa fa già `ScrollArea`; di interesse la politica (solo scroll o anche contenuto) e il pollice minimo; durate solo da `Motion`, ridotto movimento rispettato.
Non importare: durate e colori fissi (ombra nera, ms scritti), spaziature in pixel letterali.

## Licenza e strada
Fonte GPL-3.0-or-later: **clean-room**, nessuna copia. Implementare dalla descrizione sopra, con test scritti dai casi comportamentali (vettori di profondità, drag con minimi, 2% minimo, oltre il massimo). Dopo l'implementazione `scripts/ricognizione/somiglianza.py` sulla fonte. Strada: voci separate per 1, 2, 3, 4; la 5 solo dopo il confronto con `ScrollArea`. Non verificato: pezzi interni dello scrollbar oltre la riga 1000 e la parte di rendering della tabella.
