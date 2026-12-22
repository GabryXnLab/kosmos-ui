#!/usr/bin/env python3
"""Prova di `catene.py`: `python3 scripts/test_catene.py`."""
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import catene
import kpi

FIXTURE = '''use kosmos::*;
fn v() {
    // div() in un commento non conta
    div()
        .flex()
        .gap(px(8.))
        .items_center()
        .child(div().flex_col().bg(rgb(0)))
        .child(h_flex())
    ;
    div().id("a(b").flex_col().when(x, |d| d.p_2()).child(v_flex());
    div().flex().on_click(|e, w, c| { foo(bar()); }).map(|d| d)
}
#[cfg(test)]
mod tests {
    fn t() { div().flex(); }
}
'''


def analizza(testo: str):
    with tempfile.TemporaryDirectory() as d:
        (Path(d) / "f.rs").write_text(testo)
        kpi.APPS["prova"] = (Path(d), ".", [])
        try:
            return list(catene.chiavi_catene("prova"))
        finally:
            del kpi.APPS["prova"]


class Teste(unittest.TestCase):
    def setUp(self):
        self.c = analizza(FIXTURE)

    def test_conta_come_kpi(self):
        # div, div(child), h_flex, div, v_flex, div: il test e il commento sono fuori
        self.assertEqual(len(self.c), 6)
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / "f.rs").write_text(FIXTURE)
            self.assertEqual(kpi.catene([("f.rs", Path(d) / "f.rs")]), 6)

    def test_testa_su_piu_righe_si_ferma_al_child(self):
        rel, riga, cl, testa, _ = self.c[0]
        self.assertEqual((riga, cl, testa), (4, "riga", ("flex", "gap(px)", "items_center")))

    def test_catena_annidata_ha_la_sua_testa(self):
        self.assertEqual(self.c[1][3:], (("bg", "flex_col"), "div"))
        self.assertEqual(self.c[1][2], "superficie")

    def test_stringa_con_parentesi_e_when(self):
        self.assertEqual((self.c[3][2], self.c[3][3]), ("colonna", ("flex_col", "id")))

    def test_h_flex_e_v_flex(self):
        self.assertEqual(self.c[2][3], ("flex", "items_center"))
        self.assertEqual(self.c[2][2], "riga")
        self.assertEqual(self.c[4][3], ("flex", "flex_col"))

    def test_parentesi_dei_gestori(self):
        self.assertEqual(self.c[5][3], ("flex", "on_click"))


class Classi(unittest.TestCase):
    def cl(self, *n):
        return catene.classe(tuple(sorted(n)))

    def test_classi(self):
        self.assertEqual(self.cl(), "nudo")
        self.assertEqual(self.cl("id"), "nudo")
        self.assertEqual(self.cl("flex", "gap_N"), "riga")
        self.assertEqual(self.cl("flex", "flex_col", "gap(px)"), "colonna")
        self.assertEqual(self.cl("flex", "bg"), "superficie")
        self.assertEqual(self.cl("text_color", "text_size(px)"), "superficie")
        self.assertEqual(self.cl("absolute"), "strato")
        self.assertEqual(self.cl("flex", "flex_col", "overflow_y_scroll"), "scorrimento")
        self.assertEqual(self.cl("flex_1", "min_w_0"), "spaziatore")
        self.assertEqual(self.cl("flex_N", "min_w_N"), "spaziatore")
        self.assertEqual(self.cl("pt_N"), "inserto")
        self.assertEqual(self.cl("w(px)", "flex_none"), "cornice")
        self.assertEqual(self.cl("size_full", "px_N"), "cornice")
        self.assertEqual(self.cl("sconosciuto"), "altro")


class Import(unittest.TestCase):
    def test_nomi(self):
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / "a.rs").write_text('use gpui_kit::{App,\n  Hsla, rgb as c};\nuse gpui_kit::*;\nuse gpui_kit::prelude::*;\nfn f() { div() }\n')
            kpi.APPS["prova"] = (Path(d), ".", [])
            try:
                viste, con, nomi = catene.importati("prova")
            finally:
                del kpi.APPS["prova"]
        self.assertEqual((viste, con), (1, 1))
        self.assertEqual(set(nomi), {"App", "Hsla", "rgb", "*", "prelude::*"})


class Copertura(unittest.TestCase):
    def test_tabella(self):
        t = lambda cl, ctor, m: catene.traduci("riftgate", cl, ctor, m)
        self.assertEqual(t("riga", "div", [("flex", ""), ("gap", "px(12.)"), ("items_center", ""), ("id", '"x"')]),
                         ("Row", ["gap(Spacing::S3)", "items(Items::Center)"], None))
        self.assertEqual(t("riga", "div", [("flex", ""), ("flex_wrap", "")])[0], "Cluster")
        self.assertEqual(t("colonna", "div", [("flex", ""), ("flex_col", ""), ("flex_1", "")])[1], ["grow"])
        self.assertEqual(t("inserto", "div", [("pt", "px(5.)")])[2], "passo fuori scala: pt(px(5.))")
        self.assertEqual(catene.traduci("athena", "inserto", "div", [("pt_2", "")])[1], ["pad_top(Spacing::S2)"])
        self.assertEqual(t("cornice", "div", [("w", "px(150.)"), ("flex_none", "")]), ("Frame", ["w(Extent::Units(38))", "fixed"], None))
        self.assertEqual(t("cornice", "div", [("w", "px(NOME_SCONOSCIUTO)")])[2], "misura non letterale: w(px(NOME_SCONOSCIUTO))")
        self.assertEqual(t("scorrimento", "div", [("flex", ""), ("flex_col", ""), ("gap", "px(12.)"), ("id", '"s"'), ("max_h", "px(640.)"), ("overflow_y_scroll", "")]),
                         ("Scroll", ["gap(Spacing::S3)", "max_h(Extent::Units(160))"], None))
        self.assertEqual(t("scorrimento", "div", [("id", '"s"'), ("overflow_x_scroll", ""), ("w_full", "")])[:2], ("Reel", ["fill_w"]))
        self.assertEqual(t("strato", "div", [("absolute", ""), ("top", "px(6.)"), ("right", "px(6.)")]),
                         ("Layer::pin", ["pin(Pin::TopRight)", "inset(Spacing::S1_5)"], None))
        self.assertEqual(t("strato", "div", [("relative", ""), ("size_full", "")]), ("Layer", ["fill"], None))
        self.assertEqual(t("strato", "div", [("absolute", ""), ("top", "px(6.)"), ("right", "px(10.)")])[2], "strato assoluto con bordi non riducibili a un Pin")


class StessiNumeriDiKpi(unittest.TestCase):
    def test_totale(self):
        for a in catene.APPS:
            root, sub, _ = kpi.APPS[a]
            if not (root / sub).is_dir():
                self.skipTest(f"{a} assente")
            esteso = kpi.catene(kpi.rs_files(*kpi.APPS[a]))
            self.assertEqual(len(catene.tutte(a)), esteso, a)


class FixtureCondivisa(unittest.TestCase):
    """`crates/kosmos/tests/fixtures/guard/conteggi.txt` è contata anche da `tests/it/guard_rules.rs` (kosmos::guard):
    catena e spaziatura qui, con le funzioni di kpi.py, devono dare gli stessi numeri."""

    def test_conteggi_uguali_al_test_rust(self):
        base = Path(__file__).resolve().parent.parent / "crates/kosmos/tests/fixtures/guard"
        visti = 0
        for riga in (base / "conteggi.txt").read_text().splitlines():
            if not riga.strip() or riga.startswith("#"):
                continue
            rel, regola, atteso = riga.split()
            p = base / rel
            if regola == "catena":
                kpi.APPS["prova"] = (base, ".", [])
                try:
                    got = sum(1 for c in catene.chiavi_catene("prova") if c[0] == rel)
                finally:
                    del kpi.APPS["prova"]
            elif regola == "spaziatura":
                got = kpi.px_count([(rel, p)])
            else:
                continue
            self.assertEqual(got, int(atteso), f"{rel} {regola}")
            visti += 1
        self.assertGreaterEqual(visti, 4)


if __name__ == "__main__":
    unittest.main()
