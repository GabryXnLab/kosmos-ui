"""Regola del codemod per le superficie di solo testo (MANCA-ATHENA M-1, M-3), chiamata da `riscrivi.py`.

`div().text_dim(cx).child(x)` → `Text::inherit(x).ink(Ink::Fg2).selectable(false)`; `text_note` → `Text::caption(x).ink(Ink::Fg3)`;
`font_weight(MEDIUM)` → `.weight(Weight::Medium)`; `text_color(p.fgN)` → `Ink`, `p.warn…` → `.tone(Tone::Warn)`;
`text_size(Kosmos::get(cx).theme.type_scale.R.size)` → `.role_size(TypeRole::R)`.
Solo forme a resa identica: stesso colore, taglia e peso dai token. `.selectable(false)` perché `Text::inherit` è selezionabile
di default e la `div` di partenza no. Si tocca solo `div().<metodi di testo>.child(x)` con un solo figlio e nient'altro dopo,
e `x` di tipo noto per essere testo (letterale, `format!`, `s::NOME()`): un'altra espressione può essere un elemento.
"""
import re

import catene

TESTO = re.compile(r"text_dim|text_faint|text_note|text_color|font_weight|text_size")
INK = {"fg": "Fg", "fg2": "Fg2", "fg3": "Fg3"}
TONI = {"ok": "Ok", "warn": "Warn", "err": "Err", "info": "Info", "accent": "Accent", "highlight": "Highlight"}
PESI = {"MEDIUM": "Medium", "SEMIBOLD": "Semibold"}
RUOLI = re.compile(r"Kosmos::get\(\s*\w+\s*\)\s*\.theme\s*\.type_scale\s*\.(\w+)\s*\.size")
TESTO_NOTO = re.compile(r'"(?:[^"\\]|\\.)*"|format!\(.*\)|(?:\w+::)*[A-Z][A-Z0-9_]*\(\)', re.S)


def sostituzione(scan: str, dopo_ctor: int):
    """(testo nuovo, fine) se la catena è una superficie di solo testo a resa identica; (None, motivo) se è di solo testo
    ma una parte non lo è; (None, None) se non è una forma di testo (resta «classe superficie»)."""
    metodi, fine = catene.split_head_pos(scan, dopo_ctor, tutti=True)
    if not metodi or not all(TESTO.fullmatch(n) for n, _ in metodi[:-1]) or len(metodi) < 2:
        return None, None
    *testa, (ult, arg) = metodi
    if ult != "child":
        return None, None
    colore, peso, ruolo, nota, bad = [], None, None, False, None
    for n, a in testa:
        a = a.strip()
        if n in ("text_dim", "text_faint", "text_note"):
            if not re.fullmatch(r"&?\*?\w+", a):
                bad = f"argomento di {n}"
            if n == "text_note":
                nota = True
            colore.append(None if n == "text_note" else "Fg2" if n == "text_dim" else "Fg3")
        elif n == "text_color":
            m = re.fullmatch(r"\w+\.(\w+)", a)
            if m and m.group(1) in INK:
                colore.append(f"Ink::{INK[m.group(1)]}")
            elif m and m.group(1) in TONI:
                colore.append(f"Tone::{TONI[m.group(1)]}")
            else:
                bad = f"text_color({a}): non è un colore di Palette riconosciuto"
        elif n == "font_weight":
            m = re.fullmatch(r"FontWeight::(\w+)", a)
            if peso or not m or m.group(1) not in PESI:
                bad = f"font_weight({a}): solo MEDIUM e SEMIBOLD, una volta"
            else:
                peso = PESI[m.group(1)]
        else:
            m = RUOLI.fullmatch(a)
            if ruolo or not m:
                bad = f"text_size({a}): non è un gradino di TypeScale"
            else:
                ruolo = "".join(w.capitalize() for w in m.group(1).split("_"))
    if nota and (ruolo or len(colore) > 1):
        bad = bad or "text_note con altra taglia o altro colore: l'ordine decide"
    if len(colore) > 1:
        bad = bad or "più di un colore: l'ordine decide"
    if not TESTO_NOTO.fullmatch(arg.strip()):
        bad = bad or "figlio di tipo non noto (letterale, format!, s::NOME() sì): può essere un elemento"
    if bad:
        return None, bad
    c = colore[0] if colore else None
    ctor = f"Text::caption({arg.strip()})" if nota else f"Text::inherit({arg.strip()})"
    if nota:
        ctor += ".ink(Ink::Fg3)"
    elif c and c.startswith("Tone::"):
        ctor += f".tone({c})"
    elif c:
        ctor += f".ink({c if c.startswith('Ink::') else 'Ink::' + c})"
    if peso:
        ctor += f".weight(Weight::{peso})"
    if ruolo:
        ctor += f".role_size(TypeRole::{ruolo})"
    return ctor + ".selectable(false)", fine
