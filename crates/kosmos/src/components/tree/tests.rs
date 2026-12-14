use super::*;

/// (genitore, etichetta, droppable): l'ordine è quello dei fratelli.
fn geo(spec: &[(Option<u32>, &'static str)]) -> Vec<TreeItemGeom<'static>> {
    spec.iter().map(|&(parent, label)| TreeItemGeom { parent, label, expandable: false, droppable: true }).collect()
}

/// 0 A / 1 a1 / 2 a1x / 3 a2 / 4 B / 5 b1
fn sample() -> Vec<TreeItemGeom<'static>> {
    geo(&[(None, "A"), (Some(0), "a1"), (Some(1), "a1x"), (Some(0), "a2"), (None, "B"), (Some(4), "b1")])
}

fn items(rows: &[Row]) -> Vec<u32> {
    rows.iter().map(|r| r.item).collect()
}

#[test]
fn empty_tree() {
    assert!(flatten(&[], &[], None).is_empty());
    assert!(flatten(&[], &[], Some("x")).is_empty());
}

#[test]
fn collapsed_shows_roots_only() {
    let rows = flatten(&sample(), &[], None);
    assert_eq!(items(&rows), [0, 4]);
    assert!(rows.iter().all(|r| !r.open && r.branch && r.depth == 0));
    assert!(!rows[0].last && rows[1].last);
}

#[test]
fn open_nodes_show_children_in_order_with_depth_and_last() {
    let open = [true, true, false, false, false, false];
    let rows = flatten(&sample(), &open, None);
    assert_eq!(items(&rows), [0, 1, 2, 3, 4]);
    let depth: Vec<u16> = rows.iter().map(|r| r.depth).collect();
    assert_eq!(depth, [0, 1, 2, 1, 0]);
    // a1 non è l'ultimo (c'è a2), a1x e a2 sì.
    assert!(!rows[1].last && rows[2].last && rows[3].last && rows[4].last);
    assert!(rows[1].open && !rows[2].branch);
    let rows = flatten(&sample(), &[true, false, false, false, false, false], None);
    assert_eq!(items(&rows), [0, 1, 3, 4]);
    assert!(rows[1].branch && !rows[1].open);
}

#[test]
fn expandable_without_children_has_arrow() {
    let mut g = geo(&[(None, "vuota")]);
    g[0].expandable = true;
    let rows = flatten(&g, &[true], None);
    assert!(rows[0].branch && !rows[0].open);
}

#[test]
fn orphan_parent_becomes_root_and_cycles_do_not_hang() {
    let g = geo(&[(Some(9), "orfano"), (Some(2), "c1"), (Some(1), "c2"), (Some(3), "se stesso")]);
    let rows = flatten(&g, &[true; 4], None);
    // 0 orfano e 3 (genitore se stesso) sono radici; 1 e 2 si fanno da genitori a vicenda: irraggiungibili.
    assert_eq!(items(&rows), [0, 3]);
}

#[test]
fn filter_keeps_ancestors_and_forces_them_open() {
    // nulla è aperto nello stato: «a1x» appare comunque con A e a1.
    let rows = flatten(&sample(), &[], Some("A1X"));
    assert_eq!(items(&rows), [0, 1, 2]);
    assert!(rows[0].open && rows[1].open && !rows[2].open);
    assert!(rows.iter().all(|r| r.last));
}

#[test]
fn filter_collapsed_node_with_filtered_children() {
    // «a» corrisponde ad A, a1, a1x, a2: tutti restano. «b1» tiene B, non A.
    assert_eq!(items(&flatten(&sample(), &[], Some("b1"))), [4, 5]);
    // Un nodo che corrisponde ma senza figli che corrispondono non mostra i figli, e non risulta open.
    let rows = flatten(&sample(), &[true; 6], Some("B"));
    assert_eq!(items(&rows), [4, 5]); // «B» è anche in «b1» (insensibile alle maiuscole)
    let rows = flatten(&sample(), &[true; 6], Some("a2"));
    assert_eq!(items(&rows), [0, 3]);
    let rows = flatten(&geo(&[(None, "Cartella"), (Some(0), "x")]), &[true, true], Some("cart"));
    assert_eq!(items(&rows), [0]);
    assert!(!rows[0].open);
}

#[test]
fn filter_no_match_and_blank() {
    assert!(flatten(&sample(), &[], Some("zzz")).is_empty());
    assert_eq!(items(&flatten(&sample(), &[], Some("  "))), [0, 4]);
    assert_eq!(items(&flatten(&geo(&[(None, "Èra")]), &[], Some("è"))), [0]);
}

#[test]
fn flattener_reuses_buffers() {
    let g = sample();
    let mut f = Flattener::new();
    let mut out = Vec::new();
    f.flatten(&g, &[true; 6], None, &mut out);
    assert_eq!(out.len(), 6);
    f.flatten(&g, &[], Some("zzz"), &mut out);
    assert!(out.is_empty());
    f.flatten(&g, &[], None, &mut out);
    assert_eq!(items(&out), [0, 4]);
}

#[test]
fn range_both_directions_and_clamped() {
    let rows = flatten(&sample(), &[true; 6], None); // 0 1 2 3 4 5
    assert_eq!(range(&rows, 1, 3), [1, 2, 3]);
    assert_eq!(range(&rows, 3, 1), [1, 2, 3]);
    assert_eq!(range(&rows, 4, 99), [4, 5]);
    assert!(range(&[], 0, 3).is_empty());
}

#[test]
fn selection_click_shift_ctrl() {
    let rows = flatten(&sample(), &[true; 6], None);
    let none = Modifiers::default();
    let shift = Modifiers { shift: true, ctrl: false };
    let ctrl = Modifiers { shift: false, ctrl: true };
    let mut s = Selection::default();
    assert!(s.click(&rows, 1, none));
    assert_eq!(s.items, [1]);
    s.click(&rows, 3, shift);
    assert_eq!(s.items, [1, 2, 3]);
    assert_eq!(s.anchor, Some(1)); // l'àncora resta
    s.click(&rows, 0, shift);
    assert_eq!(s.items, [0, 1]);
    s.click(&rows, 5, ctrl);
    assert_eq!(s.items, [0, 1, 5]);
    s.click(&rows, 0, ctrl);
    assert_eq!(s.items, [1, 5]);
    s.click(&rows, 3, Modifiers { shift: true, ctrl: true }); // àncora = 0 (ultimo ctrl), aggiunge 0..=3
    assert_eq!(s.items, [1, 5, 0, 2, 3]);
    assert!(!s.click(&rows, 99, none));
}

#[test]
fn shift_with_hidden_anchor_selects_the_row() {
    let g = sample();
    let all = flatten(&g, &[true; 6], None);
    let mut s = Selection::default();
    s.click(&all, 2, Modifiers::default()); // a1x
    let rows = flatten(&g, &[], None); // collassato: a1x sparisce
    s.click(&rows, 1, Modifiers { shift: true, ctrl: false });
    assert_eq!(s.items, [4]);
    s.retain_visible(&flatten(&g, &[], Some("zzz")));
    assert!(s.items.is_empty());
}

fn rows_open() -> Vec<Row> {
    flatten(&sample(), &[true; 6], None) // 0 1 2 3 4 5
}

#[test]
fn drop_zones() {
    let (g, rows) = (sample(), rows_open());
    let t = |y: f32| drop_target(&rows, &g, &[5], y, 28.0);
    assert_eq!(t(1.0), Some(Drop::Before(0)));
    assert_eq!(t(14.0), Some(Drop::Into(0)));
    assert_eq!(t(27.0), Some(Drop::After(0)));
    assert_eq!(t(28.0 * 3.0 + 14.0), Some(Drop::Into(3)));
    assert_eq!(t(-1.0), None);
    assert_eq!(t(28.0 * 6.0), None);
}

#[test]
fn drop_on_non_droppable_splits_in_halves() {
    let mut g = sample();
    g[3].droppable = false;
    let rows = rows_open();
    assert_eq!(drop_target(&rows, &g, &[5], 28.0 * 3.0 + 13.0, 28.0), Some(Drop::Before(3)));
    assert_eq!(drop_target(&rows, &g, &[5], 28.0 * 3.0 + 15.0, 28.0), Some(Drop::After(3)));
}

#[test]
fn drop_forbidden_on_self_and_descendants() {
    let (g, rows) = (sample(), rows_open());
    // si trascina A: non si rilascia su A, a1, a1x, a2 (in nessuna zona), ma su B sì.
    for row in 0..4 {
        for f in [0.1, 0.5, 0.9] {
            assert_eq!(drop_target(&rows, &g, &[0], (row as f32 + f) * 28.0, 28.0), None, "riga {row} zona {f}");
        }
    }
    assert_eq!(drop_target(&rows, &g, &[0], 4.5 * 28.0, 28.0), Some(Drop::Into(4)));
    // si trascina a1: a1x è un discendente, a2 (fratello) no.
    assert_eq!(drop_target(&rows, &g, &[1], 2.5 * 28.0, 28.0), None);
    assert_eq!(drop_target(&rows, &g, &[1], 3.5 * 28.0, 28.0), Some(Drop::Into(3)));
    // selezione multipla: basta un antenato fra i trascinati.
    assert_eq!(drop_target(&rows, &g, &[5, 1], 2.5 * 28.0, 28.0), None);
}

#[test]
fn drop_descendant_check_survives_filtering() {
    let g = sample();
    let rows = flatten(&g, &[], Some("a1x")); // A a1 a1x
    assert_eq!(drop_target(&rows, &g, &[0], 2.5 * 28.0, 28.0), None);
    assert_eq!(drop_target(&rows, &g, &[1], 0.5 * 28.0, 28.0), Some(Drop::Into(0)));
}

/// Budget FASE-3 §3: `flatten` di 10 000 voci ≤ 1 ms (release). `cargo test -p kosmos --release tree_flatten_10k -- --ignored --nocapture`.
#[test]
#[ignore = "misura: va lanciato in release"]
fn tree_flatten_10k() {
    use std::time::Instant;
    // 10 000 voci: 10 radici × 10 cartelle × 100 foglie, tutto aperto (caso peggiore: tutte visibili).
    let labels: Vec<String> = (0..10_000).map(|i| format!("Voce numero {i}")).collect();
    let mut g = Vec::with_capacity(10_000);
    for r in 0..10u32 {
        g.push((None, r));
        let rid = g.len() as u32 - 1;
        for c in 0..9u32 {
            g.push((Some(rid), r * 100 + c));
            let cid = g.len() as u32 - 1;
            for l in 0..100 {
                if g.len() < 10_000 {
                    g.push((Some(cid), l));
                }
            }
        }
    }
    while g.len() < 10_000 {
        g.push((None, 0));
    }
    let geoms: Vec<TreeItemGeom> = g
        .iter()
        .enumerate()
        .map(|(i, &(parent, _))| TreeItemGeom { parent, label: &labels[i], expandable: false, droppable: true })
        .collect();
    let open = vec![true; geoms.len()];
    let mut f = Flattener::new();
    let mut out = Vec::new();
    let med = |filter: Option<&str>, f: &mut Flattener, out: &mut Vec<Row>| {
        let mut t: Vec<f64> = (0..101)
            .map(|_| {
                let t0 = Instant::now();
                f.flatten(&geoms, &open, filter, out);
                std::hint::black_box(&*out);
                t0.elapsed().as_secs_f64() * 1e3
            })
            .collect();
        t.sort_by(f64::total_cmp);
        (t[50], t[100])
    };
    let (m, max) = med(None, &mut f, &mut out);
    println!("flatten 10k tutto aperto: {} righe, mediana {m:.3} ms, max {max:.3} ms", out.len());
    let (mc, _) = med(Some("numero 99"), &mut f, &mut out);
    println!("flatten 10k con filtro: {} righe, mediana {mc:.3} ms", out.len());
    let none = vec![false; geoms.len()];
    let t0 = Instant::now();
    f.flatten(&geoms, &none, None, &mut out);
    println!("flatten 10k chiuso: {} righe, {:.3} ms", out.len(), t0.elapsed().as_secs_f64() * 1e3);
}
