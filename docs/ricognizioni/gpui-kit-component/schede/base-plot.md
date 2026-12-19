# Scheda: base/plot (gpui-kit-component, crates/base/src/plot/)

Fonte Apache-2.0 (`copiabile`), rev 370ff11. Nessun codice incollato; i riferimenti sono `file:riga` della fonte.

## Cosa fa
Strato "senza stile" per i grafici: scale (lineare, a bande, a punti, ordinale), forme (linea, area, barre, torta, arco,
linea radiale, pila, Sankey), assi, griglia, etichette, più il motore comune che trasforma un grafico in elemento
(`plot/mod.rs:107` trait `Plot`; `element.rs:30` `PlotElement`). I colori li passa sempre il chiamante (`mod.rs:1-6`);
la temporizzazione arriva da `PlotMotion` (`mod.rs:45`), a zero per default.
Ciò che Kosmos non ha, in ordine di valore:
1. **Apparizione condivisa con scope** (`appear.rs:32-70`, `:113-135`): progresso 0..1 con easing, `staggered(i, n, spread)`
   per marchi a scaglioni (l'ultimo finisce con l'animazione, spread limitato a 0,95, `appear.rs:68-78`). `PlotAppearScope`
   ricorda quali grafici hanno finito, così una riga di lista virtuale che torna in vista non ricomincia (`appear.rs:97-135`);
   si rigioca solo con una nuova "generazione".
2. **Cache dei tracciati** (`path_cache.rs:16-127`): la tessellazione (Catmull-Rom, tratteggi) si fa una volta per chiave di
   forma, a origine zero; chiave = hash dei punti proiettati + parametri (`ShapeKey`); slot per indice e coppie
   riempimento/tratto (`slot_pair`, `:94`).
3. **Hover con memoria e dissolvenza in uscita** (`hover.rs:150-205`): dopo che il cursore esce l'ultimo stato resta con
   progresso che scende a zero, poi viene scartato; `is_entering` segnala il primo fotogramma (`:221`) per non
   far scivolare l'indicatore da un punto vecchio.
4. **Scala a bande** con `max_band_width`, padding interno/esterno e conteggio bande > dominio (`scale/band.rs:11-90`).
5. **Sankey** (`shape/sankey.rs`, 1327 righe: layout iterativo, allineamenti, scale dei valori, percorso del nastro `:905`).
6. Tooltip come overlay restituito dal grafico (`mod.rs`, `tooltip` nel trait), `hover_progress` per dissolverlo (`hover.rs:208`).

## Stati
Apparizione in corso / completa (`PlotAppear::complete`, `appear.rs:40`); hover assente / entrante / presente / in uscita
(`TooltipState`, `PlotHover`: stato, progresso, `is_hovered`, `is_entering`, `hover.rs:19-90`); grafico non interattivo
(`interactive()` = false: nessuna hitbox, `element.rs`, dopo `prepaint`). Con movimento ridotto l'apparizione è saltata
(`appear.rs:36-38`, doc).

## API pubblica (nomi)
`PlotAppear::{complete, progress, is_appearing, staggered}`; `PlotAppearScope::new`; `PathCache::{get, is_warm}`;
`PathCaches::{for_paint, slot, slot_pair}`; `ShapeKey::{new, point, f32, finish}`; `PlotAxis` con `x, x_axis, x_label,
x_label_side, y, y_axis, y_label, y_label_side, stroke`; `AxisText::{new, font_size, align}`; `Grid::{x, y, stroke, dash_array}`;
`Text`/`PlotLabel`, `measure_text_width`, `truncate_text_to_width` (`label.rs:57,83`); `Plot` (metodi `paint, id,
accessibility_label, interactive, appear, appear_generation, tooltip_state, hover, tooltip`); `Bar` (`data, alignment, cross,
band_width, base, value, fill, label, corner_radii`); `Pie` (`value, start_angle, end_angle, pad_angle, arcs`);
`RadialLine` (`angle, radius, closed, fill, stroke, dot*`); `Sankey` (`node_width, node_padding, node_align, iterations,
value_scale, extent, size, topology, layout, layout_from`); `Curve::{Natural, Linear, StepAfter}` (`mod.rs`).

## Focus, tastiera, accessibilità
Nessuna tastiera né focus: il grafico è solo puntatore (hitbox `Normal`, `element.rs`, mouse e pressione lunga per touch).
Accessibilità minima: se `accessibility_label` c'è, il nodo ha ruolo immagine con quell'etichetta (`element.rs:57-66`).
Niente navigazione da tastiera tra i punti né descrizione dei dati. Kosmos è già più avanti (`Inspect` nei grafici, es.
`chart/bars.rs:21`); da riprendere solo l'idea "etichetta obbligatoria per ruolo immagine" se manca una guardia.

## Prestazioni
- Apparizione letta per marchio a ogni fotogramma: se finita, `progress()` non campiona la curva (`appear.rs:48-55`).
- Tracciati cache per chiave: evita ritessellazione a ogni scorrimento di lista (`path_cache.rs:5-15`); un `Path` finito
  non si sposta, quindi la cache vale solo a origine invariata (`:25-35`). Costo residuo: hash di tutti i punti a
  fotogramma (O(n)), clone del `Path`.
- Stato per grafico in stato elemento della finestra (`with_element_state`), non nel valore del grafico, ricreato a ogni render.
- Nessuna decimazione dei dati nella fonte (Kosmos ha `plot/decimate.rs`).

## Test
Test unitari inline: appear 4, scale 30 (band 9, point 12, linear 5, ordinal 4), forme ~17, sankey 13, griglia 5, path_cache 3,
hover 2. Nessun test di integrazione con GPUI o catture. Da portare insieme al codice quelli di `staggered`
(`appear.rs:556-577`) e di band/point.

## Metodologia
- Plot come valori semplici costruiti a ogni render; stato persistente in element state per id (`appear.rs`, `hover.rs:150`).
- Separazione base senza stile / strato con stile che proietta il tema nel movimento (`mod.rs:1-6`): coincide con i token di Kosmos.
- Chiave di cache come hash incrementale dei float in bit (`path_cache.rs:105-128`).
- Il Sankey dichiara come riferimento d3-sankey (`sankey.rs:1`): verificare la licenza di quel riferimento (BSD-3) prima di copiare.

## Come starebbe in Kosmos
Kosmos ha già i grafici (`kosmos::plot`: `Chart`, `BarChart`, `LineChart`, `AreaChart`, `Donut`, `RadarChart`, `BandChart`,
`CalendarHeatmap`, grafo in `chart/net`, `decimate_minmax`) e un'apparizione propria a clip orizzontale (`plot/chart/view.rs:70`).
Cosa manca e conviene portare, in un modulo nuovo `plot/appear.rs` (e `plot/path_cache.rs`) per non allungare `view.rs`:
- **Apparizione a scaglioni + scope**: durata/curva da `Motion` (nessuna durata scritta; `Motion` ridotto = finale, K-05); lo
  scope va montato dall'app sulle liste virtuali; id con generazione. Integrazione con `components/interact` solo per la
  presenza, non per il focus.
- **Cache tracciati**: dentro `plot/chart/paths.rs`, con chiave da punti e larghezza tratto; misura prima/dopo (regola D32) con
  `KOSMOS_FRAME_STATS`, perché Kosmos oggi non sembra riusare i `Path` (`grep` di PathCache: assente).
- **Sankey**: grafico nuovo (flusso fra categorie) per `chart/`, colori solo da `Palette`; nessun testo scritto, tutte le etichette
  da `Labels`; spaziatura da `Space`; nodi e nastri con angoli concentrici (`Shape::inner`).
- **Hover con memoria**: utile se `chart/shared.rs` oggi azzera il tooltip all'uscita; verificare prima dove vive la dissolvenza.
- **Scala a bande con `max_band_width`**: confrontare con `chart/bars_geom.rs` prima; probabilmente già coperto.
- Tastiera e a11y: aggiungere, non copiare (la fonte non li ha); percorso con frecce tra i punti e valore letto da `Labels`.

## Licenza e strada
Apache-2.0: **copia con attribuzione**. Serve: copyright dell'autore (intestazione dei file, da leggere in testa a ciascuno),
testo di `LICENSE-APACHE` della fonte, indicazione delle modifiche nei file portati, riga in `THIRD-PARTY.md` (nome, rev 370ff11,
licenza, file copiati). Nessun file `NOTICE` nella radice della fonte (verificato con `ls`): niente da riportare. Dipendenze interne da
riscrivere: `Spring`, `Transition`, `Easing`, `Presence`, `Theme::global(cx).plot` della fonte (`appear.rs`, `hover.rs`) vanno
sostituiti con `Motion`/`Kosmos::get(cx)`; `gpui` della fonte è `gpui-pre`, verificare la compatibilità con gpui-kit 0.11.
Ordine consigliato: 1) `appear` + scope (basso rischio, ~250 righe), 2) cache tracciati, 3) Sankey (grande, valutare come voce a sé),
4) il resto già coperto.
