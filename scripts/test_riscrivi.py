#!/usr/bin/env python3
"""Prova del codemod `riscrivi.py` (§C5): `python3 scripts/test_riscrivi.py`."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import riscrivi

IMP = "use kosmos::prelude::*;\n"
K = "use kosmos::Text;\n"


def r(corpo: str, app="athena", modo="prelude", base=K, esatto=False):
    nuovo, n, saltate = riscrivi.riscrivi_testo(app, base + corpo, modo, esatto)
    return nuovo, n, saltate


class Riscrittura(unittest.TestCase):
    def test_testa_su_piu_righe_e_resto_intatto(self):
        src = 'fn v() {\n    div()\n        .flex()\n        .gap_2()\n        .items_center()\n        .child(a)\n        .child(b)\n}\n'
        nuovo, n, _ = r(src)
        self.assertEqual(n, 1)
        self.assertEqual(nuovo, K + IMP + 'fn v() {\n    Row::new()\n        .gap(Spacing::S2)\n        .items(Items::Center)\n        .child(a)\n        .child(b)\n}\n')

    def test_id_in_testa_va_per_ultimo(self):
        nuovo, n, _ = r('fn v() { div().id("x").flex().gap_1().on_click(f).child(a) }\n')
        self.assertIn('Row::new().gap(Spacing::S1).id("x").on_click(f).child(a)', nuovo)

    def test_when_dopo_la_testa(self):
        nuovo, _, _ = r('fn v() { div().flex().when(c, |d| d.child(a)).child(b) }\n')
        self.assertIn("Row::new().when(c, |d| d.child(a)).child(b)", nuovo)

    def test_h_flex_e_v_flex(self):
        nuovo, _, _ = r("fn v() { h_flex().gap_2().child(a); v_flex().child(b); v_flex().w_full().gap_1().child(c) }\n")
        self.assertIn("Row::new().items(Items::Center).gap(Spacing::S2).child(a)", nuovo)
        self.assertIn("Stack::new().hug().gap(Spacing::S0).child(b)", nuovo)
        self.assertIn("Stack::new().gap(Spacing::S1).child(c)", nuovo)

    def test_cluster_conserva_i_default_della_div(self):
        nuovo, _, _ = r("fn v() { div().flex().flex_wrap().child(a); h_flex().flex_wrap().gap_2().child(b) }\n")
        self.assertIn("Cluster::new().gap(Spacing::S0).items(Items::Stretch).child(a)", nuovo)
        self.assertIn("Cluster::new().gap(Spacing::S2).child(b)", nuovo)

    def test_spaziatore_e_inserto(self):
        nuovo, _, _ = r("fn v() { x.child(div().flex_1()).child(div().pt_2().child(a)) }\n")
        self.assertIn("Spacer::new()", nuovo)
        self.assertIn("Inset::new().pad_top(Spacing::S2).child(a)", nuovo)

    def test_testa_con_stile_intatta(self):
        src = "fn v() { div().flex().bg(c).child(a) }\n"
        nuovo, n, saltate = r(src)
        self.assertEqual((nuovo, n), (K + src, 0))
        self.assertEqual(saltate, [(2, "classe superficie")])

    def test_motivi_delle_non_toccate(self):
        # la cornice `w(px(3.)).flex_none()` oggi si riscrive in `Frame` (era «classe cornice»)
        _, n, saltate = r("fn v() {\n div().flex().pt(px(5.)).child(a);\n div().w(px(3.)).flex_none().child(b);\n div().flex().child(c).bg(d);\n"
                          " div().flex().when(c, |d| d.bg(e)).child(f);\n let mut x = div();\n}\n")
        self.assertEqual(n, 1)
        self.assertEqual([m for _, m in saltate], ["passo fuori scala: pt(px(5.))", "metodo dopo la testa: bg",
                                                     "stile in una chiusura di when: bg", "div() senza figli né metodi: valore"])

    def test_senza_argomenti_hanno_le_parentesi(self):
        nuovo, _, _ = r("fn v() { div().flex().flex_none().min_w_0().child(a) }\n")
        self.assertIn("Row::new().fixed().no_min_w().child(a)", nuovo)

    def test_fn_che_restituisce_div_resta_div(self):
        src = "fn v() -> Div {\n    div().flex().gap_2().child(a)\n}\nfn w() -> impl IntoElement { div().flex().child(b) }\n"
        nuovo, n, saltate = r(src)
        self.assertEqual(n, 1)
        self.assertEqual(saltate, [(3, "dentro una fn che restituisce Div")])
        self.assertIn("fn w() -> impl IntoElement { Row::new().child(b) }", nuovo)

    def test_fn_div_riscrive_i_figli_ma_non_il_valore_di_ritorno(self):
        src = ("fn v() -> Div {\n    let mut c = div().flex().child(x);\n    c = c.child(\n        div().flex().gap_2().child(a),\n    );\n"
               "    div()\n        .flex()\n        .child(div().flex().child(b))\n}\n")
        nuovo, n, saltate = r(src)
        self.assertEqual(n, 2)
        self.assertEqual([m for _, m in saltate], ["dentro una fn che restituisce Div"] * 2)
        self.assertIn("let mut c = div().flex().child(x);", nuovo)
        self.assertIn("c = c.child(\n        Row::new().gap(Spacing::S2).child(a),", nuovo)
        self.assertIn(".child(Row::new().child(b))", nuovo)
        self.assertIn("    div()\n        .flex()\n        .child(Row", nuovo)
        ancora, k, _ = riscrivi.riscrivi_testo("athena", nuovo)
        self.assertEqual((ancora, k), (nuovo, 0))

    def test_passo_esatto_solo_se_la_misura_coincide(self):
        # Athena: rem 14,5, gap_2 = 7,25 px ma S2 = 8 px; px(8.) è già una misura
        nuovo, n, saltate = r("fn v() { div().flex().gap_2().child(a); div().flex().gap(px(8.)).child(b) }\n", esatto=True)
        self.assertEqual(n, 1)
        self.assertEqual(saltate, [(2, "passo non esatto: gap_2 = 7.25 px, S2 = 8 px")])
        self.assertIn("Row::new().gap(Spacing::S2).child(b)", nuovo)

    def test_secondo_giro_senza_modifiche(self):
        nuovo, _, _ = r("fn v() { h_flex().gap_2().child(div().flex_1()).child(div().flex().bg(c)) }\n")
        ancora, n, _ = riscrivi.riscrivi_testo("athena", nuovo)
        self.assertEqual((ancora, n), (nuovo, 0))

    def test_non_tocca_test_ne_commenti(self):
        src = "// div().flex().child(a)\nfn v() {}\n#[cfg(test)]\nmod tests { fn t() { div().flex().child(a); } }\n"
        nuovo, n, _ = r(src)
        self.assertEqual((nuovo, n), (K + src, 0))

    def test_import(self):
        self.assertEqual(r("fn v() { div().flex().child(a) }\n", base="use gpui_kit::*;\n")[0].count("use kosmos::prelude::*;"), 1)
        self.assertNotIn("prelude", r("fn v() { div().flex().child(a) }\n", base="use kosmos::*;\n")[0])
        nuovo, _, _ = r("fn v() { div().flex().gap_2().child(a) }\n", modo="nomi", base="use kosmos::{Spacing, Text};\n")
        self.assertIn("use kosmos::Row;\n", nuovo)
        self.assertNotIn("kosmos::{Row, Spacing}", nuovo)

    def test_nome_in_conflitto(self):
        nuovo, n, saltate = r("struct Row;\nfn v() { div().flex().child(a) }\n")
        self.assertEqual(n, 0)
        self.assertIn("nome in conflitto nel file: Row", saltate[0][1])

    def test_densita_riftgate_e_comoda(self):
        # Riftgate desktop usa la scala comoda come Athena: 12 px = S3, 16 px = S4 (non S3_5 e S5 della compatta)
        nuovo, _, _ = r("fn v() { div().flex().gap(px(12.)).child(a); div().flex().gap(px(16.)).child(b) }\n", app="riftgate")
        self.assertIn("gap(Spacing::S3).child(a)", nuovo)
        self.assertIn("gap(Spacing::S4).child(b)", nuovo)

    def test_ritorni_option_div_e_stateful_div_restano_div(self):
        src = ("fn a() -> Option<Div> {\n    Some(div().flex().child(x))\n}\nfn b() -> Option<Stateful<Div>> {\n    Some(div().id(\"i\").flex().child(x))\n}\n"
               "fn c() -> Stateful<Div> {\n    div().id(\"i\").flex().child(x)\n}\n")
        nuovo, n, saltate = r(src)
        self.assertEqual(n, 0)
        self.assertEqual(len(saltate), 3)
        self.assertEqual(nuovo, K + src)

    def test_match_e_if_non_si_toccano_e_nemmeno_il_tipo_annotato(self):
        src = ("fn v() {\n    x.child(match k {\n        A => div().flex().child(a),\n        B => other(),\n    });\n"
               "    let y = if c {\n        div().flex().child(a)\n    } else {\n        div().flex().child(b)\n    };\n"
               "    let z: Div = div().flex().child(c);\n}\n")
        nuovo, n, saltate = r(src)
        self.assertEqual(n, 0)
        self.assertEqual(len(saltate), 4)
        self.assertTrue(all("match/if" in m for _, m in saltate))
        self.assertEqual(nuovo, K + src)

    def test_scroll_ha_sempre_l_id_nel_costruttore(self):
        nuovo, n, _ = r('fn v() { div().id("s").flex().flex_col().overflow_y_scroll().max_h(px(160.)).child(a) }\n')
        self.assertEqual(n, 1)
        self.assertIn('Scroll::new("s")', nuovo)
        self.assertNotIn(".id(", nuovo)
        self.assertNotIn("Scroll::new()", nuovo)
        nuovo, n, saltate = r("fn v() { div().flex().flex_col().overflow_y_scroll().child(a) }\n")
        self.assertEqual((n, [m for _, m in saltate]), (0, ["scorrimento senza id: aggiungilo a mano"]))
        self.assertNotIn("Scroll::new", nuovo)
        nuovo, _, _ = r('fn v() { div().id("r").overflow_x_scroll().w_full().child(a) }\n')
        self.assertIn('Reel::new("r").fill_w()', nuovo)

    def test_variabile_che_riceve_stile_dopo_non_si_riscrive(self):
        src = 'fn v() {\n    let mut b = div().id("a").flex().gap_2();\n    if off { b = b.opacity(0.5).cursor_pointer(); }\n    b.child(x)\n}\n'
        nuovo, n, saltate = r(src)
        self.assertEqual((n, nuovo), (0, K + src))
        self.assertEqual(saltate[0][1], "variabile b usata dopo con metodi di stile")
        nuovo, n, _ = r('fn v() {\n    let b = div().id("a").flex().gap_2();\n    b.child(x)\n}\n')
        self.assertEqual(n, 1)

    def test_spacer_con_figli_non_e_automatico(self):
        nuovo, n, saltate = r("fn v() { x.child(div().flex_1().child(campo)).child(div().flex_1()) }\n")
        self.assertEqual(n, 1)
        self.assertEqual([m for _, m in saltate], ["Spacer con figli: può spostare il campo, controllalo a mano"])
        self.assertIn(".child(div().flex_1().child(campo)).child(Spacer::new())", nuovo)


KT = "use kosmos::prelude::*;\n"


class SuperficieDiTesto(unittest.TestCase):
    """M-1 / M-3 di MANCA-ATHENA: forme a resa identica, il resto saltato col motivo."""

    def t(self, corpo):
        return r("fn v() { x.child(" + corpo + ") }\n", base=K)

    def test_text_dim_text_note_e_faint(self):
        nuovo, n, _ = self.t('div().text_dim(cx).child("a")')
        self.assertEqual(n, 1)
        self.assertIn('x.child(Text::inherit("a").ink(Ink::Fg2).selectable(false))', nuovo)
        self.assertIn('Text::caption(format!("{}", e)).ink(Ink::Fg3).selectable(false)', self.t('div().text_note(cx).child(format!("{}", e))')[0])
        self.assertIn('Text::inherit(s::X()).ink(Ink::Fg3)', self.t("div().text_faint(cx).child(s::X())")[0])

    def test_peso_colore_e_tono(self):
        nuovo, n, _ = self.t('div().font_weight(FontWeight::MEDIUM).child("a")')
        self.assertIn('Text::inherit("a").weight(Weight::Medium).selectable(false)', nuovo)
        self.assertIn('Text::inherit("a").ink(Ink::Fg2)', self.t('div().text_color(p.fg2).child("a")')[0])
        self.assertIn('Text::inherit("a").tone(Tone::Warn)', self.t('div().text_color(p.warn).child("a")')[0])

    def test_taglia_da_type_scale(self):
        src = 'div().text_size(Kosmos::get(cx).theme.type_scale.small.size).text_dim(cx).child("a")'
        self.assertIn('Text::inherit("a").ink(Ink::Fg2).role_size(TypeRole::Small)', self.t(src)[0])
        self.assertIn("TypeRole::BodyCompact", self.t("div().text_size(Kosmos::get(cx).theme.type_scale.body_compact.size).child(\"a\")")[0])

    def test_imports_della_regola(self):
        nuovo, _, _ = r('fn v() { x.child(div().text_dim(cx).child("a")) }\n', base="")
        self.assertTrue(nuovo.startswith(KT))

    def test_saltate_col_motivo(self):
        for src, motivo in [
            ("div().text_dim(cx).child(e)", "figlio di tipo non noto"),
            ('div().text_dim(cx).text_color(p.fg).child("a")', "più di un colore"),
            ('div().text_note(cx).text_color(p.fg).child("a")', "text_note con altra"),
            ('div().font_weight(FontWeight::BOLD).child("a")', "solo MEDIUM e SEMIBOLD"),
            ('div().text_color(theme_color).child("a")', "non è un colore di Palette"),
            ('div().text_size(px(12.)).child("a")', "non è un gradino"),
        ]:
            nuovo, n, saltate = self.t(src)
            self.assertEqual(n, 0, src)
            self.assertTrue(any(motivo in m for _, m in saltate), (src, saltate))
        # non è solo testo (sfondo, nessun figlio, più figli): resta «classe superficie» o non si tocca
        for src in ['div().text_dim(cx).bg(c).child("a")', 'div().text_dim(cx).child("a").child("b")', 'div().text_dim(cx).child("a").id("k")']:
            self.assertEqual(self.t(src)[1], 0, src)

    def test_idempotente(self):
        una, _, _ = self.t('div().text_dim(cx).child("a")')
        self.assertEqual(r(una, base="")[1], 0)


if __name__ == "__main__":
    unittest.main()
