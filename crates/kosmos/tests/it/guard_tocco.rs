//! La regola `tocco` di `kosmos::guard`: righe segnalate, esenzioni, elenco dei componenti.

use kosmos::guard::{TOUCH_COMPONENTS, touch_lines};
use std::fs;
use std::path::Path;

#[test]
fn segnala_la_riga_di_ogni_tocco_a_mano() {
    let src = "fn f() {\n    div()\n        .child(Button::new(\"a\", \"A\"))\n        .on_click(g);\n    el.on_scroll_wheel(h);\n    div().child(x.probe(p)).on_touch_start(i);\n}\n";
    assert_eq!(touch_lines(src), [4, 5, 6], "un figlio Button o sondato non esenta il padre");
}

#[test]
fn esenta_sonda_componente_e_motivo() {
    let buoni = [
        "Button::new(\"a\", \"(\")\n    .on_click(g);",
        "div().child(kosmos::ListRow::new(\"a\", \"A\").on_click(g));",
        "let d = div().on_click(g).probe(|| p);",
        "d.on_click(g) // tocco: il nodo è del genitore",
        "// d.on_click(g)\nlet s = \".on_click(\";",
        "#[cfg(test)]\nmod tests {\n    fn t() { d.on_click(g) }\n}",
    ];
    for s in buoni {
        assert_eq!(touch_lines(s), [0usize; 0], "{s}");
    }
    assert_eq!(touch_lines("d.on_click(g) // tocco:"), [1], "il motivo è obbligatorio");
}

#[test]
fn l_elenco_dei_componenti_segue_il_sorgente() {
    fn walk(dir: &Path, out: &mut Vec<String>) {
        for e in fs::read_dir(dir).expect("src leggibile") {
            let p = e.expect("voce di cartella").path();
            if p.is_dir() {
                walk(&p, out);
                continue;
            }
            let mut tipo = None;
            for l in fs::read_to_string(&p).expect("sorgente leggibile").lines() {
                if let Some(r) = l.strip_prefix("impl ") {
                    tipo = (!r.contains(" for ")).then(|| r.chars().take_while(|c| c.is_alphanumeric()).collect::<String>());
                } else if ["on_click", "on_mouse_", "on_any_mouse_", "on_touch", "on_scroll"].iter().any(|n| l.trim_start().starts_with(&format!("pub fn {n}"))) {
                    out.extend(tipo.clone());
                }
            }
        }
    }
    let mut trovati = Vec::new();
    walk(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut trovati);
    trovati.sort();
    trovati.dedup();
    assert_eq!(trovati, TOUCH_COMPONENTS);
}
