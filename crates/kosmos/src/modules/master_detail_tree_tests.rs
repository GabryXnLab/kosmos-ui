use std::collections::HashSet;

use gpui_kit::SharedString;

use super::master_detail::{ListItem, filter_items};
use super::master_detail_tree::*;

fn ids(v: &[&str]) -> Vec<SharedString> {
    v.iter().map(|s| SharedString::from(s.to_string())).collect()
}

fn none() -> HashSet<SharedString> {
    HashSet::new()
}

fn closed(v: &[&str]) -> HashSet<SharedString> {
    ids(v).into_iter().collect()
}

/// radice: a, F(f1, f2, G(g1)), b. Il vettore mescola l'ordine: i figli stanno ovunque.
fn sample() -> Vec<ListItem> {
    vec![
        ListItem::new("a", "Alfa"),
        ListItem::folder("F", "Cartella"),
        ListItem::new("f1", "Uno").parent("F"),
        ListItem::new("b", "Beta"),
        ListItem::folder("G", "Interna").parent("F"),
        ListItem::new("g1", "Gamma").parent("G"),
        ListItem::new("f2", "Due").parent("F"),
    ]
}

fn names(items: &[ListItem], rows: &[TreeRow]) -> Vec<String> {
    rows.iter().map(|r| format!("{}{}", r.depth, items[r.item].id)).collect()
}

#[test]
fn without_folders_it_is_filter_items() {
    let items = vec![ListItem::group("g", "Sezione"), ListItem::new("a", "Analisi"), ListItem::new("b", "Fisica")];
    for q in ["", "fis", "x"] {
        let rows = visible_rows(&items, &none(), q);
        assert_eq!(rows.iter().map(|r| r.item).collect::<Vec<_>>(), filter_items(&items, q));
        assert!(rows.iter().all(|r| r.depth == 0 && r.open.is_none()));
    }
}

#[test]
fn nests_three_levels_in_vector_order_among_siblings() {
    let items = sample();
    let rows = visible_rows(&items, &none(), "");
    assert_eq!(names(&items, &rows), ["0a", "0F", "1f1", "1G", "2g1", "1f2", "0b"]);
    assert_eq!(rows[1].open, Some(true));
    assert_eq!(rows[2].open, None);
}

#[test]
fn collapsed_folders_hide_their_branch_and_count_all_leaves() {
    let items = sample();
    let rows = visible_rows(&items, &closed(&["F"]), "");
    assert_eq!(names(&items, &rows), ["0a", "0F", "0b"]);
    assert_eq!((rows[1].open, rows[1].count), (Some(false), 3));
    let rows = visible_rows(&items, &closed(&["G"]), "");
    assert_eq!(names(&items, &rows), ["0a", "0F", "1f1", "1G", "1f2", "0b"]);
    assert_eq!(rows[3].count, 1);
}

#[test]
fn search_keeps_matches_ancestors_and_ignores_collapsed_state() {
    let items = sample();
    let rows = visible_rows(&items, &closed(&["F", "G"]), "gamma");
    assert_eq!(names(&items, &rows), ["0F", "1G", "2g1"]);
    assert_eq!(rows[0].open, Some(true));
    // il conteggio ignora la ricerca
    assert_eq!(rows[0].count, 3);
}

#[test]
fn search_on_folder_title_keeps_all_its_content() {
    let items = sample();
    let rows = visible_rows(&items, &none(), "cartella");
    assert_eq!(names(&items, &rows), ["0F", "1f1", "1G", "2g1", "1f2"]);
    let rows = visible_rows(&items, &none(), "interna");
    assert_eq!(names(&items, &rows), ["0F", "1G", "2g1"]);
    assert!(visible_rows(&items, &none(), "zzz").is_empty());
}

#[test]
fn groups_stay_flat_and_survive_only_with_matches() {
    let mut items = vec![ListItem::group("s1", "Prima"), ListItem::folder("F", "Cart"), ListItem::new("x", "Xi").parent("F")];
    items.push(ListItem::group("s2", "Seconda"));
    items.push(ListItem::new("y", "Ypsilon"));
    let rows = visible_rows(&items, &none(), "");
    assert_eq!(names(&items, &rows), ["0s1", "0F", "1x", "0s2", "0y"]);
    let rows = visible_rows(&items, &none(), "ypsi");
    assert_eq!(names(&items, &rows), ["0s2", "0y"]);
    let rows = visible_rows(&items, &none(), "xi");
    assert_eq!(names(&items, &rows), ["0s1", "0F", "1x"]);
}

#[test]
fn drop_target_uses_quarters_for_folders_and_halves_for_items() {
    let items = sample();
    let rows = visible_rows(&items, &none(), "");
    let f = 1; // riga della cartella F
    assert_eq!(drop_target(&rows, &items, &[0], f, 0.1), Some(DropAt::Before(1)));
    assert_eq!(drop_target(&rows, &items, &[0], f, 0.5), Some(DropAt::Into(1)));
    assert_eq!(drop_target(&rows, &items, &[0], f, 0.9), Some(DropAt::Before(2))); // aperta: fra la cartella e il primo figlio
    assert_eq!(drop_target(&rows, &items, &[3], 0, 0.4), Some(DropAt::Before(0)));
    assert_eq!(drop_target(&rows, &items, &[3], 0, 0.6), Some(DropAt::After(0)));
}

#[test]
fn bottom_quarter_of_an_open_folder_targets_its_first_child_not_the_whole_branch() {
    let items = sample();
    let rows = visible_rows(&items, &none(), "");
    // F aperta con f1 sotto: la linea fra F e f1 è «prima di f1», non «dopo F» (che salterebbe l'intero ramo)
    assert_eq!(drop_target(&rows, &items, &[0], 1, 0.9), Some(DropAt::Before(2)));
    // chiusa o vuota: «dopo» la cartella è ciò che si vede
    let rows = visible_rows(&items, &closed(&["F"]), "");
    assert_eq!(drop_target(&rows, &items, &[0], 1, 0.9), Some(DropAt::After(1)));
    let empty = vec![ListItem::folder("E", "Vuota"), ListItem::new("a", "A")];
    let rows = visible_rows(&empty, &none(), "");
    assert_eq!(drop_target(&rows, &empty, &[1], 0, 0.9), Some(DropAt::After(0)));
}

#[test]
fn alt_right_into_a_closed_folder_reports_it_to_open() {
    let items = sample();
    let rows = visible_rows(&items, &closed(&["F"]), "");
    let mv = key_move(&rows, &items, &[3], Shift::In).unwrap();
    assert_eq!(mv.into, Some("F".into()));
    assert_eq!(closed_target(&rows, &items, &mv), Some(1));
    let rows = visible_rows(&items, &none(), "");
    let mv = key_move(&rows, &items, &[3], Shift::In).unwrap();
    assert_eq!(closed_target(&rows, &items, &mv), None);
}

#[test]
fn no_drop_on_dragged_rows_their_branch_or_groups() {
    let items = sample();
    let rows = visible_rows(&items, &none(), "");
    // trascino F: né F né i suoi discendenti (f1, G, g1, f2)
    for at in 1..=5 {
        assert_eq!(drop_target(&rows, &items, &[1], at, 0.5), None, "riga {at}");
    }
    assert!(drop_target(&rows, &items, &[1], 6, 0.5).is_some());
    let with_group = vec![ListItem::group("g", "S"), ListItem::new("a", "A")];
    let rows = visible_rows(&with_group, &none(), "");
    assert_eq!(drop_target(&rows, &with_group, &[1], 0, 0.5), None);
}

#[test]
fn drop_after_last_child_goes_to_the_end_of_the_parent() {
    let items = sample();
    // f2 (6) è l'ultimo figlio di F: dopo di lui = in coda a F
    assert_eq!(move_for(&items, ids(&["a"]), DropAt::After(6)), MasterDetailMove { ids: ids(&["a"]), into: Some("F".into()), before: None });
    // dopo f1 = prima del fratello successivo nel vettore (G)
    assert_eq!(move_for(&items, ids(&["a"]), DropAt::After(2)).before, Some("G".into()));
    // dopo l'ultima radice = coda della radice
    assert_eq!(move_for(&items, ids(&["a"]), DropAt::After(3)), MasterDetailMove { ids: ids(&["a"]), into: None, before: None });
    assert_eq!(move_for(&items, ids(&["a"]), DropAt::Root), MasterDetailMove { ids: ids(&["a"]), into: None, before: None });
    assert_eq!(move_for(&items, ids(&["a"]), DropAt::Into(1)).into, Some("F".into()));
}

#[test]
fn alt_arrows_move_among_visible_siblings() {
    let items = sample();
    let rows = visible_rows(&items, &none(), "");
    let f1 = 2;
    // f1 è il primo figlio visibile di F: Alt+↑ non fa nulla, Alt+↓ lo mette dopo G
    assert_eq!(key_move(&rows, &items, &[f1], Shift::Up), None);
    let down = key_move(&rows, &items, &[f1], Shift::Down).unwrap();
    assert_eq!((down.into, down.before), (None, Some("f2".into())));
    // Alt+← lo porta fuori: dopo F fra le radici = prima di b
    let out = key_move(&rows, &items, &[f1], Shift::Out).unwrap();
    assert_eq!((out.into, out.before), (None, Some("b".into())));
    // Alt+→: la sorella sopra non c'è
    assert_eq!(key_move(&rows, &items, &[f1], Shift::In), None);
    // b: Alt+→ lo mette dentro F? la sorella sopra è F (cartella)
    let b = 3;
    let inside = key_move(&rows, &items, &[b], Shift::In).unwrap();
    assert_eq!((inside.into, inside.before), (Some("F".into()), None));
    assert_eq!(key_move(&rows, &items, &[b], Shift::Down), None);
    assert_eq!(key_move(&rows, &items, &[b], Shift::Out), None);
    let up = key_move(&rows, &items, &[b], Shift::Up).unwrap();
    assert_eq!(up.before, Some("F".into()));
    // la prima voce non ha un fratello sopra
    assert_eq!(key_move(&rows, &items, &[0], Shift::Up), None);
}

#[test]
fn alt_arrows_carry_a_non_contiguous_selection_in_list_order() {
    let items = sample();
    let rows = visible_rows(&items, &none(), "");
    // f2 e b selezionate (padri diversi): l'ancora è la prima in elenco, f2; sopra di lei il fratello è G
    let mv = key_move(&rows, &items, &[3, 6], Shift::Up).unwrap();
    assert_eq!((mv.ids, mv.before), (ids(&["f2", "b"]), Some("G".into())));
    // a e b: nessun fratello non mosso sopra la prima
    assert_eq!(key_move(&rows, &items, &[3, 0], Shift::Up), None);
    assert_eq!(key_move(&rows, &items, &[3, 0], Shift::In), None);
}

#[test]
fn horizontal_keys_toggle_and_walk_the_tree() {
    let items = sample();
    let rows = visible_rows(&items, &none(), "");
    assert_eq!(horizontal(&rows, &items, 1, false), Some(NavKey::Toggle(1, false)));
    assert_eq!(horizontal(&rows, &items, 1, true), Some(NavKey::Cursor(2)));
    assert_eq!(horizontal(&rows, &items, 2, false), Some(NavKey::Cursor(1)));
    assert_eq!(horizontal(&rows, &items, 2, true), None);
    assert_eq!(horizontal(&rows, &items, 0, false), None);
    let rows = visible_rows(&items, &closed(&["F"]), "");
    assert_eq!(horizontal(&rows, &items, 1, true), Some(NavKey::Toggle(1, true)));
    assert_eq!(horizontal(&rows, &items, 1, false), None);
}

fn order(items: &[ListItem]) -> Vec<String> {
    items.iter().map(|i| format!("{}<{}", i.id, i.parent.as_deref().unwrap_or("-"))).collect()
}

#[test]
fn apply_move_reparents_and_positions() {
    let mut items = sample();
    (MasterDetailMove { ids: ids(&["a"]), into: Some("G".into()), before: None }).apply(&mut items);
    assert_eq!(items.last().unwrap().id, "a");
    assert_eq!(items.last().unwrap().parent.as_deref(), Some("G"));
    (MasterDetailMove { ids: ids(&["f2", "f1"]), into: None, before: Some("b".into()) }).apply(&mut items);
    let o = order(&items);
    let (i2, i1, ib) = (o.iter().position(|s| s == "f2<-").unwrap(), o.iter().position(|s| s == "f1<-").unwrap(), o.iter().position(|s| s == "b<-").unwrap());
    assert!(i2 + 1 == i1 && i1 + 1 == ib);
}

#[test]
fn apply_move_refuses_a_folder_into_itself() {
    let mut items = sample();
    let before = order(&items);
    (MasterDetailMove { ids: ids(&["F"]), into: Some("g1".into()), before: None }).apply(&mut items);
    (MasterDetailMove { ids: ids(&["F"]), into: Some("G".into()), before: None }).apply(&mut items);
    assert_eq!(order(&items), before);
}

#[test]
fn leaf_title_aligns_under_folder_title_in_every_preset() {
    use super::master_detail_list::tree_columns;
    for theme in [crate::presets::athena(), crate::presets::riftgate_mono()] {
        let (s, sp) = (theme.shape, theme.space);
        let (level, slot) = tree_columns(&s, &sp);
        // Cartella: padding, chevron, gap, icona, gap. Figlio senza icona: un livello, padding, colonna riservata, gap.
        let folder_title = sp.s3 + s.icon_xs + sp.s3 + s.icon + sp.s3;
        let leaf_title = level + sp.s3 + (slot - sp.s3) + sp.s3;
        assert_eq!(leaf_title, folder_title);
    }
}
