use gpui_kit::SharedString;

use super::*;
use crate::IconName;

fn cats() -> Vec<ToolCategory> {
    vec![ToolCategory::new("calc", "Calcolo", IconName::Search), ToolCategory::new("alg", "Algebra", IconName::Search), ToolCategory::new("vuota", "Vuota", IconName::Search)]
}

fn tools() -> Vec<ToolEntry> {
    let t = |id: &str, name: &str, cat: &str, sum: &str| ToolEntry::new(id.to_string(), name.to_string(), cat.to_string(), IconName::Search).summary(sum.to_string());
    vec![
        t("der", "Derivate", "calc", "Deriva una funzione"),
        t("int", "Integrali", "calc", "Calcola integrali"),
        t("eq", "Equazioni", "alg", "Trova le soluzioni"),
        t("sis", "Sistemi", "alg", "Risolve sistemi lineari"),
    ]
}

fn ids(v: &[&str]) -> Vec<SharedString> {
    v.iter().map(|s| SharedString::from(s.to_string())).collect()
}

#[test]
fn empty_query_keeps_order_and_category_filters() {
    let (t, c) = (tools(), cats());
    assert_eq!(filter_tools(&t, &c, "", None), vec![0, 1, 2, 3]);
    assert_eq!(filter_tools(&t, &c, "  ", Some("alg")), vec![2, 3]);
    assert_eq!(filter_tools(&t, &c, "", Some("vuota")), Vec::<usize>::new());
}

#[test]
fn fuzzy_query_finds_subsequences_and_ignores_case_and_accents() {
    let (t, c) = (tools(), cats());
    assert_eq!(filter_tools(&t, &c, "DRV", None), vec![0]);
    assert_eq!(filter_tools(&t, &c, "xyzq", None), Vec::<usize>::new());
    assert_eq!(filter_tools(&t, &c, "algebra", None), vec![2, 3], "anche la categoria conta");
    assert_eq!(filter_tools(&t, &c, "deriv", Some("alg")), Vec::<usize>::new(), "query e categoria si compongono");
}

#[test]
fn name_match_ranks_above_summary_match() {
    let c = cats();
    let t = vec![
        ToolEntry::new("a", "Sistemi", "alg", IconName::Search).summary("risolve equazioni"),
        ToolEntry::new("b", "Equazioni", "alg", IconName::Search).summary("sistemi"),
    ];
    assert_eq!(filter_tools(&t, &c, "equazioni", None), vec![1, 0]);
}

#[test]
fn equal_scores_keep_given_order() {
    let c = cats();
    let t = vec![ToolEntry::new("a", "Limite", "calc", IconName::Search), ToolEntry::new("b", "Limite", "calc", IconName::Search)];
    assert_eq!(filter_tools(&t, &c, "lim", None), vec![0, 1]);
}

#[test]
fn chip_counts_follow_the_search_not_the_category() {
    let (t, c) = (tools(), cats());
    assert_eq!(chip_counts(&t, &c, ""), (4, vec![2, 2, 0]));
    assert_eq!(chip_counts(&t, &c, "sistemi"), (1, vec![0, 1, 0]));
    assert_eq!(chip_counts(&t, &c, "zzzz"), (0, vec![0, 0, 0]));
}

#[test]
fn sections_without_filters_have_recents_favorites_and_nonempty_categories() {
    let (t, c) = (tools(), cats());
    let s = build_sections(&t, &c, "", None, &ids(&["eq", "nonesiste", "der"]), &[], false);
    assert!(s.iter().all(|x| x.kind != GridSectionKind::Favorites), "senza preferiti la sezione manca");
    assert_eq!(
        s,
        vec![
            GridSection { kind: GridSectionKind::Recent, items: vec![2, 0] },
            GridSection { kind: GridSectionKind::Category(0), items: vec![0, 1] },
            GridSection { kind: GridSectionKind::Category(1), items: vec![2, 3] },
        ]
    );
    let s = build_sections(&t, &c, "", None, &[], &ids(&["sis"]), false);
    assert_eq!(s[0], GridSection { kind: GridSectionKind::Favorites, items: vec![3] }, "senza recenti la sezione manca");
}

#[test]
fn empty_favorites_section_only_on_request() {
    let (t, c) = (tools(), cats());
    let s = build_sections(&t, &c, "", None, &[], &[], true);
    assert_eq!(s[0], GridSection { kind: GridSectionKind::Favorites, items: vec![] });
    assert_eq!(build_sections(&t, &c, "", Some("alg"), &[], &[], true).len(), 1, "con un filtro mai");
}

#[test]
fn category_filter_shows_only_that_category_and_search_only_results() {
    let (t, c) = (tools(), cats());
    let s = build_sections(&t, &c, "", Some("alg"), &ids(&["der"]), &ids(&["der"]), false);
    assert_eq!(s, vec![GridSection { kind: GridSectionKind::Category(1), items: vec![2, 3] }]);
    let s = build_sections(&t, &c, "sist", Some("alg"), &ids(&["der"]), &[], false);
    assert_eq!(s, vec![GridSection { kind: GridSectionKind::Results, items: vec![3] }]);
    assert!(build_sections(&t, &c, "zzzz", None, &[], &[], false).is_empty(), "nessun risultato = nessuna sezione");
}

#[test]
fn compact_sections_use_four_two_or_one_columns() {
    assert_eq!(section_cols(GridSectionKind::Recent, 3, 900., 560., 860.), 4);
    assert_eq!(section_cols(GridSectionKind::Favorites, 3, 700., 560., 860.), 2);
    assert_eq!(section_cols(GridSectionKind::Recent, 1, 300., 560., 860.), 1);
    assert_eq!(section_cols(GridSectionKind::Category(0), 3, 900., 560., 860.), 3);
}

// Sezione 0: 2 card su 4 colonne; sezione 1: 6 card su 3 colonne; sezione 2: vuota; sezione 3: 2 card su 3 colonne.
const SHAPE: [(usize, usize); 4] = [(2, 4), (6, 3), (0, 3), (2, 3)];

#[test]
fn left_right_walk_across_sections_and_stop_at_the_ends() {
    assert_eq!(navigate(&SHAPE, (0, 0), Nav::Right), (0, 1));
    assert_eq!(navigate(&SHAPE, (0, 1), Nav::Right), (1, 0));
    assert_eq!(navigate(&SHAPE, (1, 5), Nav::Right), (3, 0), "salta la sezione vuota");
    assert_eq!(navigate(&SHAPE, (3, 0), Nav::Left), (1, 5));
    assert_eq!(navigate(&SHAPE, (0, 0), Nav::Left), (0, 0));
    assert_eq!(navigate(&SHAPE, (3, 1), Nav::Right), (3, 1));
}

#[test]
fn up_down_keep_the_column() {
    assert_eq!(navigate(&SHAPE, (1, 1), Nav::Down), (1, 4));
    assert_eq!(navigate(&SHAPE, (1, 4), Nav::Up), (1, 1));
    assert_eq!(navigate(&SHAPE, (0, 1), Nav::Down), (1, 1), "stessa colonna nella sezione sotto");
    assert_eq!(navigate(&SHAPE, (1, 5), Nav::Down), (3, 1), "salta la vuota; colonna 2 -> ultima card");
    assert_eq!(navigate(&SHAPE, (1, 4), Nav::Down), (3, 1));
    assert_eq!(navigate(&SHAPE, (3, 1), Nav::Up), (1, 4), "ultima riga della sezione sopra, stessa colonna");
    assert_eq!(navigate(&SHAPE, (1, 2), Nav::Up), (0, 1), "sezione sopra più stretta: ultima card");
    assert_eq!(navigate(&SHAPE, (0, 1), Nav::Up), (0, 1));
    assert_eq!(navigate(&SHAPE, (3, 1), Nav::Down), (3, 1));
}

#[test]
fn invalid_or_missing_position_goes_to_the_first_card() {
    assert_eq!(navigate(&SHAPE, (9, 9), Nav::Down), (0, 0));
    assert_eq!(navigate(&[(0, 2), (3, 2)], (0, 0), Nav::Right), (1, 0));
    assert_eq!(navigate(&[], (0, 0), Nav::Right), (0, 0));
}

#[test]
fn la_descrizione_chiede_la_parola_intera_non_una_sottosequenza() {
    let c = cats();
    let t = vec![
        ToolEntry::new("a", "Derivate", "calc", IconName::Search).summary("Deriva una funzione"),
        ToolEntry::new("b", "Urti", "alg", IconName::Search).summary("Conservazione della quantità di moto e dell'energia"),
        ToolEntry::new("c", "Circuiti", "alg", IconName::Search).summary("Resistenze e correnti nei nodi").example("V = R·I"),
        ToolEntry::new("d", "Limiti", "calc", IconName::Search).summary("Studia il comportamento: derivata e limite"),
    ];
    // «der» è sottosequenza di «Conservazione della quantità…» e di «Resistenze e correnti nei nodi», ma non è lì.
    assert_eq!(filter_tools(&t, &c, "der", None), vec![0, 3]);
    assert_eq!(filter_tools(&t, &c, "DRV", None), vec![0], "sul nome la sottosequenza resta");
}

#[test]
fn il_filtro_di_categoria_segue_l_id_dopo_un_cambio_di_catalogo() {
    let old = cats();
    let new = vec![ToolCategory::new("alg", "Algebra", IconName::Search), ToolCategory::new("fis", "Fisica", IconName::Search)];
    assert_eq!(remap_category(&old, &new, Some(1)), Some(0), "Algebra cambia posizione ma resta scelta");
    assert_eq!(remap_category(&old, &new, Some(0)), None, "una categoria sparita azzera il filtro");
    assert_eq!(remap_category(&old, &new, None), None);
    assert_eq!(remap_category(&old, &new, Some(9)), None);
}
