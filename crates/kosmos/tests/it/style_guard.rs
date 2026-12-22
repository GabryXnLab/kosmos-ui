//! I valori di stile vivono solo in `tokens/` e `presets/`: un componente li legge dal tema.

use std::fs;
use kosmos::guard::{spacing_counts, style_literal};
use std::path::{Path, PathBuf};


fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).expect("src leggibile") {
        let p = e.expect("voce di cartella").path();
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// La dimensione del testo si imposta solo con un ruolo della scala (`TypeStyled`): `text_size(` vive in `tokens/`,
/// `presets/` e `components/text.rs`. Eccezioni singole: file, motivo.
const TEXT_SIZE_ALLOW: [(&str, &str); 0] = [];

#[test]
fn no_style_literals_outside_tokens_and_presets() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&src, &mut files);
    let mut bad = Vec::new();
    let mut raw_sizes = Vec::new();
    for f in files {
        let rel = f.strip_prefix(&src).expect("sotto src");
        if rel.starts_with("tokens") || rel.starts_with("presets") || rel.starts_with("guard") {
            continue;
        }
        let text = fs::read_to_string(&f).expect("sorgente leggibile");
        let sized_here = rel != Path::new("components/text.rs") && !TEXT_SIZE_ALLOW.iter().any(|(a, _)| rel == Path::new(a));
        for (n, line) in text.lines().enumerate().filter(|_| sized_here) {
            if line.contains(".text_size(") {
                raw_sizes.push(format!("{}:{}", rel.display(), n + 1));
            }
        }
        for (n, line) in text.lines().enumerate() {
            if let Some(w) = style_literal(line) {
                bad.push(format!("{}:{}: {w}", rel.display(), n + 1));
            }
        }
    }
    assert!(bad.is_empty(), "valori di stile fuori da tokens/presets:\n{}", bad.join("\n"));
    assert!(raw_sizes.is_empty(), "text_size( fuori da tokens/presets/components/text.rs (usa `.role(..)`/`.type_style(..)`):\n{}", raw_sizes.join("\n"));
}

/// L'ombra delle superfici a riposo (`Elevation::Card`) segue `Shape::card_shadow`: un `true` scritto nella vista
/// la accenderebbe anche nei temi piatti (il pollice dello Slider in Mono, REL-3).
#[test]
fn card_shadow_follows_the_token() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&src, &mut files);
    let mut bad = Vec::new();
    for f in files.iter().filter(|f| !f.starts_with(src.join("presets")) && !f.ends_with("tests.rs")) {
        let text = fs::read_to_string(f).expect("sorgente leggibile");
        for (n, _) in text.lines().enumerate().filter(|(_, l)| l.contains("Elevation::Card, true")) {
            bad.push(format!("{}:{}", f.strip_prefix(&src).expect("sotto src").display(), n + 1));
        }
    }
    assert!(bad.is_empty(), "Elevation::Card con `true` fisso (usa `s.card_shadow`):\n{}", bad.join("\n"));
}

#[path = "style_guard/ratchet.rs"]
mod ratchet;

/// Cartelle dei componenti: qui una spaziatura viene dalla scala del tema. `plot/` e `math_edit/` sono geometria di disegno.
const SPACING_DIRS: [&str; 6] = ["components", "modules", "panels", "overlays", "data", "instruments"];
#[test]
fn spacing_counter_recognises_the_forms() {
    assert_eq!(spacing_counts("d.gap_2().px_1p5().gap_x_3().p_0()"), (4, 0, 0));
    assert_eq!(spacing_counts("d.gap(px(10.)).mt(px(-12.) * t).size(px(18.)).w(px(1.))"), (2, 2, 0));
    assert_eq!(spacing_counts("d.gap(sp.s2).px(sp.s3).top_1().right_4().h(s.control_h + px(4.))"), (0, 1, 0));
    assert_eq!(spacing_counts("d.gap(px(GAP)).px(px(pad_x)).mx(px(-BLEED)).h(px(KEY_H)).size(px(w))"), (3, 0, 0));
    assert_eq!(spacing_counts("// d.gap_2()\nd.p_2()\n#[cfg(test)]\nmod tests {\nd.gap_4()"), (1, 0, 0));
    // Un `#[cfg(test)]` su una funzione non chiude il file.
    assert_eq!(spacing_counts("#[cfg(test)]\nfn f() {}\nd.p_2()"), (1, 0, 0));
    // Larghezza di layout nominata oltre 48: non è una misura; sotto 48 sì. Ogni costante nominata entra nella terza colonna.
    assert_eq!(spacing_counts("const LEFT_W: Pixels = px(240.);\npub(crate) const PANEL: Pixels = px(320.); // nota"), (0, 0, 2));
    assert_eq!(spacing_counts("const GAP: Pixels = px(8.);\npub const K: f32 = 22.;\nconst XS: [f32; 2] = [1., 2.];"), (0, 1, 2));
}

#[test]
fn spacing_ratchet() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    for d in SPACING_DIRS {
        sources(&src.join(d), &mut files);
    }
    let mut seen = Vec::new();
    let mut wrong = Vec::new();
    for f in files {
        let rel = f.strip_prefix(&src).expect("sotto src").to_string_lossy().replace('\\', "/");
        let name = rel.rsplit('/').next().unwrap_or_default();
        if name == "tests.rs" || name.ends_with("_tests.rs") || name.starts_with("tests_") || rel.contains("/tests/") {
            continue;
        }
        let got = spacing_counts(&fs::read_to_string(&f).expect("sorgente leggibile"));
        let want = ratchet::RATCHET.iter().find(|(a, ..)| *a == rel).map_or((0, 0, 0), |(_, s, m, c)| (*s, *m, *c));
        if got != want {
            wrong.push(format!(
                "{rel}: spaziature libere {} (elenco {}), misure px(N) {} (elenco {}), costanti nominate {} (elenco {})",
                got.0, want.0, got.1, want.1, got.2, want.2
            ));
        }
        seen.push(rel);
    }
    for (a, ..) in ratchet::RATCHET {
        if !seen.iter().any(|s| s == a) {
            wrong.push(format!("{a}: nell'elenco ma non esiste più"));
        }
    }
    assert!(
        wrong.is_empty(),
        "spaziatura fuori dalla scala del tema (`.gap(sp.s2)`, non `.gap_2()` o `.gap(px(8.))`); se hai convertito, abbassa la riga in tests/it/style_guard/ratchet.rs:\n{}",
        wrong.join("\n")
    );
}

/// Alfa letterali `opacity(0.` ammessi, uno per occorrenza: (file, testo che la riga deve contenere, motivo). Il marcatore
/// lega l'ammissione al tipo di uso (ombra `BoxShadow`, anello `focus_ring_w`, gradiente `linear_color_stop`…): una
/// riga diversa nello stesso file non è coperta. Uno stato (hover, pressione, disabilitato, tinta tenue) si ottiene con
/// `Palette::hover_of/press_of/soft_of/disabled_of` (CONTRATTI §C2), non con un'alfa. Le animazioni `opacity(t)` non sono letterali.
const OPACITY_ALLOW: [(&str, &str, &str); 23] = [
    ("components/card.rs", "linear_color_stop", "stop trasparente del gradiente"),
    ("components/chat_message.rs", "sin()", "animazione d'ingresso"),
    ("components/check_list.rs", ".opacity(0.)", "rivela al passaggio"),
    ("components/object_list/row.rs", "BoxShadow", "anello"),
    ("components/object_list/row.rs", "group_hover", "rivela al passaggio"),
    ("components/states.rs", "cos()", "animazione"),
    ("math_edit/paint.rs", "BoxShadow", "bagliore"),
    ("math_edit/paint.rs", "quad(", "selezione sopra il testo"),
    ("modules/tool_grid/cards.rs", "BoxShadow", "alone"),
    ("plot/chart/bars.rs", "linear_color_stop", "gradiente di dati"),
    ("plot/chart/bars.rs", "linear_color_stop", "gradiente di dati"),
    ("plot/chart/bars.rs", "linear_color_stop", "gradiente di dati"),
    ("plot/chart/bars.rs", "linear_color_stop", "gradiente di dati"),
    ("plot/chart/net/paint_extra.rs", "BorderStyle::Dashed", "anello sopra il grafo"),
    ("plot/chart/net/paint_extra.rs", "f.p.fg3.opacity(0.18)", "linea del livello, decorazione del canvas"),
    ("plot/chart/net/paint_extra.rs", "f.p.float.opacity(0.92)", "pannello della minimappa sopra il grafo"),
    ("plot/chart/net/paint_extra.rs", "f.p.fg3.opacity(0.7)", "punti della minimappa"),
    ("plot/chart/net/paint_extra.rs", "f.p.accent.opacity(0.12)", "riquadro della vista nella minimappa"),
    ("plot/render.rs", "paint_quad", "legenda traslucida sopra le serie"),
    ("plot/spark_cells.rs", "cell_opacity", "asserzioni di test"),
    ("plot/spark_cells.rs", "cell_opacity", "asserzioni di test"),
    ("plot/spark_cells.rs", "cell_opacity", "asserzioni di test"),
    ("plot/sparkline.rs", "linear_color_stop", "gradiente di dati"),
];

/// Occorrenze di `opacity(0.` non coperte da `allow` (file, marcatore), una voce consumata per occorrenza.
fn uncovered_alphas(rel: &str, text: &str, allow: &mut Vec<(&str, &str)>) -> Vec<String> {
    let mut wrong = Vec::new();
    for (n, line) in text.lines().enumerate() {
        for _ in 0..line.matches("opacity(0.").count() {
            match allow.iter().position(|(f, m)| *f == rel && line.contains(m)) {
                Some(i) => {
                    allow.remove(i);
                }
                None => wrong.push(format!("{rel}:{}: `opacity(0.` non ammessa su questa riga", n + 1)),
            }
        }
    }
    wrong
}

#[test]
fn alpha_allowance_is_tied_to_the_line() {
    let mut allow = vec![("a.rs", "BoxShadow")];
    assert!(uncovered_alphas("a.rs", "BoxShadow { c: x.opacity(0.2) }", &mut allow).is_empty());
    let mut allow = vec![("a.rs", "BoxShadow")];
    assert_eq!(uncovered_alphas("a.rs", "d.bg(x.opacity(0.2))", &mut allow).len(), 1);
    let mut allow = vec![("a.rs", "BoxShadow")];
    assert_eq!(uncovered_alphas("a.rs", "BoxShadow { c: x.opacity(0.2), d: y.opacity(0.3) }", &mut allow).len(), 1);
}

#[test]
fn state_colors_are_derived_not_alpha() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&src, &mut files);
    let mut wrong = Vec::new();
    let mut allow: Vec<(&str, &str)> = OPACITY_ALLOW.iter().map(|(f, m, _)| (*f, *m)).collect();
    for f in files {
        let rel = f.strip_prefix(&src).expect("sotto src").to_string_lossy().replace('\\', "/");
        if rel.starts_with("tokens/") || rel.starts_with("presets/") || rel == "component_colors.rs" {
            continue;
        }
        wrong.extend(uncovered_alphas(&rel, &fs::read_to_string(&f).expect("sorgente leggibile"), &mut allow));
    }
    wrong.extend(allow.iter().map(|(f, m)| format!("{f}: ammissione `{m}` non più usata")));
    assert!(wrong.is_empty(), "stato con un'alfa: usa `Palette::hover_of/press_of/soft_of/disabled_of`:\n{}", wrong.join("\n"));
}
