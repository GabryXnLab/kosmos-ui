// Un solo binario per i test che linkano gpui (OPT-1): ogni file è un modulo. Vedi anche guardie.rs.
mod a11y_names;
mod bersagli_a19;
mod alias;
mod ancorati;
mod athena_ds;
mod attriti;
mod azioni_messaggio;
mod attesa;
mod banco_campi;
mod breadcrumb_id;
mod calendario;
mod card_grid;
mod component_colors_pub;
mod chat_compatti;
mod composizioni;
mod container_query;
mod data_view_select;
mod diff_view;
mod elementi;
mod field_revealable;
mod focus_keys;
mod rail_footer;
mod fullscreen;
mod grid12;
mod inserimento;
mod insert_at_cursor;
mod inspector_gruppi;
mod inspect;
mod install_tokens;
mod interact_lotto2;
mod interact_p04b1;
mod interact_p04c_a2;
mod interact_p04c_a;
mod interact_p04c_b;
mod interact_p04c_c;
mod interact;
mod interact_tree;
mod keyboard_target;
mod master_detail_cartelle;
mod master_detail_attiva;
mod master_detail_colonne;
mod master_detail_compatto;
mod master_detail_focus;
mod master_detail_righe;
mod math_field_example;
mod math_field_height;
mod math_field;
mod media;
mod navigation_keys;
mod navigazione_dati;
mod stages;
mod page_scroll;
mod prelude;
mod primitive_layout;
mod palette_ctrl_k;
mod pressione_p20;
mod riftgate;
mod scelta_pagina;
mod section_nav;
mod settings_form_controlli;
mod settings_schema;
mod slot_iris;
mod shell_anchors;
mod side_dock;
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
