# Metodologie: gpui-kit-component

Pattern trasversali osservati nella fonte (gpui-kit rev 370ff117f755, Apache-2.0, `copiabile`; percorsi relativi alla
radice della fonte). Per ognuno: dove si vede, e se Kosmos lo fa già. Sono idee di metodo: copiarne il codice segue le
regole di attribuzione di `PROPOSTE.md`.

## 1. Parti senza stile, stile dal livello sopra

`crates/base` dà comportamento, stato, focus e accessibilità; l'aspetto lo mette `crates/component` o l'app. Si vede in
`crates/base/src/accordion.rs:17-361` (cinque parti `RenderOnce`, nessun colore), `crates/base/src/popover.rs:34-38`
(aspetto, posizione e animazione lasciati all'app), `crates/base/src/plot/mod.rs:1-6` (colori sempre dal chiamante,
temporizzazione da `PlotMotion`, zero di default), `crates/base/src/dock/dock_area.rs` (`DockAreaRenderer`, tutti i
metodi opzionali; senza renderer il dock disegna solo i pannelli). In Kosmos coincide con la regola «solo token»: un
tipo di gpui-base si usa passandogli lo stile dai token (come fa `components/markdown.rs:81` con `TextViewStyle`), mai
coi suoi default.

## 2. Stato controllato e stato separato dalla vista

Il trigger chiede il valore opposto e non muta nulla (`crates/base/src/accordion.rs:346, 354`); `PopoverState` è
un'entità e `Popover` un `RenderOnce` (`crates/base/src/popover.rs:39-49, 238`), con `open` che si sincronizza a ogni
render (`:389-391`). Lo stato di grafici e liste vive nello stato dell'elemento per id, non nel valore ricreato a ogni
render (`crates/base/src/plot/appear.rs:97-135`, `crates/base/src/plot/hover.rs:150`). Kosmos fa già così in `Popover`
(`panels/popover.rs`) e nelle animazioni (`eased_level`, `components/collapse.rs:45-47`).

## 3. Operazioni differite al prepaint

`scroll_to_item` e `scroll_to_bottom` si registrano e si applicano al prepaint successivo, così valgono anche se gli
elementi arrivano prima del disegno (`crates/base/src/virtual_list.rs`, test di `scroll_to_bottom`); `scroll_to_row` della
tabella fa lo stesso al primo layout (`crates/component/src/table/state.rs:721-727`). Lo spostamento del focus di un
popover aperto da fuori va dopo il fotogramma con `window.defer` (`crates/base/src/popover.rs:167-178`), per non
riscrivere l'albero di accessibilità a metà prepaint. In Kosmos: da adottare nelle voci 06 e 11 di `PROPOSTE.md`.

## 4. Calcolo una volta per fotogramma, condiviso

L'intervallo di colonne visibili lo calcola la prima riga del fotogramma e lo riusano le altre
(`crates/component/src/table/state.rs:168-192, 2882-2895`); le somme prefisse delle misure di una lista virtuale si
ricalcolano solo se cambiano misure, asse, spazio o scala e passano fra fotogrammi come `Rc<[Pixels]>`
(`crates/base/src/virtual_list.rs`, scheda base-virtual-list-a11y §1); la tessellazione dei tracciati si fa una volta per
chiave di forma (`crates/base/src/plot/path_cache.rs:16-127`). Ogni adozione in Kosmos va con la misura prima/dopo
(D32, `KOSMOS_FRAME_STATS`).

## 5. Funzioni pure estratte per i test senza finestra

`visible_scrollable_col_range` (`crates/component/src/table/state.rs:303`), l'algebra del layout del dock
(`crates/base/src/dock/layout/normalize.rs:19-60`, `layout/edit.rs:48-110`, idempotenza con un tetto di passate a
`normalize.rs:10`), `staggered` dell'apparizione (`crates/base/src/plot/appear.rs:68-78`). Kosmos lo fa già con
`fuzzy.rs` e `data/sort.rs`; vale come regola per le voci nuove con logica di selezione o geometria.

## 6. Accessibilità a costo zero senza tecnologia assistiva, e testata sul nodo

Le etichette di cella e il testo per l'albero si costruiscono solo se un client è attivo (`window.is_a11y_active()`:
`crates/component/src/table/state.rs:2044-2050`, `crates/base/src/input/a11y_text.rs:52`), e il multiriga lungo espone
solo un estratto di 4 KiB attorno al caret (`a11y_text.rs:29`). I test leggono `write_a11y_info` su un nodo AccessKit
senza finestra visibile (`crates/base/src/accordion.rs:373-418`; `crates/component/src/live_region.rs`, modulo `tests`).
In Kosmos l'albero si controlla con `kosmos::inspect` e `scripts/albero.py`: il test sul nodo AccessKit è un livello in più,
utile per ruoli che l'ispettore non vede (live, livello di titolo).

## 7. Proprietà di chi possiede un flag globale

`reduce_motion` distingue sistema, app e chiamata diretta e non sovrascrive la scelta dell'app
(`crates/base/src/reduce_motion.rs:82-93`); Kosmos ha la stessa distinzione in `SystemOptions` (`system.rs:12-19`) ma
scrive il flag da sé dopo gpui-base: due scrittori (voce 02).

## 8. Registro debole per overlay annidati e trappole

Le trappole di focus tengono maniglie deboli per id, ripulite a ogni registrazione, e la più interna vince
(`crates/base/src/focus_trap.rs:55-100`); i popover annidati si riconoscono con un registro di contesti differiti e il
controllo «ce n'è uno più recente?» prima di chiudere per clic fuori (`crates/base/src/popover.rs:79-97, 446-468`). Kosmos
usa già la trappola di gpui-base; il registro dei popover è la voce 07.

## 9. Facciata stabile sopra un motore riorganizzabile

`crates/base/src/input/README.md:6-20`: tre facciate (una riga, multiriga, editor) sopra un motore che non esce dal crate
(`InputBaseState` `pub(crate)`); le capacità passano come valore immutabile (`InputContextMenuCapabilities`,
`crates/base/src/input/base/mod.rs:25-80`) invece che come flag sparsi. Kosmos fa lo stesso con `Field` sopra
`InputState` (`components/field.rs:20`).

## 10. Commenti sul perché dell'ordine degli eventi e test per ogni regressione

Gara chiusura contro riapertura («open» è ciò che è stato disegnato, `crates/base/src/popover.rs:421`), correzione
dell'ultimo glifo della riga (`crates/base/src/text/caret.rs:44-52`), nomi su disco come contratto separato dai tipi
(`crates/base/src/dock/state_convert.rs:6-9`). Ogni caso ha un `gpui::test` col nome del comportamento: sono
riutilizzabili come elenco di casi nelle voci di Kosmos.
