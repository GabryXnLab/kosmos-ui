# PIANO-SCALA — P-15 e P-17 con la scala a base fissa (decisione B del 2026-11-24)

Scritto da un pianificatore (fable) il 2026-11-24 sul checkout 1cac281; base «prima» delle tavole: **1cac281** (baseline di main a 0).
Scostamento dall'originale: niente ramo d'integrazione separato; i lotti si fondono in `main` (i tag delle app non si muovono fino a P-18,
che aspetta l'OK visivo del proprietario sulle tavole prima/dopo). Le baseline aggiornate in `main` sono provvisorie fino a quell'OK.

# Piano P-15 / P-17: scala a base fissa (opzione B)

Radice dei percorsi: `~/repos/kosmos/crates/kosmos/` (abbreviata `K/`). Nessun cargo eseguito: i numeri vengono da letture e conteggi con la logica di `scripts/kpi.py` sul checkout `main` 1cac281.

## 0. Evidenze nuove che cambiano il lavoro

1. **La guardia e il KPI non contano le stesse righe.** `K/tests/style_guard.rs:116` si ferma al primo `#[cfg(test)]` qualunque; `scripts/kpi.py:71` solo se segue un `mod`. `K/src/components/tag_field.rs:63` ha un `#[cfg(test)]` su una funzione: i suoi 14 siti (9 utility `.gap_1()`, `.pl_2p5()`… alle righe 148-203, più 5 `px(N)`) sono nel KPI ma non nel cricchetto.
2. **Altre due differenze di perimetro.** `K/src/components/tree/tests_view.rs` è un modulo di test (`tree/mod.rs:23-24`) ma il nome non è riconosciuto: 6 siti falsi (240/400). `instruments/` è nella guardia (`style_guard.rs:74`) ma non nel KPI: 4 siti in più. Perimetro onesto: 245 − 6 + 4 = **243 siti**.
3. **Il KPI a 0 è aggirabile.** In quelle cartelle esistono già 89 `const NOME: f32|Pixels` che il KPI non vede (es. `modules/timeline/view.rs:10-27`), più forme come `px([14., 16., 20., 26.][i])` (`components/icon_tile.rs:47`). Trasformare `px(22.)` in `const H: f32 = 22.` azzera il numero senza cambiare nulla: serve una regola (§1.4).
4. **La compatta su base fissa riproduce il Mono di oggi.** La tabella di `Space::compact` (`tokens/space.rs:33`) a base 16 dà da `s3` in su valori entro ±2 px dal Mono attuale (§1.1). Rende derivazioni esatte in entrambi i preset 6 campi di `Controls`: `table_pad_x`, `table_gap`, `field_pad_x`, `segmented_item_pad_x` (12/10 = `s3`), `dialog_gap` (16/14 = `s4`), `toast_gap` (`gap_3`/10 = `s3`).
5. **Il mockup approvato è in px interi.** `docs/anteprima.html` usa gap 10, 8, 12, 6, 14, 16 px (20, 18, 14, 13, 4, 3 occorrenze). Oggi Athena rende `s2` = 7,25 e `s3` = 10,875.
6. **Problema concreto di B (non blocca).** Le app non leggono `Space` (0 usi) e hanno 634 utility rem (`.gap_2()` ecc.) in 135 file fra Athena e Riftgate. Dopo il bump le loro viste restano sulla griglia 14,5/13 e i componenti Kosmos su quella da 4 px. Anche l'interno dei widget gpui-component resta rem (`theme.rs:170`: `t.font_size = shape.text`). Scarti ≤ 1,5 px per gap; si chiude con l'adozione (catene → primitive), non qui.
7. **Gli autopiloti delle app lavorano su alpha.3.** Alpha.4 sposta i pixel di tutte le loro schermate: AD-05 va fatto dopo il bump.

## 1. Forma della scala: mista

### 1.1 `Space` a base fissa, densità per preset

`Space::comfortable()` e `Space::compact()` senza argomento, griglia di 4 px (`s1` = 4 px in ogni tema). Athena comoda, **Mono compatta**. `Theme::scaled(k)` (`text_scale.rs:27-30`) continua a moltiplicarla: «fissa» vuol dire non legata a `body.size`.

| passo | Athena oggi → dopo | Mono oggi → dopo (compatta) |
|---|---|---|
| s0_5 / s1 / s1_5 | 1,8 / 3,6 / 5,4 → 2 / 4 / 6 | 1,6 / 3,25 / 4,9 → 2 / 4 / 6 |
| s2 / s2_5 | 7,25 / 9,1 → 8 / 10 | 6,5 / 8,1 → 8 / 10 |
| s3 / s3_5 / s4 | 10,9 / 12,7 / 14,5 → 12 / 14 / 16 | 9,75 / 11,4 / 13 → 10 / 12 / 14 |
| s5 / s6 / s8 | 18,1 / 21,75 / 29 → 20 / 24 / 32 | 16,25 / 19,5 / 26 → 16 / 20 / 24 |
| s10 / s12 | 36,25 / 43,5 → 40 / 48 | 32,5 / 39 → 32 / 40 |

Perché non «passi fixed accanto ai relativi»:
- Due scale con gli stessi nomi (`sp.s3` = 10,9 e un fisso `s3` = 12) sono una manopola in più per Sonnet/DeepSeek.
- Un token chiamato come il suo pixel è `px(8.)` scritto diversamente.
- Athena ha già i `Controls` sulla griglia da 4 (8, 12, 16, 20: `presets/athena.rs:156-234`); a restare fuori sono solo i 476 `sp.sN`.

Costo: cambiano tutte le 264 baseline. Athena +10 % su ogni gap; Mono +0,4…1,9 px sui passi piccoli, ±2 px sui grandi.

**Decisione che serve dal proprietario.** `docs/f1/CONTRATTI.md:41-44` riserva a lui la compatta a Mono. Il piano la applica; le tavole finali mostrano 3 pagine Mono anche in comoda (`KOSMOS_DENSITY=comoda`, valore nuovo in `examples/vetrina/main.rs:74`) per il confronto. Se sceglie comoda, i 6 campi del punto 0.4 restano in `Controls` come passi diversi per preset.

### 1.2 Sei token semantici in `Shape`

Solo per misure che non devono seguire la densità. Li aggiunge il lotto 0 e nessun altro.

| token | Athena / Mono | assorbe |
|---|---|---|
| `hairline` | 1 / 1 | filetti, top highlight, `px(1.)` (13 siti) |
| `stroke` | 2 / 2 | indicatori, linea «adesso», maniglie, `px(1.5)`, `px(2.)` |
| `bar` | 3 / 3 | bordi d'accento, grip, `px(2.5)`, `px(3.)` |
| `icon_xs` | 12 / 12 | chevron, glifi dentro chip |
| `icon_sm` | 14 / 14 | icone accanto a testo `small` |
| `control_h_xs` | 24 / 22 | chip, mini-bottoni, celle giorno |

- `icon` esistente (18/16) resta la misura di default: l'icona da 16 perde il `.size(..)`.
- `text_scale.rs`: `icon_xs`, `icon_sm`, `control_h_xs` scalano con `k`; i tre spessori no.
- `dev_tokens.rs:29` (`size_slots`): aggiungere i sei.

### 1.3 Larghezze di layout oltre 48 px

Nell'ordine:
1. Token di `Shape` con lo stesso significato: `bp_*`, `rail_w`, `inspector_w`, `card_min_w`.
2. Altezza di riga derivata (`row_h + sp.sN`).
3. Altrimenti `const NOME_W: Pixels = px(N.);` in testa al file, con `///`, valore invariato. È il precedente del codice: `LEFT_W`, `PREVIEW_W`, `PANEL_DEFAULT`.

### 1.4 Regole esatte per `scripts/kpi.py` e per la guardia (lotto 0)

- **Test**: `is_test_file` (`kpi.py:57`) aggiunge `name.startswith("tests_")`. Stessa regola in `style_guard.rs:158`.
- **`#[cfg(test)]`**: `style_guard.rs:116` adotta la regola di `kpi.py:71` (chiude solo se la riga dopo è un `mod`). Compare `("components/tag_field.rs", 9, 5)` nel cricchetto.
- **Cartelle**: `kpi.py:149` aggiunge `"instruments"`.
- **Costante di layout**: non si conta il `px(N)` su una riga che combacia con `^\s*(?:pub(?:\([a-z]+\))? )?const [A-Z][A-Z0-9_]*: Pixels = px\((\d+)\.?\);` e ha N > 48. Sotto 48 si conta.
- **Anti-aggiramento**: terza colonna del cricchetto (`tests/style_guard/ratchet.rs`) con il numero di `const NOME: f32|Pixels` per file. Sale solo con un commento di motivo sulla riga. A fine lavoro le prime due colonne sono 0 ovunque.
- **Offset ottici e tolleranze**:
  - `px(0.01)` è solo nei test, già escluso.
  - `px(0.5)` di `modules/tour/view.rs:115` diventa `s.hairline / 2.`.
  - Gli offset ottici si calcolano dai token (centratura = `(line_height − lato) / 2.`). Dove resta 1-2 px si usa `s.hairline` / `s.stroke`.
- Aggiornare la docstring di `kpi.py:27-30`; rimisurare la base con la definizione nuova e scrivere le due cifre in `docs/MISURE.md` (regola di CONTRATTI riga 28).

## 2. Tabella di mappatura (prima riga che combacia)

| # | contesto | regola |
|---|---|---|
| 1 | testo: `type_style(ty.x, Some(px(N)))` | 10,5-11,5 → `Some(ty.eyebrow.size)`; 12-13 → `None`; 14-14,5 → `Some(ty.body.size)`; 19-20 → `ty.heading` |
| 2 | spessore: `.w/.h(px(≤3))` di un filetto, `.border(px)`, `spread_radius` | 1 → `hairline`; 1,5 e 2 → `stroke`; 2,5 e 3 → `bar`; spread 4 → `sp.s1`; `px(-1.)` → `-s.hairline` |
| 3 | lato d'icona: `icon(..).size(px(N))`, `IconButton::side` | 12 → `icon_xs`; 13-14 → `icon_sm`; 15-16 → togliere `.size` (default `s.icon`: Athena +2/+3, Mono 0/+1); 20-21 → `s.icon + sp.s0_5` |
| 4 | altezza o lato di controllo o riga | 22-26 → `control_h_xs`; 28-32 → `control_h_sm`; 34-38 → `control_h`; 40 → `s.row_h - sp.s1`; 44 → `row_h` (riga) o `control_h_lg` (controllo); 50-52 → `row_h + sp.s2`; 56 → `row_h + sp.s3`; 60 → `row_h + sp.s4` |
| 5 | raggio: `.rounded(px(N))`, primo argomento di `Control::build` (`interact/mod.rs:198`) | 2-3 → `sp.s0_5`; 5-6 → `s.tile_radius[0]`; il `build` prende lo stesso raggio dell'elemento che disegna |
| 6 | N > 48 | 760 → `s.bp_lg`; 230-248 (minimo dei menu) → `s.rail_w`; 96 → `sp.s12 * 2.`; il resto → const nominata (§1.3) |
| 7 | tutto il resto ≤ 48 (gap, padding, inset `top/left/right/bottom`, lati di pallini e campioni) | passo di `Space` uguale; fuori griglia → il più vicino; a pari distanza → quello **inferiore** (3→2, 5→4, 9→8, 11→10, 13→12, 18→16, 22→20) |

Eccezioni scritte alla riga 7:
- Pallini da 6-8 px → `sp.s2`: `badge.rs:122,192`, `nav.rs:87`.
- Marcatori da 12 → `s.icon_xs`: `object_list/row.rs:200-202`.
- Campione 16×11 → `sp.s4` × `sp.s3`: `calendar/filters.rs:63`.
- Offset di mezzo pallino → `-(lato / 2.)`: `calendar/week.rs:226`.
- `top(px(-7.))` dello slider → `(traccia − pollice) / 2.`: `slider.rs:63`.

Additivi: `s.icon + px(8.)` → `s.icon + sp.s2` (`workbench/steps.rs:43`, `panels/tabs.rs:64`, `checkbox.rs:91`, `shell.rs:217,226,234`, `floating.rs:97`).

Spaziature con costante (i 21 siti a cricchetto):
- `STAT_GAP` 22 → `sp.s6` (`stat.rs:57`)
- `gap = 6.` → `sp.s1_5` (`breadcrumb.rs:110`)
- `6. + INDENT*l` → `sp.s1_5 + sp.s3_5 * l` (`tree/render.rs:234`)
- `logic::GAP` 8 → `sp.s2`, passato a `logic` come `f32::from(sp.s2)` (`tool_bar/render.rs:43`)
- `OPTICAL_TOP` → `s.hairline`, `OPTICAL_UP` → `s.stroke` (`object_list/row.rs:15-16`, `tool_bar/render.rs:14`)
- `THUMB_INSET` → `(c.switch_h − pollice) / 2.` (`switch.rs:63`)
- `DOCK_MARGIN` 12 → `sp.s3`, `GAP` 10 → `sp.s2_5` (`canvas_workspace/mod.rs:24,29`)
- `GAP` 6 → `sp.s1_5`, `HAIRLINE_GAP` → `s.hairline` (`symbol_keyboard/view.rs:15,17`)
- `dot_top − 8/9` → `sp.s4 − sp.s2` (`timeline/view.rs:166`); `PAD_PLAIN` 9 → `sp.s2`; `NOW_BLEED` 10 → `sp.s2_5`
- `STAR_CLEAR` 34 → `s.control_h_sm + sp.s1` (`tool_grid/cards.rs:83`)
- `GAP`/`GAP*1.5` → `sp.s3` / `sp.s5` (`timeline/week.rs:59`)
- `pad_x` 3/6 → `sp.s1` / `sp.s1_5` (`calendar/geom.rs:103`, `calendar/week.rs:346`)

Divieti per gli implementatori:
- nessuna `const` o `let` numerica nuova per valori ≤ 48;
- nessun `px(` con array o aritmetica di letterali;
- nessun token nuovo. Se manca, si usa il più vicino e si scrive «token mancante» nel rapporto.

## 3. P-15: `Controls` da 103 a circa 31 campi, 0 bool

Tetto 62: restano circa 30 posti per i campi contesi. File: `tokens/controls.rs`, `presets/athena.rs:137-235`, `presets/mono.rs:133-235`, `text_scale.rs:34-55` più la lista `FIXED` alla riga 63.

### Restano (31)

- Invariati: `strong_weight`, `note_ink`, `edge`, `outline`, `inset_bg`, `hover`, `switch_h`, `progress_h`, `field_radius`, `kbd_bg`, `focus_ring_w` (lo alza `presets/high_contrast.rs:57`), `min_target`, `button_pad_x`, `icon_button_radius`, `pill_radius`, `state_tile_radius`, `error_icon`, `dot_halo`, `table_outer_pad_x`, `confirm_consequences`.
- `card_pad` diventa `Pixels`: Athena `sp.s5` (20), Mono `sp.s2_5` (10).
- Dieci enum di variante:

| enum nuovo | sostituisce | la variante decide |
|---|---|---|
| `danger: DangerStyle {Filled, Outline}` | `danger_filled` (`button.rs:146,156`) | |
| `progress_fill: ProgressFill {Accent, Fg}` | `progress_fill_fg` (`progress.rs:72`) | |
| `segmented: SegmentedStyle {Raised, Primary}` | `segmented_selected_primary`, `segmented_item_h` | altezza: `control_h_sm` / `control_h_xs` (`segmented.rs:50-134`) |
| `error: ErrorStyle {Tinted, Boxed}` | `error_tile_tinted` + `error_detail_boxed` (`states.rs:127,133`) | |
| `menu_ink: Ink` | `menu_text_fg2` (`menu_entries.rs:128`) | |
| `toast: ToastStyle {Glyph, Dot}` | `toast_dot`, `toast_pad`, `toast_text_gap`, `toast_dot_pt` | pad `s3` / `s4`; gap del testo `s1` / zero; discesa del Dot calcolata (`toast.rs:147-191`) |
| `metric: MetricStyle {Tile, Compact}` | `metric_value_mono` + `metric_compact`, `metric_value_text` | valore `display` in mono / `heading` (19 px esatto in Mono) (`plot/metric.rs:214-259`) |
| `page_header: PageHeaderStyle {Inline, Wrapping}` | `page_header_wrap`, `_title_min_w`, `_pad`, `page_subtitle_text` | Wrapping: minimo `card_min_w`, pad (`page_pad`, `s5`, `s4`), sottotitolo `small` (`page_header.rs:67-100`, `page.rs:134,139`) |
| `table_sort: SortCycle {ThreeState, TwoState}` | `table_sort_two_state` (`data/rows.rs:152`) | |
| `list_row: ListRowStyle {Card, Ledger}` | `list_row_divider` + `_plain_text`, `_radius`, `_title_gap`, `_min_h` | Ledger: filetto, raggio 0, gap 0, testo ereditato, `row_h − s1` (`list_row.rs:169-284`) |

### Spariscono verso `Space` / `Shape` / `TypeScale`

Scarto in px Athena / Mono.

- **Esatti in entrambi**: `table_pad_x`, `table_gap`, `field_pad_x`, `segmented_item_pad_x` → `sp.s3`; `dialog_gap` → `sp.s4`; `toast_gap` → `sp.s3`; `dialog_actions_gap`, `labeled_gap` → `sp.s2` / `sp.s1_5`; `kbd_pad_y` → `sp.s0_5`; `focus_ring_gap` → `s.stroke`; `table_header_h` → `control_h_sm + sp.s1_5` (36/32); `switch_thumb` → `switch_h − 2·s.bar` (16/14).
- **Entro 2 px**:

| campo | diventa | scarto |
|---|---|---|
| `switch_w` | `switch_h + sp.s3_5` | 0 / −2 |
| `kbd_pad_x`, `button_gap`, `status_gap` | `sp.s1_5`, `sp.s2`, `sp.s2` | 0 / +1 |
| `kbd_radius`, `skeleton_radius` | `s.r_xs` | 0 / +1 |
| `segmented_pad` | `sp.s1` | 0 / +1 |
| `state_gap`, `menu_gap`, `metric_gap` | `sp.s2`, `sp.s2`, `sp.s1` | 0 / −2 |
| `dialog_pad` | `sp.s5` | 0 / −2 |
| `page_header_gap` | `sp.s4` | 0 / +2 |
| `button_wrap_pad_y` | `sp.s2` | 0 / +2 |
| `metric_pad` | `sp.s3` | +1 / −2 |
| `metric_unit_gap` | `sp.s1` | 0 / +2 |
| `list_row_pad` | (`sp.s3`, `sp.s2`) | Mono (12,6) → (10,8) |
| `list_row_gap` | `sp.s3` | Mono 11 → 10 |
| `textarea_pad` | (`sp.s3`, `sp.s2`) | Mono y 6 → 8 |
| `tour_pad_overlay` / `tour_pad_inline` | `page_pad` / `r_xl` | Mono +2 / +4 |
| `dialog_actions_pt` | zero | Mono −4 |

- **Testo sui ruoli**: `caption_text`, `compact_text`, `status_text`, `menu_shortcut_text` → `small`; `kbd_text`, `table_head_text` → `eyebrow`; `state_title_text` → `body`; `page_title_text` → `display` (Mono 20 → 22).
- **Derivati da altro**: `skeleton_animated` → `!motion.shimmer.is_zero()`, con Mono a `shimmer: Duration::ZERO` (`states.rs:226-229` è l'unico uso). `palette_top` → `sp.s12 * 2.`. `state_tile`, `state_icon` → le regole già scritte per `None`.

### Contesi

Regola: se la tavola Mono peggiora, il campo resta e conta nel tetto; il motivo va nel rapporto.

| campo | proposta | scarto |
|---|---|---|
| `button_text_inherit` | sempre `type_style` (`button.rs:184`) | Mono |
| `button_border_always` | sempre bordo (`button.rs:181`) | Mono +2 px di larghezza |
| `icon_button_size` | `control_h` | Mono 28 → 30 |
| `pill_h` | `control_h_xs` | Mono 20 → 22; Athena da verificare sulla tavola |
| `pill_pad_x` | `sp.s2` | −2 / +1 |
| `field_clear_size` | `control_h_xs` | Athena 38 → 24: la «x» si sposta |
| `dialog_w` | `s.bp_sm` | 418 → 400 / 440 → 400 |
| `toast_w` | `s.inspector_w` | 342 → 340 / 340 → 320 |
| `menu_min_w`, `empty_detail_max_w` | regola del `None` | Mono 230 → 212, 340 → 424 |
| `state_pad_y` | `sp.s6` | Mono 32 → 20 |
| `eyebrow_text` | ruolo `eyebrow` | Athena 13 → 11,5 su ogni occhiello; in alternativa campo `eyebrow_role: TypeRole` |
| `status_unknown_fg2` | via: l'ignoto è `fg3` per regola di CLAUDE.md | se il test di contrasto di `presets/tests.rs` lo nega, diventa `status_unknown_ink: Ink` |

Prova: righe `pub` di `struct Controls` < 63 e 0 `bool`, scritte in `docs/MISURE.md` §P-15. Poi `python3 scripts/catalogo.py` e CHANGELOG, perché l'API pubblica cambia.

## 4. Lotti (6)

Ramo d'integrazione `f1-scala` da `main`. **L0 si fonde prima che partano gli altri**; L1…L5 in worktree paralleli (`scripts/agent/worktree.sh`) dal ramo dopo L0.

| lotto | esecutore | file | siti |
|---|---|---|---|
| **L0 fondamenta** | opus, da solo | `tokens/space.rs`, `tokens/shape.rs`, i due preset (solo `space:` e i 6 campi di `Shape`), `dev_tokens.rs`, `text_scale.rs` (Shape), `examples/vetrina/main.rs:74-75`, `examples/galleria.rs:53`, `overlays/dialog_card.rs:92` (`rems(0.5)` → `sp.s2`), `scripts/kpi.py`, `tests/style_guard.rs`, `ratchet.rs`, CONTRATTI §C1, `docs/CATALOGO.md:53-54`, catalogo rigenerato | 0 |
| **L1 = P-15** | opus | `tokens/controls.rs`, blocco `controls:` dei preset, `text_scale.rs` (Controls), tutti i lettori dei campi tolti, e KPI a 0 in: `badge`, `states`, `switch`, `labeled_field`, `field`, `progress`, `range_bar`, `card`, `tag_field`, `output_list`, `object_list/list.rs`, `data/rows.rs`, `overlays/dialog.rs` | 45 |
| **L2** | sonnet | `components/object_list/row.rs` (34), `components/tool_bar/` (8) | 42 |
| **L3** | sonnet | `components/tree/` (15), `components/symbol_keyboard/` (13), `action_tiles`, `callout`, `chat_message`, `check_list`, `checkbox`, `date_tile`, `field_info`, `legend_chip`, `nav`, `overlay_card`, `preview_card`, `qr_code`, `slider`, `breadcrumb`, `stat` (28) | 56 |
| **L4** | sonnet; opus per `calendar/week.rs` e `timeline/view.rs` (geometria calcolata) | `modules/calendar/` (32), `modules/timeline/` (15) | 47 |
| **L5** | sonnet | `modules/tool_grid/` (17), `shell`, `three_pane*`, `grid`, `canvas_workspace`, `workbench`, `tour` (20), `panels/` (6), `data/mod.rs` e `data/variables.rs` (6), `instruments/` (4) | 53 |

**Criterio di fine di L0**
- `Space` fissa, Mono compatta, i 6 token di `Shape`.
- Il test `comfortable_matches_gpui_utilities` (`space.rs:91`) sostituito da «`s1` = 4 px in ogni preset; compatta ≤ comoda».
- Guardia e KPI allineati (§1.4).
- I test di integrazione con asserzioni geometriche corretti: circa 148 righe in 31 file di `K/tests/`.
- `verify.sh --full` verde.
- Regressione completa letta a campione e baseline provvisoria committata sul ramo (§5).

**Criterio di fine di L1…L5**
- Le righe dei propri file tolte da `ratchet.rs` (colonne 1-2 a zero).
- `scripts/agent/verify.sh` verde.
- `scripts/regressione.sh --pagine <le proprie>` con ogni tavola letta.
- Rapporto: pagina → causa, token mancanti, campi contesi tenuti.
- Nessun `--aggiorna` e nessun file sotto `docs/baseline` nei lotti.

**Conflitti**
- Token: solo L0 tocca `Space` e `Shape`, solo L1 tocca `Controls`. L2…L5 non aggiungono letture di `controls.*`.
- Campi letti da L2/L4/L5 che L1 non toglie: `edge`, `outline`, `hover`, `min_target`, `button_pad_x` (`object_list/row.rs:352,358`, `tool_bar/render.rs:87`, `timeline/view.rs:211`, `calendar/mini.rs:142`).
- `ratchet.rs`: unico file comune. L0 lo riordina in blocchi per lotto separati da tre righe di commento; in caso di conflitto valgono entrambe le cancellazioni.
- Catalogo (`docs/catalogo/`, `llms.txt`): lo rigenerano solo L0 e L1.
- Ordine di fusione: L0, L1, poi L2…L5 in qualunque ordine. Regressione completa dell'integratore dopo ogni fusione.

## 5. Collaudo e tavole per il proprietario

1. **Prima**: `docs/baseline` su `main` (264 PNG, regressione a 0 in `handoff/f1-fondamenta/collaudo-p17.md`). Non serve ricatturare.
2. **Attenzione a `regressione.sh:31`**: fa `rm -rf "$out"`. Ogni corsa da conservare usa `KOSMOS_REGRESSIONE_OUT=$HOME/kosmos-scala/<passo>`.
3. **Dopo L0**: regressione completa (attesa: 264 cambiate). Read di almeno 12 tavole: `00-base`, `13-campi`, `01-dati`, `08-dashboard` nei tre temi a 1280. Si cercano testo troncato o andato a capo, sovrapposizioni, barre che traboccano. Poi `--aggiorna` **sul ramo**, come baseline provvisoria.
4. **Dopo ogni fusione**: regressione completa. Le pagine cambiate devono stare nell'elenco dichiarato dal lotto; soglia 0,005 % sulle altre. Read delle tavole, poi `--aggiorna` provvisorio.
5. **Tavole finali prima/dopo**, nel worktree del ramo:
   - `git restore --source=main --worktree -- docs/baseline`
   - `KOSMOS_REGRESSIONE_OUT=$HOME/kosmos-scala/finale scripts/regressione.sh`
   - `git restore -- docs/baseline`
   
   Le tavole sono in `…/finale/tavole` (prima | dopo | differenze).
6. **Cosa guarda il proprietario** (elenco da scrivere in PROSSIMO.md): per athena-scuro-1280 e mono-1280 le pagine `00-base`, `01-dati`, `02-overlay`, `08-dashboard`, `09-launcher`, `10-calendario`, `13-campi`, `18-oggetti`, `21-albero`, `22-elementi`, `35-tastiera`, `38-stati`. Più 4 pagine a 760 (`00`, `03-navigazione`, `08`, `18`) e 3 pagine Mono in comoda.
7. **Dove cambia di più**:
   - Mono ovunque (passi piccoli +23 %).
   - Mono su `00-base` (bottoni, pill, segmented), `02-overlay` (dialog, toast, menu), `01-dati` (testate), `08-dashboard` (tile), `38-stati`.
   - Athena su `18-oggetti` (testi 11 → 11,5, chip 22 → 24), `04-barra-strumenti` e `09-launcher` (icone 16 → 18), `21-albero`, `10-calendario`, e su ogni pagina lunga per deriva verticale.
8. **Altri controlli**:
   - `scripts/albero.py`: `control_h_xs` = 22 in Mono è sotto `min_target` 24.
   - `kpi.py --stampa`: px 0.
   - Facoltativo, costoso sulla macchina condivisa: una tavola `fedelta.py docs/anteprima.html#oggi` prima e dopo con `collega.sh`, per dire se Athena si avvicina al mockup.
9. Dopo l'OK: `--aggiorna` definitivo, fusione in `main`, P-17 e poi P-18.

## 6. Rischi e fuori scope

**Rischi**
- L0 rompe test con posizioni in pixel: è il lotto più delicato.
- Testo che va a capo in larghezze fisse (rail 236, colonne): gap +10 %.
- `tool_bar/logic.rs:6-14` stima le larghezze con costanti (`GAP` 8, `ICON_W` 34): vanno allineate ai token veri.
- Contrasto di `status_unknown`.
- Carico: 5 worktree che compilano. Tenere `-j 4` e lo shim; al più 3 lotti in build insieme.
- File vicini al limite di 500 righe (`object_list/row.rs`).
- AD-05 invalidato se fatto prima di alpha.4 (§0.7).

**Fuori scope, da dichiarare in MISURE.md**
- `plot/` (149 `px(N)`, 0 usi di `Space`) e `math_edit/` (9): geometria di disegno. Unica eccezione `plot/metric.rs`, che legge `Controls` ed è di L1.
- `examples/` (225).
- Le 89 const nominate esistenti: congelate dalla terza colonna, non convertite.
- `TileSize` (`icon_tile.rs:41-47`).
- Le 634 utility rem delle app e l'interno di gpui-component (§0.6).
- `Shape::text*`, doppione di `TypeScale`: già residuo di P-16.

### Critical Files for Implementation
- ~/repos/kosmos/crates/kosmos/src/tokens/space.rs
- ~/repos/kosmos/crates/kosmos/src/tokens/controls.rs
- ~/repos/kosmos/crates/kosmos/src/presets/mono.rs
- ~/repos/kosmos/crates/kosmos/tests/style_guard.rs
- ~/repos/kosmos/scripts/kpi.py