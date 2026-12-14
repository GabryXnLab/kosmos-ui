#!/usr/bin/env python3
"""Prova di `kpi.code_lines`: `python3 scripts/test_kpi.py`."""
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import kpi


def righe(testo: str):
    with tempfile.TemporaryDirectory() as d:
        p = Path(d) / "f.rs"
        p.write_text(testo)
        return [l.strip() for l in kpi.code_lines(p)]


class CodeLines(unittest.TestCase):
    def test_il_modulo_di_test_chiude_il_codice(self):
        self.assertEqual(righe("a();\n#[cfg(test)]\nmod tests {\n  b();\n}\n"), ["a();"])

    def test_cfg_test_su_una_funzione_non_chiude_il_codice(self):
        self.assertEqual(righe("a();\n#[cfg(test)]\nfn solo_test() {}\n.hover(x);\n"), ["a();", "#[cfg(test)]", "fn solo_test() {}", ".hover(x);"])

    def test_commenti_e_vuote_escluse(self):
        self.assertEqual(righe("// c\n\na();\n"), ["a();"])

R = '''
    ("a.rs", 8), // eccezione §C3: tasti
    ("b.rs", 1), // non-controllo §C3: solo stop_propagation
    ("c.rs", 2), // frecce del campo
    ("d.rs", 3), // eccezione §C3 con + tasti
'''


class Esenti(unittest.TestCase):
    def test_marcatori(self):
        self.assertEqual(kpi.file_esenti(R), {"a.rs", "b.rs", "d.rs"})

    def test_senza_marcatore_si_conta(self):
        self.assertNotIn("c.rs", kpi.file_esenti(R))


if __name__ == "__main__":
    unittest.main()
