// Un solo binario di test (ogni binario linka gpui, ~1 GB): ogni file è un modulo, in ordine alfabetico. I moduli
// `*_guard` e `guard_*` sono le guardie sui sorgenti, senza gpui: `verify.sh --fast` le esegue sempre, riconoscendole dal nome.
mod a11y_names;
mod alias;
mod ancorati;
mod athena_ds;
mod attesa;
mod attriti;
mod azioni_messaggio;
mod banco_campi;
mod bersagli_a19;
mod breadcrumb_id;
mod calendario;
mod card_grid;
mod catalogo_guard;
mod chat_compatti;
mod component_colors_pub;
mod composizioni;
mod container_query;
mod data_view_select;
mod diff_view;
mod elementi;
mod field_revealable;
mod focus_keys;
mod fullscreen;
mod grid12;
mod guard_contrast;
mod guard_rules;
mod guard_versione;
mod inserimento;
mod insert_at_cursor;
mod inspect;
mod inspector_gruppi;
mod install_tokens;
mod interact;
mod interact_guard;
mod interact_lotto2;
mod interact_p04b1;
mod interact_p04c_a;
mod interact_p04c_a2;
mod interact_p04c_b;
mod interact_p04c_c;
mod interact_tree;
mod keyboard_target;
mod labels_guard;
mod master_detail_attiva;
mod master_detail_cartelle;
mod master_detail_colonne;
mod master_detail_compatto;
mod master_detail_focus;
mod master_detail_righe;
mod math_field;
mod math_field_example;
mod math_field_height;
mod media;
mod navigation_keys;
mod navigazione_dati;
mod page_scroll;
mod palette_ctrl_k;
mod palette_uso;
mod parametri_cambiati;
mod prelude;
mod presence_guard;
mod pressione_p20;
mod primitive_layout;
mod rail_footer;
mod riftgate;
mod scelta_pagina;
mod scheletri_guard;
mod section_nav;
mod settings_form_controlli;
mod settings_schema;
mod shell_anchors;
mod side_dock;
mod slot_iris;
mod stages;
mod style_guard;
mod system;
mod testo;
mod three_pane_drawer;
mod tool_grid;
mod tour;
mod transizioni_p07;

/// `inspect::set_active` è globale al processo: con un binario solo i test che lo accendono (prima ognuno nel suo
/// processo) vanno in fila. Chi lo accende prende questo lock per tutto il test.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}
