import json, os, re, subprocess, sys, tempfile, unittest

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(AQUI, ".."))
import estrai

ROOT = estrai.ROOT

WS = '[workspace]\nmembers = ["crates/ui", "crates/gplcrate"]\n[workspace.package]\nlicense = "Apache-2.0"\n'
UI = '[package]\nname = "ui"\nlicense.workspace = true\n'
GPL = '[package]\nname = "gplcrate"\nlicense = "GPL-3.0-or-later"\n'
CODICE = '''use gpui::*;
actions!(ui, [Apri, Chiudi]);

/// Bottone di prova
#[derive(IntoElement)]
pub struct Bottone {
    testo: String,
}
impl Bottone {
    pub fn testo(mut self, t: String) -> Self { self.testo = t; self }
    pub fn grande(self) -> Self { self }
    fn privata(mut self) -> Self { self }
}
impl RenderOnce for Bottone {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement { div() }
}
pub struct Vista;
impl Render for Vista {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement { div() }
}
pub struct Disegno;
impl Element for Disegno {}
pub struct Cartella { a: u8 }
impl Cartella { pub fn nuovo() -> Self { Cartella { a: 1 } } }
pub trait Azionabile { fn fai(&self); }
#[cfg(test)]
mod tests {
    actions!(ui, [SoloTest]);
    pub struct Harness;
    impl Render for Harness {}
}
'''


def fixture(d):
    def w(p, t):
        os.makedirs(os.path.dirname(os.path.join(d, p)), exist_ok=True)
        open(os.path.join(d, p), "w").write(t)
    w("Cargo.toml", WS)
    w("crates/ui/Cargo.toml", UI)
    w("crates/ui/src/lib.rs", CODICE)
    w("crates/gplcrate/Cargo.toml", GPL)
    w("crates/gplcrate/src/lib.rs", "#[derive(IntoElement)]\npub struct Segreto;\n")
    return d


class Estrai(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cls.crate, cls.el, cls.righe = estrai.estrai(fixture(cls.tmp.name))
        cls.per_nome = {e["nome"]: e for e in cls.el}

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def test_generi(self):
        g = {n: e["genere"] for n, e in self.per_nome.items()}
        self.assertEqual(g["Bottone"], "render_once")
        self.assertEqual(g["Vista"], "render")
        self.assertEqual(g["Disegno"], "element")
        self.assertEqual(g["Azionabile"], "trait")
        self.assertEqual(g["Segreto"], "derive")
        self.assertEqual(g["Apri"], "azione")
        self.assertEqual(g["Chiudi"], "azione")

    def test_builder_solo_pubblici_con_self(self):
        self.assertEqual(self.per_nome["Bottone"]["builder"], ["testo", "grande"])

    def test_moduli_di_test_esclusi(self):
        self.assertNotIn("SoloTest", self.per_nome)
        self.assertNotIn("Harness", self.per_nome)

    def test_struct_senza_elemento_gpui_esclusa(self):
        self.assertNotIn("Cartella", self.per_nome)

    def test_doc_e_righe(self):
        self.assertEqual(self.per_nome["Bottone"]["doc"], "Bottone di prova")
        self.assertGreater(self.per_nome["Bottone"]["righe"], 5)

    def test_licenza_ereditata_dal_workspace(self):
        self.assertEqual(self.per_nome["Bottone"]["licenza"], "Apache-2.0")
        self.assertEqual(self.per_nome["Bottone"]["classe"], "copiabile")
        self.assertEqual(self.per_nome["Bottone"]["crate"], "ui")

    def test_gpl_e_solo_idea(self):
        self.assertEqual(self.per_nome["Segreto"]["classe"], "solo-idea")
        self.assertEqual(self.per_nome["Segreto"]["crate"], "gplcrate")

    def test_percorsi_relativi(self):
        for e in self.el:
            self.assertFalse(os.path.isabs(e["file"]))

    def test_classe(self):
        for lic, c in [("MIT", "copiabile"), ("MIT OR Apache-2.0", "copiabile"), ("GPL-3.0", "solo-idea"),
                       ("MPL-2.0", "solo-idea"), ("MIT AND GPL-2.0", "solo-idea"), (None, "solo-idea"),
                       ("NOASSERTION", "solo-idea"), ("LGPL-2.1", "solo-idea")]:
            self.assertEqual(estrai.classe(lic), c, lic)

    def test_licenza_da_file(self):
        with tempfile.TemporaryDirectory() as d:
            os.makedirs(os.path.join(d, "c"))
            open(os.path.join(d, "c", "Cargo.toml"), "w").write('[package]\nname = "c"\n')
            open(os.path.join(d, "LICENSE"), "w").write("GNU GENERAL PUBLIC LICENSE\nVersion 3")
            (c,) = estrai.crate_trovati(d)
            self.assertEqual((c["licenza"], c["classe"]), ("GPL", "solo-idea"))

    def test_scrittura_senza_percorsi_assoluti(self):
        with tempfile.TemporaryDirectory() as o:
            estrai.scrivi(o, "prova", None, "locale", "", self.crate, self.el, self.righe, "2026-01-01")
            testo = open(os.path.join(o, "FONTE.md")).read() + open(os.path.join(o, "catalogo.jsonl")).read()
            self.assertNotIn(self.tmp.name, testo)
            self.assertIn("| gplcrate | GPL-3.0-or-later | solo-idea |", testo)
            self.assertEqual(len(open(os.path.join(o, "catalogo.jsonl")).read().splitlines()), len(self.el))


class AutocontrolloKosmos(unittest.TestCase):
    """estrai.py su Kosmos trova almeno il 95% dei componenti GPUI di docs/catalogo/INDICE.md."""

    def test_copertura(self):
        indice = {m.group(1) for l in open(os.path.join(ROOT, "docs/catalogo/INDICE.md"))
                  if (m := re.match(r"^(\w+) S\b", l))}
        # oracolo indipendente: regex sul testo intero del file, non sulle righe
        attesi = set()
        for d, _, fs in os.walk(os.path.join(ROOT, "crates/kosmos/src")):
            for f in fs:
                if f.endswith(".rs"):
                    t = open(os.path.join(d, f), encoding="utf-8").read()
                    attesi |= set(re.findall(r"derive\([^)]*IntoElement[^)]*\)\]\s*(?:#\[[^\]]*\]\s*|///[^\n]*\n\s*)*pub\s+struct\s+(\w+)", t))
                    attesi |= set(re.findall(r"impl(?:<[^>]*>)?\s+(?:Render|RenderOnce)\s+for\s+(\w+)", t))
        attesi &= indice
        self.assertGreater(len(attesi), 100)
        _, el, _ = estrai.estrai(ROOT, "crates/kosmos/src")
        trovati = {e["nome"] for e in el}
        self.assertGreaterEqual(len(attesi & trovati) / len(attesi), 0.95, sorted(attesi - trovati))


if __name__ == "__main__":
    unittest.main()
