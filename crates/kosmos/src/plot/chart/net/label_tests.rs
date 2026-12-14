use super::*;
use crate::plot::chart::net::obstacles::disc_hits;
use crate::presets::{athena, riftgate_mono};
use crate::tokens::{contrast, mix};
use crate::Tone;

fn node(i: u32, x: f32, y: f32, role: Role) -> Drawn {
    Drawn { i, at: [x, y], r: 10., role }
}

fn spec<'a>(len: &'a [u16], selected: &'a [bool]) -> Spec<'a> {
    Spec { short: len, full: len, selected, keep: &[], metrics: Metrics { em: 7., line: 16. } }
}

fn run(nodes: &[Drawn], len: &[u16], selected: &[bool]) -> Vec<u32> {
    let rank: Vec<u32> = (0..nodes.len() as u32).collect();
    let mut out = Vec::new();
    Placer::default().place(nodes, &rank, &spec(len, selected), |_| true, &mut out);
    out
}

#[test]
fn overlapping_labels_keep_only_the_heavier_one_and_a_zoom_apart_both() {
    let near = [node(0, 100., 100., Role::Normal), node(1, 110., 100., Role::Normal)];
    assert_eq!(run(&near, &[8, 8], &[false; 2]), vec![0]);
    let far = [node(0, 100., 100., Role::Normal), node(1, 300., 100., Role::Normal)];
    assert_eq!(run(&far, &[8, 8], &[false; 2]), vec![0, 1]);
}

#[test]
fn hover_then_selected_then_neighbors_win_over_weight() {
    let ns = [node(0, 100., 100., Role::Normal), node(1, 105., 100., Role::Neighbor), node(2, 110., 100., Role::Normal), node(3, 115., 100., Role::Hover)];
    assert_eq!(run(&ns, &[6; 4], &[false; 4]), vec![3]);
    let ns = [node(0, 100., 100., Role::Normal), node(1, 105., 100., Role::Neighbor), node(2, 110., 100., Role::Normal)];
    assert_eq!(run(&ns, &[6; 3], &[false, false, true]), vec![2]);
    assert_eq!(run(&ns, &[6; 3], &[false; 3]), vec![1]);
}

#[test]
fn hover_and_selection_are_never_dropped_and_use_the_full_text() {
    let ns = [node(0, 100., 100., Role::Hover), node(1, 105., 100., Role::Normal)];
    let rank = [0, 1];
    let (short, full) = ([5u16, 5], [40u16, 40]);
    let sel = [false, true];
    let sp = Spec { short: &short, full: &full, selected: &sel, keep: &[], metrics: Metrics::default() };
    let mut out = Vec::new();
    Placer::default().place(&ns, &rank, &sp, |_| true, &mut out);
    assert_eq!(out, vec![0, 1]);
    assert!(sp.is_full(0, Role::Hover) && sp.is_full(1, Role::Normal));
    assert!(bounds(&ns[0], 40, &sp.metrics)[2] - bounds(&ns[0], 40, &sp.metrics)[0] > 40. * 7.);
}

#[test]
fn unwanted_nodes_get_no_label() {
    let ns = [node(0, 100., 100., Role::Normal), node(1, 300., 100., Role::Normal)];
    let mut out = Vec::new();
    Placer::default().place(&ns, &[0, 1], &spec(&[5, 5], &[false; 2]), |d| d.i == 1, &mut out);
    assert_eq!(out, vec![1]);
}

#[test]
fn ellipsis_cuts_at_a_word_boundary_when_close_and_leaves_short_text_whole() {
    assert_eq!(ellipsize("breve", 26), None);
    assert_eq!(ellipsize("Teorema fondamentale del calcolo integrale", 26).unwrap(), "Teorema fondamentale del…");
    let long = "a".repeat(40);
    assert_eq!(ellipsize(&long, 26).unwrap(), format!("{}…", "a".repeat(26)));
    assert_eq!(ellipsize("àèìòùàèìòù", 4).unwrap(), "àèìò…");
}

#[test]
fn label_text_reads_on_its_plate_whatever_node_is_under_it() {
    let tones = [Tone::Neutral, Tone::Accent, Tone::Highlight, Tone::Ok, Tone::Warn, Tone::Err, Tone::Info, Tone::Unknown];
    for t in [athena(), riftgate_mono()] {
        for p in [&t.dark, &t.light] {
            for tone in tones {
                let under = tone.color(p);
                // La piastra composta sul nodo (e sul testo e sul fondo, i casi estremi).
                for below in [under, p.fg, p.bg] {
                    let plate = mix(below, p.bg, PLATE_ALPHA);
                    for (role, full) in [(Role::Normal, false), (Role::Normal, true), (Role::Hover, true), (Role::Neighbor, false)] {
                        let r = contrast(ink(p, role, full), plate);
                        assert!(r >= 3.5, "{} {} {tone:?} {role:?}: {r:.2}", t.name, if p.dark { "scuro" } else { "chiaro" });
                    }
                }
            }
        }
    }
}

#[test]
fn a_label_never_covers_the_disc_of_any_other_node_whatever_its_weight() {
    // Il nodo 1 (r = 10) sta proprio sotto il nodo 0: l'etichetta di 0 ricade sul suo disco.
    let ns = [node(0, 100., 100., Role::Normal), node(1, 100., 128., Role::Normal)];
    // Anche se 0 pesa di più, la sua etichetta coprirebbe il disco di 1 (più leggero): omessa; quella di 1 sta libera.
    assert_eq!(run(&ns, &[8, 8], &[false; 2]), vec![1]);
    // Con i pesi rovesciati lo stesso.
    let rank = [1, 0];
    let mut out = Vec::new();
    Placer::default().place(&ns, &rank, &spec(&[8, 8], &[false; 2]), |_| true, &mut out);
    assert_eq!(out, vec![1]);
    // Selezionato: protetto anche se più leggero; l'etichetta del nodo stesso non conta come collisione.
    let mut out = Vec::new();
    Placer::default().place(&ns, &[0, 1], &spec(&[8, 8], &[false, true]), |_| true, &mut out);
    assert_eq!(out, vec![1]);
    out.clear();
    Placer::default().place(&ns, &[0, 1], &spec(&[8, 8], &[false; 2]), |d| d.i == 1, &mut out);
    assert_eq!(out, vec![1]);
}

#[test]
fn hover_is_kept_even_over_a_heavier_node() {
    let ns = [node(0, 100., 128., Role::Normal), node(1, 100., 100., Role::Hover)];
    assert_eq!(run(&ns, &[8, 8], &[false; 2]), vec![1, 0]);
}

#[test]
fn in_a_dense_cluster_of_25_nodes_no_label_covers_any_disc() {
    // 5x5 a passo 22 px (dischi r = 10 quasi a contatto), pesi in ordine di indice.
    let ns: Vec<Drawn> = (0..25).map(|i| node(i, 200. + (i % 5) as f32 * 22., 200. + (i / 5) as f32 * 22., Role::Normal)).collect();
    let out = run(&ns, &[10; 25], &[false; 25]);
    assert!(!out.is_empty());
    for &k in &out {
        let b = bounds(&ns[k as usize], 10, &Metrics { em: 7., line: 16. });
        for o in ns.iter().filter(|o| o.i != k) {
            assert!(!disc_hits(o, &b), "l'etichetta {k} copre il nodo {}", o.i);
        }
    }
}
