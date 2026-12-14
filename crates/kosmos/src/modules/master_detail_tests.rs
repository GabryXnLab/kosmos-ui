use gpui_kit::px;

use super::{ListItem, filter_items, is_compact, step_position};

fn items() -> Vec<ListItem> {
    vec![
        ListItem::new("a", "Analisi 1").subtitle("Limiti e derivate"),
        ListItem::new("b", "Fisica 1"),
        ListItem::new("c", "Geometria").subtitle("Algebra lineare"),
    ]
}

#[test]
fn empty_query_keeps_all_in_order() {
    assert_eq!(filter_items(&items(), ""), vec![0, 1, 2]);
    assert_eq!(filter_items(&items(), "  "), vec![0, 1, 2]);
}

#[test]
fn matches_title_and_subtitle_case_insensitive() {
    assert_eq!(filter_items(&items(), "FISICA"), vec![1]);
    assert_eq!(filter_items(&items(), "lineare"), vec![2]);
    assert_eq!(filter_items(&items(), "xyz"), Vec::<usize>::new());
}

#[test]
fn step_clamps_at_ends_and_starts_from_edges() {
    assert_eq!(step_position(None, 1, 3), Some(0));
    assert_eq!(step_position(None, -1, 3), Some(2));
    assert_eq!(step_position(Some(2), 1, 3), Some(2));
    assert_eq!(step_position(Some(0), -1, 3), Some(0));
    assert_eq!(step_position(Some(1), 1, 3), Some(2));
    assert_eq!(step_position(None, 1, 0), None);
}

#[test]
fn compact_follows_the_container_width_against_the_threshold() {
    assert!(is_compact(px(599.), px(600.)));
    assert!(!is_compact(px(600.), px(600.)));
    assert!(!is_compact(px(1400.), px(600.)));
}
