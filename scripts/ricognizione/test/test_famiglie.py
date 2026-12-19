import os, sys, unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import famiglie


def el(nome, file, riga, righe, esito="mancante", domanda=()):
    return {"nome": nome, "file": file, "riga": riga, "righe": righe, "esito": esito, "domanda": list(domanda)}


class Famiglie(unittest.TestCase):
    def test_raggruppa_per_modulo_e_unisce_gli_intervalli(self):
        e = [el("Dock", "crates/base/src/dock/mod.rs", 1, 100), el("Tab", "crates/base/src/dock/mod.rs", 10, 20),
             el("Panel", "crates/base/src/dock/panel.rs", 1, 30), el("Gia", "crates/base/src/x.rs", 1, 50, "in-kosmos")]
        (f,) = famiglie.famiglie(e, {})
        self.assertEqual((f["famiglia"], f["righe"]), ("base/dock", 130))  # 100 + 30, il tipo annidato non si somma

    def test_ordine_per_domanda_poi_righe_e_scarti(self):
        e = [el("Grande", "crates/base/src/a.rs", 1, 500), el("Piccola", "crates/base/src/b.rs", 1, 20, domanda=["app/x.md:1"]),
             el("FooHarness", "crates/base/src/c.rs", 1, 900), el("Mini", "crates/base/src/d.rs", 1, 3)]
        r = famiglie.famiglie(e, {})
        self.assertEqual([f["famiglia"] for f in r], ["base/b", "base/a"])


if __name__ == "__main__":
    unittest.main()
