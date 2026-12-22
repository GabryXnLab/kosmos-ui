//! Gli scheletri di schermata (A-13, CONTRATTI §C7): usano solo il prelude, danno zero su ogni regola di
//! `kosmos::guard`, e la ricetta mostra il loro codice, non una copia che invecchia. Se la ricetta diverge: ricopia il file
//! (da `// --- schermata` a `// --- fine schermata`, marcatori compresi) nel blocco `<!-- scheletro: <nome> -->` della ricetta.
use kosmos::guard::{RULES, count};
use std::fs;
use std::path::Path;

const SCHELETRI: [(&str, &str); 7] = [
    ("guscio", "guscio"),
    ("pagina_dashboard", "pagina-dashboard"),
    ("master_detail", "master-detail"),
    ("banco_strumenti", "banco-strumenti"),
    ("vista_dati", "vista-dati"),
    ("impostazioni", "impostazioni"),
    ("stati", "stati"),
];

fn leggi(rel: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

#[test]
fn scheletri_solo_prelude_e_zero_violazioni() {
    for (file, _) in SCHELETRI {
        let text = leggi(&format!("examples/scheletri/{file}.rs"));
        let uses: Vec<_> = text.lines().filter(|l| l.trim_start().starts_with("use ")).collect();
        assert_eq!(uses, ["use kosmos::prelude::*;"], "{file}: solo il prelude");
        assert!(text.contains("// DATI:"), "{file}: i dati finti vanno segnati `// DATI:`");
        for r in RULES.iter() {
            assert_eq!(count(r.id, &text), 0, "{file}: regola {}: {}", r.id, r.message);
        }
    }
}

#[test]
fn ricette_mostrano_il_codice_degli_scheletri() {
    for (file, ricetta) in SCHELETRI {
        let codice = leggi(&format!("examples/scheletri/{file}.rs"));
        let doc = leggi(&format!("../../docs/ricette/{ricetta}.md"));
        let apre = format!("<!-- scheletro: {file} -->\n```rust\n");
        let da = doc.find(&apre).unwrap_or_else(|| panic!("{ricetta}.md: manca il blocco `{}`", apre.lines().next().unwrap_or_default())) + apre.len();
        let a = doc[da..].find("```\n<!-- /scheletro -->").unwrap_or_else(|| panic!("{ricetta}.md: blocco non chiuso"));
        assert_eq!(doc[da..da + a].trim_end(), codice.trim_end(), "{ricetta}.md diverge da examples/scheletri/{file}.rs");
    }
}

#[test]
fn ricette_partono_dallo_script_e_div_solo_come_errore() {
    for (_, ricetta) in SCHELETRI {
        let doc = leggi(&format!("../../docs/ricette/{ricetta}.md"));
        assert!(doc.contains(&format!("scripts/nuova-schermata.sh {ricetta} <app> <nome>")), "{ricetta}.md: manca «Parti da» nuova-schermata.sh");
    }
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/ricette");
    for e in fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        for (i, riga) in fs::read_to_string(&p).unwrap().lines().enumerate().filter(|(_, r)| r.contains("div()")) {
            assert!(riga.to_lowercase().contains("da non fare"), "{}:{}: `div()` solo in un esempio marcato «Da non fare»", p.display(), i + 1);
        }
    }
}
