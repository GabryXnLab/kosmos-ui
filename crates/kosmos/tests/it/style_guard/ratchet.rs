//! Elenco a cricchetto della guardia di spaziatura (CONTRATTI §C1, P-02, PIANO-SCALA §1.4): per file,
//! `(spaziature libere, altre misure px(N), costanti nominate f32/Pixels)`. Un numero che sale o scende fa fallire
//! `spacing_ratchet`: chi converte un file abbassa qui la sua riga, chi ne aggiunge sbaglia (usa `Kosmos::get(cx).theme.space`
//! e i token di `Shape`). La terza colonna impedisce di azzerare le prime due spostando il numero in una `const`: sale
//! solo con un commento di motivo sulla riga (es. una larghezza di layout `const NOME_W: Pixels = px(N.);` oltre 48 px,
//! che non si conta fra le misure). A fine P-15/P-17 le prime due colonne sono 0 ovunque.
//! Blocchi per lotto di `docs/f1/PIANO-SCALA.md` §4: ogni lotto tocca solo il suo; in un conflitto valgono
//! entrambe le cancellazioni. Rigenerabile con lo stesso conteggio di `style_guard.rs` (`spacing_counts`). File assenti: (0, 0, 0).

pub const RATCHET: &[(&str, u32, u32, u32)] = &[
    //
    // L1 = P-15 (Controls e i suoi lettori)
    //
    ("components/progress.rs", 0, 0, 1),
    ("components/range_bar.rs", 0, 0, 3),
    ("components/states.rs", 0, 0, 1), // SKELETON_BAR_W: larghezza di layout della riga scheletro (P-15)
    ("overlays/dialog.rs", 0, 0, 2),
    //
    // L2 (object_list/row, tool_bar)
    //
    ("components/tool_bar/logic.rs", 0, 0, 1), // CHAR_EM: la stima di un carattere non è una misura del tema
    //
    // L3 (tree, symbol_keyboard, componenti piccoli)
    //
    ("components/action_tiles.rs", 0, 0, 0),
    ("components/breadcrumb.rs", 0, 0, 0),
    ("components/callout.rs", 0, 0, 0),
    ("components/chat_message.rs", 0, 0, 0),
    ("components/check_list.rs", 0, 0, 0),
    ("components/checkbox.rs", 0, 0, 0),
    ("components/date_tile.rs", 0, 0, 0),
    ("components/field_info.rs", 0, 0, 2), // LABEL_W e CARD_W (56, 300 px): larghezze di layout oltre 48 px (§1.3)
    ("components/legend_chip.rs", 0, 0, 0),
    ("components/nav.rs", 0, 0, 0),
    ("components/overlay_card.rs", 0, 0, 0),
    ("components/preview_card.rs", 0, 0, 2), // PREVIEW_W e THUMB_H (84 px): larghezze/altezze di layout oltre 48 px (PIANO-SCALA §1.3)
    ("components/qr_code.rs", 0, 0, 0),
    ("components/slider.rs", 0, 0, 0),
    ("components/stat.rs", 0, 0, 0),
    ("components/symbol_keyboard/view.rs", 0, 0, 1), // PAD_W (118 px): larghezza del pad azioni, oltre 48 px (§1.3)
    ("components/tree/keys.rs", 0, 0, 0),
    ("components/tree/render.rs", 0, 0, 0),
    ("components/tree/view.rs", 0, 0, 1),
    //
    // L4 (calendar, timeline)
    //
    ("modules/calendar/agenda.rs", 0, 0, 3), // WHEN_W: colonna dell'orario, larghezza di layout oltre 48 px (PIANO-SCALA §1.3)
    ("modules/calendar/filters.rs", 0, 0, 1),
    ("modules/calendar/geom.rs", 0, 0, 5),
    ("modules/calendar/month.rs", 0, 0, 1),
    ("modules/calendar/week.rs", 0, 0, 3),
    ("modules/timeline/lanes.rs", 0, 0, 8), // misure della corsia (altezza, pallino, linea, tratto): geometria di disegno, non spaziatura
    ("modules/timeline/view.rs", 0, 0, 10),
    ("modules/timeline/week.rs", 0, 0, 2),
    //
    // L5 (tool_grid, moduli di layout, panels, data, instruments)
    //
    ("data/mod.rs", 0, 0, 3), // TEXT/NUMBER/STATUS_COL_W: larghezze iniziali delle colonne, oltre 48 px (PIANO-SCALA §1.3)
    ("data/variables.rs", 0, 0, 3), // NAME/KIND/DIM_COL_W: larghezze delle colonne del pannello, oltre 48 px
    ("instruments/inspector.rs", 0, 0, 1), // INSPECTOR_MIN_W: larghezza minima dell'ispettore, oltre 48 px
    ("instruments/param.rs", 0, 0, 1),
    ("instruments/transport.rs", 0, 0, 2), // SEEK_MIN_W: larghezza minima della barra di scorrimento, oltre 48 px
    ("modules/canvas_workspace/logic.rs", 0, 0, 6),
    ("modules/canvas_workspace/mod.rs", 0, 0, 3),
    ("modules/side_dock.rs", 0, 0, 3), // SIDE_DOCK_W/MIN/MAX: larghezze di layout del dock, oltre 48 px
    ("modules/three_pane.rs", 0, 0, 3),
    ("modules/three_pane_resize.rs", 0, 0, 1),
    ("modules/tool_grid/mod.rs", 0, 0, 2),
    ("modules/tour/place.rs", 0, 0, 1),
    ("modules/tour/view.rs", 0, 0, 5),
    ("modules/workbench/panels.rs", 0, 0, 1),
    ("modules/workbench/render.rs", 0, 0, 1), // FIELDS_MIN_H: altezza minima del blocco dei campi, oltre 48 px
    ("panels/anchored.rs", 0, 0, 2),
    ("panels/section_nav.rs", 0, 0, 1),
    ("panels/split.rs", 0, 0, 1),
    //
    // fuori lotto: solo costanti nominate, congelate (PIANO-SCALA §6)
    //
    ("components/flip_card.rs", 0, 0, 2),
    ("components/motion_math.rs", 0, 0, 1),
    ("components/section_header.rs", 0, 0, 1),
    ("modules/dashboard.rs", 0, 0, 1),
    ("touch/image_viewer/input.rs", 0, 0, 2), // soglia del tocco e secondi di inerzia, non spaziature
    ("touch/image_viewer/math.rs", 0, 0, 4), // fattori di scala
    ("touch/image_viewer/view.rs", 0, 0, 3), // passi di zoom e di tastiera
    ("touch/physics.rs", 0, 0, 10), // costanti fisiche (secondi, smorzamento, velocità), non spaziature
];
