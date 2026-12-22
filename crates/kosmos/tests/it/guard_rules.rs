//! `kosmos::guard` (A-04, CONTRATTI §C4): ogni regola rossa su una fixture e verde sulla corretta, il cricchetto nei
//! quattro casi, e i conteggi della fixture condivisa con `scripts/test_catene.py` (`fixtures/guard/conteggi.txt`).

use kosmos::guard::{Guard, RULES, Ratchet, count};
use std::fs;
use std::path::{Path, PathBuf};

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/guard")
}

/// Cartella temporanea propria del test, ripulita a fine uso.
struct Tmp(PathBuf);

impl Tmp {
    fn new(name: &str) -> Self {
        let p = std::env::temp_dir().join(format!("kosmos-guard-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(p.join("src")).expect("cartella temporanea");
        Tmp(p)
    }
    fn write(&self, rel: &str, text: &str) {
        fs::write(self.0.join(rel), text).expect("scrittura");
    }
    fn guard(&self) -> Guard {
        Guard::new(&self.0).views(["src"]).ratchet("cricchetto.toml")
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn shared_fixture_counts_match_the_expected_numbers() {
    let expected = fs::read_to_string(fixture().join("conteggi.txt")).expect("conteggi.txt");
    let mut n = 0;
    for line in expected.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
        let [file, id, want] = line.split_whitespace().collect::<Vec<_>>()[..] else { panic!("riga malformata: {line}") };
        let text = fs::read_to_string(fixture().join(file)).expect("file della fixture");
        let got = count(id, &text);
        assert_eq!(got, want.parse::<u32>().expect("numero"), "{file} {id}");
        n += 1;
    }
    assert!(n >= RULES.len() * 2, "una riga rossa e una verde per regola");
}

#[test]
fn every_rule_is_red_on_its_fixture_and_green_on_the_corrected_one() {
    let red = Guard::new(fixture()).views(["rosso"]).run().expect_err("la fixture rossa deve fallire");
    for r in RULES {
        let hit = red.iter().find(|e| e.starts_with(&format!("rosso/{}.rs: {} sale", r.id, r.id)));
        let hit = hit.unwrap_or_else(|| panic!("regola {} non scattata:\n{}", r.id, red.join("\n")));
        assert!(hit.contains("usa ") && hit.contains("scripts/api.sh"), "messaggio senza «usa X»: {hit}");
    }
    assert_eq!(red.len(), RULES.len(), "ogni file rosso rompe solo la sua regola:\n{}", red.join("\n"));
    Guard::new(fixture()).views(["verde"]).run().expect("la fixture corretta è verde");
}

#[test]
fn ratchet_rises_fail() {
    let t = Tmp::new("sale");
    t.write("src/a.rs", "fn f() { rgb(1); rgb(2); rgb(3); }\n");
    t.write("cricchetto.toml", "[file.\"src/a.rs\"]\ncolore = 1\n");
    let e = t.guard().update(false).run().expect_err("sale");
    assert_eq!(e.len(), 1);
    assert!(e[0].contains("colore sale a 3 (cricchetto 1)"), "{}", e[0]);
}

#[test]
fn ratchet_drops_without_update_fail_with_the_command() {
    let t = Tmp::new("scende");
    t.write("src/a.rs", "fn f() { rgb(1); }\n");
    t.write("cricchetto.toml", "[file.\"src/a.rs\"]\ncolore = 4\n");
    let e = t.guard().update(false).run().expect_err("scende");
    assert!(e[0].contains("scende a 1 (cricchetto 4)") && e[0].contains("KOSMOS_GUARD_AGGIORNA=1 cargo test kosmos_guard"), "{}", e[0]);
}

#[test]
fn update_writes_only_downwards() {
    let t = Tmp::new("aggiorna");
    t.write("src/a.rs", "fn f() { rgb(1); }\n");
    t.write("src/b.rs", "fn f() { hsla(1); hsla(2); hsla(3); }\n");
    t.write("src/c.rs", "fn f() { white(); }\n");
    t.write("cricchetto.toml", "[file.\"src/a.rs\"]\ncolore = 4\n\n[file.\"src/b.rs\"]\ncolore = 1\n\n[file.\"src/c.rs\"]\ncolore = 1\n");
    let e = t.guard().update(true).run().expect_err("b sale ancora");
    assert_eq!(e.len(), 1, "{e:?}");
    let r = Ratchet::parse(&fs::read_to_string(t.0.join("cricchetto.toml")).expect("scritto")).expect("valido");
    assert_eq!(r.files["src/a.rs"]["colore"], 1, "scende");
    assert_eq!(r.files["src/b.rs"]["colore"], 1, "non sale mai");
    assert_eq!(r.files["src/c.rs"]["colore"], 1);
    t.write("src/c.rs", "fn f() {}\n");
    t.write("src/b.rs", "fn f() {}\n");
    t.guard().update(true).run().expect("tutto sceso");
    let r = Ratchet::parse(&fs::read_to_string(t.0.join("cricchetto.toml")).expect("scritto")).expect("valido");
    assert!(!r.files.contains_key("src/c.rs") && !r.files.contains_key("src/b.rs"), "le righe a zero spariscono");
    t.guard().update(false).run().expect("dopo l'aggiornamento è verde");
}

#[test]
fn new_file_starts_at_zero_with_one_chain_per_hundred_lines() {
    let t = Tmp::new("nuovo");
    let body = |chains: usize, lines: usize| {
        let mut s = "fn f() {\n".to_string();
        s += &"    div();\n".repeat(chains);
        s += &"    let x = 1;\n".repeat(lines - chains - 2);
        s + "}\n"
    };
    t.write("src/a.rs", &body(1, 100));
    t.guard().run().expect("1 catena su 100 righe è tollerata");
    t.write("src/a.rs", &body(2, 100));
    let e = t.guard().run().expect_err("2 catene su 100 righe no");
    assert!(e[0].contains("catena sale a 2 (cricchetto 1)"), "{}", e[0]);
    t.write("src/a.rs", "fn f() { rgb(1); }\n");
    assert!(t.guard().run().is_err(), "un file nuovo non ha tolleranza sugli altri colori");
}

#[test]
fn exceptions_need_a_reason_and_exempt_only_their_rules() {
    let t = Tmp::new("eccezioni");
    t.write("src/canvas.rs", "fn f() { rgb(1); div(); }\n");
    t.write("cricchetto.toml", "[eccezione.\"src/canvas.rs\"]\nregole = \"colore\"\nmotivo = \"paint a mano\"\n");
    let e = t.guard().run().expect_err("la catena non è esentata");
    assert_eq!(e.len(), 1);
    assert!(e[0].contains("catena"), "{}", e[0]);
    t.write("cricchetto.toml", "[eccezione.\"src/canvas.rs\"]\nregole = \"colore catena\"\nmotivo = \"\"\n");
    let e = t.guard().run().expect_err("motivo vuoto");
    assert!(e[0].contains("senza motivo"), "{}", e[0]);
    t.write("cricchetto.toml", "[eccezione.\"src/canvas.rs\"]\nregole = \"colore catena\"\nmotivo = \"canvas\"\n");
    t.guard().run().expect("esente col motivo");
}

#[test]
fn test_files_and_test_modules_are_not_counted() {
    let t = Tmp::new("test");
    t.write("src/a.rs", "fn f() {}\n#[cfg(test)]\nmod tests {\n    fn t() { rgb(1); }\n}\n");
    t.write("src/a_tests.rs", "fn t() { rgb(1); }\n");
    t.guard().run().expect("test fuori dal conto");
}

#[test]
fn ratchet_file_round_trips_and_rejects_unknown_rules() {
    let text = "[file.\"src/a.rs\"]\ncatena = 3\ncolore = 1\n\n[eccezione.\"src/b.rs\"]\nregole = \"raggio\"\nmotivo = \"x\"\n";
    let r = Ratchet::parse(text).expect("valido");
    assert_eq!(Ratchet::parse(&r.render()).expect("rileggibile"), r);
    assert!(Ratchet::parse("[file.\"a.rs\"]\ninventata = 1\n").is_err());
}

#[test]
fn updating_drops_an_orphan_exception() {
    let t = Tmp::new("orfana");
    t.write("src/a.rs", "fn f() {}\n");
    t.write("cricchetto.toml", "[eccezione.\"src/sparito.rs\"]\nregole = \"colore\"\nmotivo = \"canvas\"\n");
    assert!(t.guard().run().is_err(), "l'eccezione orfana si segnala");
    t.guard().update(true).run().expect("aggiornamento");
    t.guard().run().expect("dopo l'aggiornamento è pulito");
}
