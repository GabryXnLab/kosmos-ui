import json, os, subprocess, sys, tempfile, unittest

AQUI = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
sys.path.insert(0, AQUI)
import barriera, somiglianza

CODICE_FONTE = """pub fn calcola(valori: &[f32], soglia: f32) -> Vec<f32> {
    valori.iter().map(|v| v * soglia + 1.0).filter(|v| *v > 0.0).collect()
}
"""


class Base(unittest.TestCase):
    def setUp(self):
        self.t = tempfile.TemporaryDirectory()
        self.addCleanup(self.t.cleanup)
        self.fonte = os.path.join(self.t.name, "fonte")
        self.es = os.path.join(self.t.name, "esito")
        os.makedirs(os.path.join(self.fonte, "src"))
        os.makedirs(os.path.join(self.es, "schede"))
        open(os.path.join(self.fonte, "src/lib.rs"), "w").write(CODICE_FONTE)
        with open(os.path.join(self.es, "catalogo.jsonl"), "w") as f:
            f.write(json.dumps({"nome": "X", "file": "src/lib.rs", "classe": "solo-idea"}) + "\n")

    def scheda(self, testo):
        open(os.path.join(self.es, "schede", "x.md"), "w").write(testo)


class Barriera(Base):
    def test_scheda_pulita(self):
        self.scheda("# X\n\nSi apre con Ctrl K, filtra per sottostringa e scorre con le frecce.\n")
        self.assertEqual(barriera.controlla(self.es, self.fonte), [])

    def test_blocco_di_codice(self):
        self.scheda("# X\n\n```rust\nfn a() {}\n```\n")
        e = barriera.controlla(self.es, self.fonte)
        self.assertEqual(len(e), 1)
        self.assertIn("blocco di codice", e[0])

    def test_blocco_senza_linguaggio_e_json_permesso(self):
        self.scheda("```\nx\n```\n\n```json\n[]\n```\n")
        self.assertEqual(len(barriera.controlla(self.es, self.fonte)), 1)

    def test_token_copiati_in_prosa(self):
        self.scheda("La funzione fa valori.iter().map(|v| v * soglia + 1.0).filter(|v| *v > 0.0).collect() e basta\n")
        e = barriera.controlla(self.es, self.fonte)
        self.assertTrue(any("12+ token" in x for x in e), e)

    def test_fonte_copiabile_non_controlla_i_token(self):
        with open(os.path.join(self.es, "catalogo.jsonl"), "w") as f:
            f.write(json.dumps({"nome": "X", "file": "src/lib.rs", "classe": "copiabile"}) + "\n")
        self.scheda("```rust\nfn a() {}\n```\n")
        self.assertEqual(barriera.controlla(self.es, self.fonte), [])

    def test_percorso_assoluto(self):
        self.scheda("vedi ~/.cache/x\n")
        self.assertEqual(len(barriera.controlla(self.es, self.fonte)), 1)

    def test_exit_code(self):
        self.scheda("```rust\nfn a() {}\n```\n")
        r = subprocess.run([sys.executable, os.path.join(AQUI, "barriera.py"), self.es, "--fonte", self.fonte], capture_output=True)
        self.assertEqual(r.returncode, 1)
        self.scheda("pulita\n")
        r = subprocess.run([sys.executable, os.path.join(AQUI, "barriera.py"), self.es, "--fonte", self.fonte], capture_output=True)
        self.assertEqual(r.returncode, 0)


class Somiglianza(Base):
    def test_dodici_token_copiati(self):
        k = os.path.join(self.t.name, "k.rs")
        open(k, "w").write("fn mia() {\n    // commento\n    let r = valori.iter().map(|v| v * soglia + 1.0).filter(|v| *v > 0.0);\n}\n")
        r = subprocess.run([sys.executable, os.path.join(AQUI, "somiglianza.py"), k, self.fonte], capture_output=True)
        self.assertEqual(r.returncode, 1)

    def test_codice_diverso(self):
        k = os.path.join(self.t.name, "k.rs")
        open(k, "w").write("fn mia(x: u8) -> u8 { x.wrapping_add(3) }\nstruct A { b: u8 }\n")
        r = subprocess.run([sys.executable, os.path.join(AQUI, "somiglianza.py"), k, self.fonte], capture_output=True)
        self.assertEqual(r.returncode, 0)

    def test_commenti_ignorati(self):
        self.assertEqual(somiglianza.tokens("a /* x y */ b // c d"), ["a", "b"])


if __name__ == "__main__":
    unittest.main()
