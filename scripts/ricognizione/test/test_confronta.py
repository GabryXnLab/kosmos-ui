import json, os, sys, tempfile, unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import confronta

G = confronta.carica_gruppi()


def el(nome, genere="render_once"):
    return {"nome": nome, "genere": genere, "file": "f.rs", "riga": 1, "righe": 5, "classe": "copiabile"}


class Confronta(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        d = self.tmp.name
        os.makedirs(os.path.join(d, "app/handoff/x"))
        open(os.path.join(d, "app/handoff/x/README.md"), "w").write("riga\n- manca: Gantt Chart per la timeline\n")
        os.makedirs(os.path.join(d, "richieste"))
        open(os.path.join(d, "richieste/r.md"), "w").write("---\n---\n# Serve un Gantt Chart\n")
        self.righe = confronta.righe_domanda([("app", os.path.join(d, "app"))], os.path.join(d, "richieste"))
        self.addCleanup(self.tmp.cleanup)

    def run_(self, nomi):
        kosmos = {"Button": "S", "CommandPalette": "S", "Solo": "S"}
        base = {"Slider"}
        return confronta.confronta([el(n) for n in nomi], kosmos, base, G, self.righe)

    def test_un_esito_per_tipo(self):
        res, solo = self.run_(["Button", "Slider", "Gantt"])
        e = {r["nome"]: r["esito"] for r in res}
        self.assertEqual(e, {"Button": "in-kosmos", "Slider": "in-base", "Gantt": "mancante"})
        self.assertEqual(solo, ["CommandPalette", "Solo"])

    def test_sinonimo(self):
        res, solo = self.run_(["Command"])
        r = res[0]
        self.assertEqual((r["esito"], r["corrispondenza"]["simbolo"], r["corrispondenza"]["via"]),
                         ("in-kosmos", "CommandPalette", "sinonimo"))
        self.assertNotIn("CommandPalette", solo)

    def test_domanda_da_riga_manca_e_richiesta(self):
        res, _ = self.run_(["GanttChart", "Gantt"])
        d = {r["nome"]: r["domanda"] for r in res}
        self.assertEqual(len(d["GanttChart"]), 2)  # «Gantt Chart» in una riga manca: e in un titolo di richiesta
        self.assertTrue(d["GanttChart"][0].startswith("app/handoff/x/README.md:2"))
        self.assertEqual(len(d["Gantt"]), 2)

    def test_ordine_per_domanda(self):
        res, _ = self.run_(["Button", "GanttChart"])
        self.assertEqual(res[0]["nome"], "GanttChart")

    def test_azioni_escluse(self):
        res, _ = confronta.confronta([el("Apri", "azione")], {}, set(), G, [])
        self.assertEqual(res, [])

    def test_base_registro_include_gpui_base(self):
        nomi = [os.path.basename(d) for d in confronta.base_registro()]
        for c in ("gpui-component-0.11.0", "gpui-base-0.11.0"):
            self.assertIn(c, nomi)

    def test_parole(self):
        self.assertEqual(confronta.parole("CommandPaletteUI"), ["command", "palette", "ui"])


if __name__ == "__main__":
    unittest.main()
