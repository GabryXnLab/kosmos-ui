import os, sys, unittest
sys.path.insert(0, os.path.join(os.path.dirname(__file__), ".."))
import vigila


def el(nome, lic="MIT"):
    return {("c", nome): {"nome": nome, "crate": "c", "licenza": lic}}


class Delta(unittest.TestCase):
    def test_uguali_vuoto(self):
        self.assertEqual(vigila.delta(el("A"), el("A")), ([], [], []))

    def test_nuovo_tolto_licenza(self):
        v = {**el("A"), **el("B")}
        n = {**el("A", "GPL-3.0"), **el("C")}
        nuovi, tolti, lic = vigila.delta(v, n)
        self.assertEqual((nuovi, tolti, lic), ([("c", "C")], [("c", "B")], [(("c", "A"), "MIT", "GPL-3.0")]))


if __name__ == "__main__":
    unittest.main()
