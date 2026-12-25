#!/usr/bin/env python3
"""Prova di `tokens-web.py` su un dump di fixture: `python3 scripts/test_tokens_web.py`."""
import hashlib
import importlib.util
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("tokens_web", HERE / "tokens-web.py")
tw = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tw)

PAL = '''desk = "#000001"
bg = "#000002"
fg3 = "#777777"
line_strong = "#333333"
ok = "#00ff00"
warn = "#ffaa00"
err = "#ff0000"
info = "#0000ff"
scrim = "#00000080"
series = ["#000011", "#000022", "#000033", "#000044", "#000055", "#000066", "#000077", "#000088"]
'''
FIXTURE = f'''# Token di «Prova» (Kosmos dev-tokens): modifica e salva, la finestra si ridisegna.

[light]
{PAL}
[dark]
{PAL.replace('"#0000', '"#ff00')}
[shape]
r_md = 8.0
control_h_sm = 28.5
card_shadow = true
pill_controls = false

[space]
s0_5 = 2.0
s2 = 8.0

[motion] # millisecondi
fast = 120

[fonts] # sola lettura
ui = "Geist"
mono = "Geist Mono"

[type.body] # sola lettura
size = 14.5
line_height = 22.0
weight = 400.0
tracking = -0.005
'''


def run(toml_text: str, preset: str = "athena") -> tuple[str, dict]:
    with tempfile.TemporaryDirectory() as d:
        src, out = Path(d) / "t.toml", Path(d) / "out"
        src.write_text(toml_text)
        subprocess.run([sys.executable, "-I", str(HERE / "tokens-web.py"), "--toml", str(src), "--out", str(out),
                        "--preset", preset], check=True, capture_output=True)
        css_name, json_name = tw.file_names(preset)
        return (out / css_name).read_text(), json.loads((out / json_name).read_text())


class TokensWeb(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.css, cls.doc = run(FIXTURE)

    def blocco(self, testa: str) -> str:
        return self.css.split(testa, 1)[1].split("}", 1)[0]

    def test_css_chiaro_scuro_e_media(self):
        root = self.blocco(":root {")
        self.assertIn("--k-bg: #000002;", root)
        self.assertIn("--k-line-strong: #333333;", root)
        self.assertIn("--k-series-8: #000088;", root)
        self.assertIn("--k-state-unknown: #777777;", root)
        dark = self.blocco(':root[data-theme="dark"] {')
        self.assertIn("--k-bg: #ff0002;", dark)
        self.assertIn("color-scheme: dark;", dark)
        self.assertNotIn("--k-r-md", dark)
        media = self.css.split("@media (prefers-color-scheme: dark) {", 1)[1]
        self.assertIn(':root:not([data-theme="light"]) {', media)
        self.assertIn("--k-series-1: #ff0011;", media)

    def test_css_forma_spazio_motion_tipografia(self):
        root = self.blocco(":root {")
        for riga in ("--k-r-md: 8px;", "--k-control-h-sm: 28.5px;", "--k-card-shadow: 1;", "--k-pill-controls: 0;",
                     "--k-space-s0-5: 2px;", "--k-motion-fast: 120ms;", '--k-font-mono: "Geist Mono", monospace;',
                     "--k-type-body-size: 14.5px;", "--k-type-body-weight: 400;", "--k-type-body-tracking: -0.005em;"):
            self.assertIn(riga, root)

    def test_testa_con_rev_e_sha_del_corpo(self):
        testa, corpo = self.css.split(" */\n", 1)
        self.assertIn("kosmos-rev: ", testa)
        self.assertIn("preset: Prova", testa)
        self.assertIn(f"sha256: {hashlib.sha256(corpo.encode()).hexdigest()}", testa)
        tok = json.dumps(self.doc["tokens"], indent=2, ensure_ascii=False)
        self.assertEqual(self.doc["meta"]["sha256"], hashlib.sha256(tok.encode()).hexdigest())
        self.assertTrue(self.doc["meta"]["kosmos_rev"])

    def test_json_per_i_grafici(self):
        t = self.doc["tokens"]
        self.assertEqual(len(t["series"]["light"]), 8)
        self.assertEqual(t["series"]["dark"][0], "#ff0011")
        self.assertEqual(t["states"]["light"], {"ok": "#00ff00", "warn": "#ffaa00", "err": "#ff0000", "info": "#0000ff", "unknown": "#777777"})
        self.assertEqual(t["shape"]["r_md"], 8)
        self.assertIs(t["shape"]["card_shadow"], True)
        self.assertEqual(t["type"]["body"], {"size": 14.5, "line_height": 22, "weight": 400, "tracking": -0.005})
        self.assertNotIn("series", t["colors"]["dark"])

    def test_stesso_dump_stesso_sha_e_dump_senza_tipografia(self):
        css2, doc2 = run(FIXTURE)
        self.assertEqual(css2, self.css)
        senza = FIXTURE.split("[fonts]", 1)[0]
        css3, doc3 = run(senza)
        self.assertNotIn("--k-type-", css3)
        self.assertNotIn("type", doc3["tokens"])
        self.assertNotEqual(doc3["meta"]["sha256"], self.doc["meta"]["sha256"])

    def test_preset_iris_scrive_kosmos_iris(self):
        self.assertEqual(tw.file_names("iris"), ("kosmos-iris.css", "kosmos-iris.json"))
        self.assertEqual(tw.file_names("mono"), (tw.CSS_NAME, tw.JSON_NAME))
        css, doc = run(FIXTURE, "iris")
        self.assertEqual(css, self.css)
        self.assertEqual(doc, self.doc)


if __name__ == "__main__":
    unittest.main()
