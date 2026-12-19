# Scheda: component/table (TableRowCells e dintorni)

Fonte: `crates/component/src/table/` @370ff11, Apache-2.0, `copiabile`. Elemento mancante: `TableRowCells`
(`state.rs:192`).

## Cosa fa
`TableRowCells` disegna le celle visibili di una riga come un solo elemento foglia: costruisce solo le colonne
scorrevoli nel viewport e le sposta con `prepaint_at`, senza toccare gli stili di layout durante lo scroll
orizzontale (`state.rs:177-192`, `:223-278`). L'intervallo visibile lo calcola la prima riga del fotogramma e lo
riusano le altre (`VisibleBodyCols`, `state.rs:168-176`, `:2882-2895`); la funzione pura è `visible_scrollable_col_range`
(`state.rs:303`).

Confronto con Kosmos: `DataTable` di Kosmos (`crates/kosmos/src/data/table.rs:140-154`) avvolge `TableState` di
gpui-component 0.11, quindi ha già ordinamento, ridimensionamento, selezione di riga/colonna/cella, tastiera,
colonne mobili, `fit_column`, ruoli a11y (verificato nel sorgente 0.11: `state.rs` ha `cell_selectable`,
`col_movable`, `fit_column`, `aria_*`, `Role::Grid`). **Mancano in 0.11** (zero occorrenze), presenti nella fonte:
1. virtualizzazione orizzontale a elemento unico per riga (`TableRowCells`, `state.rs:192`);
2. righe congelate in cima, `frozen_rows` / `set_frozen_rows` (`state.rs:668-704`);
3. ordinamento multiplo con priorità, `multi_sort` e `perform_multi_sort` (`state.rs:594`, `delegate.rs:43`),
   con test che la priorità resti dopo lo spostamento colonne (`state.rs:3764`);
4. `scroll_to_row` / `scroll_to_col` differiti al primo layout (`state.rs:721-727`, test `:4591`);
5. selezione per modificatore, `select_on_modifier_click` (`state.rs:615`); `dump` / `dump_range` (`:1000-1011`).

## Stati
Selezione riga, colonna o cella (`state.rs:801-963`), clic destro su riga/cella (`:855-868`), colonna non
selezionabile saltata dalla tastiera (`:1308-1357`, test `:4741`), caricamento e vuoto (`delegate.rs:210-262`,
`loading.rs`), ordinamento per colonna (`column.rs:289`), colonna fissa sinistra/destra (`column.rs:252`).

## API pubblica
`TableRowCells` non è pubblico (struct privata). Builder di `TableState`: `col_movable`, `col_resizable`,
`sortable`, `multi_sort`, `row_selectable`, `col_selectable`, `cell_selectable`, `row_header`, `frozen_rows`,
`loop_selection` (`state.rs:565-668`). Su `Column`: `sortable`, `fixed_left`, `fixed_right`, `resizable`, `movable`,
`selectable`, `min_width`, `max_width` (`column.rs:110-235`). Su `DataTable`: `stripe`, `bordered`, `scroll_bounce`,
`accessibility_label`, `scrollbar_mode` (`data_table.rs:123-185`). Delegato: `load_more`, `has_more`,
`cell_label`, `row_label`, `group_headers` (`delegate.rs:88`, `:173-183`, `:243-262`).

## Focus, tastiera, accessibilità
Contesto di tasti con escape, frecce, home, end, pagina su/giù (`data_table.rs:20-28`); le azioni sono in `state.rs:1363-1670`.
Il passo di pagina deriva dall'altezza visibile (`state.rs:1170`). Ruolo `Grid` o `Table` secondo la modalità, conteggi
di righe e colonne (`data_table.rs:227-248`); celle `GridCell`/`Cell` con `aria_selected`, indice colonna e
`aria_active_descendant` solo col focus (`state.rs:2027-2054`). Le etichette si costruiscono solo se la tecnologia
assistiva è attiva (`state.rs:2044-2050`): copiare questo accorgimento. Ogni cella ha l'id `table_cell_id`
(`state.rs:37`), impacchettato riga/colonna senza allocazioni.

## Prestazioni
Elemento unico per riga: niente `VirtualList` annidata, nessuna prefix-sum per riga, un solo nodo foglia nel
layout, `SmallVec<[AnyElement; 32]>` per le celle (`state.rs:177-192`, `:230`). Dipende da GPUI Fast (cache di
layout, commento `state.rs:182-186`); il rilascio dell'entità prima del layout è necessario (`:236-239`).
`load_more` parte vicino alla fine con soglia (`state.rs:1920-1940`), `saturating_sub` contro l'overflow.

## Test
Nella fonte: `visible_scrollable_col_range` con vuoto, singola, scorsa, viewport zero (`state.rs:4392`);
righe congelate e scroll (`:3914`, `:4490`); colonna fissa (`:4561`); gruppi su bordo fisso (`:4851`);
`table_cell_id` senza collisioni (`:4367`); pagina su tabella vuota (`:4331`). Sono `TestAppContext`, portabili.

## Metodologia
Calcolo del layout orizzontale una volta per fotogramma e condiviso; elementi `Element` personalizzati al posto di
composizione per i percorsi caldi; funzioni pure estratte (`visible_scrollable_col_range`) per testare senza finestra;
accorgimenti a11y a costo zero se nessun client è connesso.

## Come starebbe in Kosmos
Nessun token nuovo: `TableRowCells` non ha stile proprio, vive dentro `TableState`. Non è portabile da solo: dipende
da ~15 campi di `TableState` (`col_origins`, `col_groups`, `visible_body_cols`). Portarlo significa portare
`state.rs` (4960 righe, 3331 in 0.11), non un componente: fuori misura. Meglio:
- aggiornare gpui-kit oltre 0.11 quando esce una versione con queste modifiche (voce di bump, non di copia);
  `DataTable` (`data/table.rs:154`) abiliterebbe con i builder `multi_sort`, `frozen_rows`; il vincolo
  «gpui-kit esatto» di `Cargo.toml:12-13` resta;
- l'ordinamento multiplo nel `sort` di Kosmos (`data/sort.rs`) con la priorità, via `Space`/`Palette` per l'indicatore;
- testi di righe congelate e caricamento in `Labels`, mai nel componente; focus e anello solo da `components/interact`.
Utile solo con tabelle larghe (>30 colonne): da misurare con `KOSMOS_FRAME_STATS` prima di muoversi (non misurato).

## Licenza e strada
Apache-2.0: copia con attribuzione possibile, ma sconsigliata per `TableRowCells` (accoppiamento). Se si porta
un frammento (`visible_scrollable_col_range`, `state.rs:303-340`, funzione pura, testabile): intestazione di
copyright «Copyright 2024 - 2026 Longbridge» (`LICENSE-APACHE` della fonte, riga 1; nessun `NOTICE` nel
repository), testo Apache nel file, riga in `THIRD-PARTY.md` con url e rev, nota delle modifiche. Strada
consigliata: **già coperto in parte** (0.11) + bump upstream per il resto.
